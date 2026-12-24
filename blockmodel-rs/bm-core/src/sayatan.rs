//! Bidang sayatan (`secGeom`, `secK`, `updRange`, `stepPos`, `p2fn`, `profile`, `s3Plane`). Koordinat lokal = lapangan − `off`.
use crate::area::Area;
use crate::js;
use crate::jsmath::{acos, atan2, cos, sin};
use crate::tin::js_hypot as hypot;
use serde_json::{Value, json};
use std::f64::consts::PI;

type P3 = [f64; 3];

/// `lo ≤ n·(p − c) ≤ hi`
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Slab {
    pub n: P3,
    pub c: P3,
    pub lo: f64,
    pub hi: f64,
}
impl Slab {
    pub fn jarak(&self, p: P3) -> f64 {
        sd(self.n, self.c, p)
    }
}
pub fn sd(n: P3, c: P3, p: P3) -> f64 {
    n[0] * (p[0] - c[0]) + n[1] * (p[1] - c[1]) + n[2] * (p[2] - c[2])
}
pub fn dot(a: P3, b: P3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: P3, b: P3) -> P3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn kurang(a: P3, b: P3) -> P3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
/// `normAz`: 0–360, dibulatkan 0,1° seperti HTML
pub fn norm_az(a: f64) -> f64 {
    let a = a % 360.0;
    ((if a < 0.0 { a + 360.0 } else { a }) * 10.0 + 0.5).floor() / 10.0
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Mode {
    /// plan per elevasi
    Datar,
    /// dip dan dip azimuth bebas lewat titik pusat
    Slicer,
    /// lewat garis P1 → P2
    Garis,
}

/// Kendali sayatan yang tersimpan di project (`work.ui.v`).
#[derive(Debug, Clone, PartialEq)]
pub struct Sayatan {
    pub mode: Mode,
    pub dip: f64,
    pub dip_az: f64,
    /// titik pusat slicer, koordinat lapangan
    pub pusat: [Option<f64>; 3],
    pub langkah: Option<f64>,
    /// E1 N1 E2 N2, koordinat lapangan
    pub garis: Option<[f64; 4]>,
    pub dip_garis: f64,
    pub sepanjang_garis: bool,
    pub ujung: f64,
    pub pos: f64,
    pub tebal: f64,
    pub potong: bool,
    pub bidang: bool,
    pub profil: bool,
}
impl Default for Sayatan {
    fn default() -> Self {
        Sayatan {
            mode: Mode::Slicer,
            dip: 0.0,
            dip_az: 0.0,
            pusat: [None; 3],
            langkah: None,
            garis: None,
            dip_garis: 90.0,
            sepanjang_garis: true,
            ujung: 10.0,
            pos: 0.0,
            tebal: 10.0,
            potong: false,
            bidang: false,
            profil: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Geom {
    pub datar: bool,
    pub garis: bool,
    pub az: f64,
    pub dip: f64,
    pub u: P3,
    pub w: P3,
    pub n: P3,
    pub c: P3,
    pub panjang: Option<f64>,
}

impl Sayatan {
    pub fn geom(&self, a: &Area) -> Geom {
        let datar = Geom { datar: true, garis: false, az: 0.0, dip: 0.0, u: [0.0, 1.0, 0.0], w: [1.0, 0.0, 0.0], n: [0.0, 0.0, 1.0], c: [0.0; 3], panjang: None };
        let zc = (a.g[4] + a.g[5]) / 2.0;
        let mut c = [(a.g[0] + a.g[1]) / 2.0, (a.g[2] + a.g[3]) / 2.0, zc];
        let (mut az, mut panjang, mut dip) = (0.0, None, self.dip_garis.clamp(0.0, 90.0));
        match self.mode {
            Mode::Datar => return datar,
            Mode::Slicer => {
                dip = self.dip.clamp(0.0, 90.0);
                if dip < 0.5 {
                    return datar;
                }
                az = norm_az(self.dip_az) - 90.0;
                let off = [a.off[0], a.off[1], 0.0];
                (0..3).for_each(|k| c[k] = self.pusat[k].map_or(c[k], |v| v - off[k]));
            }
            Mode::Garis => {
                if let Some(g) = self.garis {
                    let (e1, n1, e2, n2) = (g[0] - a.off[0], g[1] - a.off[1], g[2] - a.off[0], g[3] - a.off[1]);
                    if e1 != e2 || n1 != n2 {
                        az = atan2(e2 - e1, n2 - n1) * 180.0 / PI;
                        c = [e1, n1, zc];
                        panjang = Some(((e2 - e1) * (e2 - e1) + (n2 - n1) * (n2 - n1)).sqrt());
                    }
                }
            }
        }
        let (r, d) = (az * PI / 180.0, dip * PI / 180.0);
        let (sa, ca, sp, cp) = (sin(r), cos(r), sin(d), cos(d));
        Geom { datar: false, garis: self.mode == Mode::Garis, az, dip, u: [sa, ca, 0.0], w: [ca * cp, -sa * cp, -sp], n: [ca * sp, -sa * sp, cp], c, panjang }
    }

    /// `secK`: slab aktif, dan batas sepanjang garis bila diminta
    pub fn slab(&self, a: &Area) -> Vec<Slab> {
        let g = self.geom(a);
        let t = self.tebal.max(0.1);
        let mut k = vec![Slab { n: g.n, c: g.c, lo: self.pos - t / 2.0, hi: self.pos + t / 2.0 }];
        if let Some([lo, hi]) = self.batas_garis(&g) {
            k.push(Slab { n: g.u, c: g.c, lo, hi });
        }
        k
    }
    fn batas_garis(&self, g: &Geom) -> Option<[f64; 2]> {
        g.panjang.filter(|_| g.garis && self.sepanjang_garis).map(|s| [-self.ujung, s + self.ujung])
    }

    pub fn rentang(&self, a: &Area) -> [f64; 2] {
        let g = self.geom(a);
        if g.datar {
            return [a.luas[4].floor(), a.luas[5].ceil()];
        }
        let (mut lo, mut hi) = (1e18, -1e18);
        for p in a.sudut() {
            let d = sd(g.n, g.c, p);
            lo = f64::min(lo, d);
            hi = f64::max(hi, d);
        }
        [lo.floor() - 10.0, hi.ceil() + 10.0]
    }
    /// Sesudah arah atau area berubah. `ulang` = posisi kembali ke tengah.
    pub fn sesuaikan(&mut self, a: &Area, ulang: bool) {
        let [lo, hi] = self.rentang(a);
        if ulang {
            self.pos = if !self.geom(a).datar {
                0.0
            } else {
                match self.pusat[2].filter(|_| self.mode == Mode::Slicer) {
                    Some(z) => z,
                    None => ((lo + hi) / 2.0 + 0.5).floor(),
                }
            };
        }
        self.pos = self.pos.min(hi).max(lo);
    }
    pub fn setel_pos(&mut self, a: &Area, v: f64) {
        self.pos = v;
        self.sesuaikan(a, false);
    }
    pub fn jarak_langkah(&self) -> f64 {
        self.langkah.filter(|s| *s > 0.0 && self.mode == Mode::Slicer).unwrap_or(self.tebal.max(0.1))
    }
    pub fn maju(&mut self, a: &Area, arah: f64) {
        self.setel_pos(a, self.pos + arah * self.jarak_langkah());
    }
    /// Pindah ke slicer dengan pusat yang sama seperti sayatan sekarang (`keS`).
    pub fn ke_slicer(&mut self, a: &Area) {
        if self.mode == Mode::Slicer {
            return;
        }
        let g = self.geom(a);
        if self.pusat[0].is_none() {
            let mut c = if g.datar { [(a.g[0] + a.g[1]) / 2.0, (a.g[2] + a.g[3]) / 2.0, self.pos] } else { g.c };
            if let Some(s) = g.panjang {
                c = [c[0] + g.u[0] * s / 2.0, c[1] + g.u[1] * s / 2.0, c[2]];
            }
            let f = |v: f64| Some(js::r_fixed(v, 1));
            self.pusat = [f(c[0] + a.off[0]), f(c[1] + a.off[1]), f(c[2])];
        }
        if self.mode == Mode::Garis {
            self.dip = if self.dip_garis == 0.0 { 90.0 } else { self.dip_garis };
            self.dip_az = js::r_fixed(norm_az(g.az + 90.0), 1);
        }
        self.mode = Mode::Slicer;
        self.sesuaikan(a, true);
    }
    /// `setDipAz`
    pub fn setel_arah(&mut self, a: &Area, dip: Option<f64>, az: Option<f64>) {
        self.ke_slicer(a);
        let dulu = self.dip < 0.5;
        self.dip = dip.unwrap_or(self.dip).clamp(0.0, 90.0);
        self.dip_az = az.map_or(self.dip_az, norm_az);
        self.sesuaikan(a, dulu != (self.dip < 0.5));
    }
    /// `setPusat`
    pub fn setel_pusat(&mut self, a: &Area, p: [Option<f64>; 3]) {
        (0..3).for_each(|k| self.pusat[k] = p[k].or(self.pusat[k]));
        self.ke_slicer(a);
        self.pos = if self.geom(a).datar { self.pusat[2].unwrap_or(self.pos) } else { 0.0 };
        self.sesuaikan(a, false);
    }
    pub fn setel_garis(&mut self, a: &Area, g: [f64; 4], dip: f64) {
        self.mode = Mode::Garis;
        self.garis = Some(g.map(|v| js::r_fixed(v, 2)));
        self.dip_garis = dip;
        self.sesuaikan(a, true);
    }
    pub fn balik_garis(&mut self) {
        if let Some(g) = &mut self.garis {
            *g = [g[2], g[3], g[0], g[1]];
        }
    }

    pub fn label(&self, a: &Area) -> String {
        let g = self.geom(a);
        let p = js::angka(js::r_fixed(self.pos, 2));
        if g.datar { format!("Horizontal Z {p} m") } else { format!("Strike {}° Dip {}° offset {p} m", js::angka(js::r_fixed(norm_az(g.az), 1)), js::angka(g.dip)) }
    }

    /// Dari `work.ui.v` HTML.
    pub fn dari_json(v: &Value) -> Sayatan {
        let mut s = Sayatan::default();
        let f = |k: &str| match &v[k] {
            Value::String(t) => Some(js::parse_float(t)).filter(|x| x.is_finite()),
            x => x.as_f64(),
        };
        let b = |k: &str, d: bool| v[k].as_bool().unwrap_or(d);
        s.mode = match v["sMode"].as_str() {
            Some("H") => Mode::Datar,
            Some("P" | "A") => Mode::Garis,
            _ => Mode::Slicer,
        };
        s.dip = f("slDip").unwrap_or(0.0);
        s.dip_az = f("slAz").unwrap_or(0.0);
        s.pusat = [f("slX"), f("slY"), f("slZ")];
        s.langkah = f("slStep");
        if let (Some(a), Some(b), Some(c), Some(d)) = (f("p1e"), f("p1n"), f("p2e"), f("p2n")) {
            s.garis = Some([a, b, c, d]);
        }
        s.dip_garis = f("dipS").unwrap_or(90.0);
        s.sepanjang_garis = b("limSeg", true);
        s.ujung = f("ext").unwrap_or(0.0);
        s.pos = f("pos").unwrap_or(0.0);
        s.tebal = f("thick").filter(|t| *t > 0.0).unwrap_or(5.0);
        s.potong = b("sliceClip", false);
        s.bidang = b("showPlane", false);
        s.profil = b("showProf", true);
        s
    }
    /// Ditulis ke `work.ui.v` dengan bentuk isian HTML (angka sebagai teks).
    pub fn ke_json(&self, v: &mut Value) {
        let t = |x: f64| json!(js::angka(x));
        let k = |x: Option<f64>| x.map_or(json!(""), t);
        let g = self.garis.map_or([None; 4], |g| g.map(Some));
        for (n, x) in [
            ("sMode", json!(match self.mode { Mode::Datar => "H", Mode::Slicer => "S", Mode::Garis => "P" })),
            ("slDip", t(self.dip)), ("slAz", t(self.dip_az)),
            ("slX", k(self.pusat[0])), ("slY", k(self.pusat[1])), ("slZ", k(self.pusat[2])), ("slStep", k(self.langkah)),
            ("p1e", k(g[0])), ("p1n", k(g[1])), ("p2e", k(g[2])), ("p2n", k(g[3])),
            ("dipS", t(self.dip_garis)), ("dipN", t(self.dip_garis)), ("limSeg", json!(self.sepanjang_garis)), ("ext", t(self.ujung)),
            ("pos", t(self.pos)), ("thick", t(self.tebal)), ("sliceClip", json!(self.potong)), ("showPlane", json!(self.bidang)), ("showProf", json!(self.profil)),
        ] {
            v[n] = x;
        }
    }
}

impl Geom {
    /// `p2fn`: titik lokal → sumbu penampang 2D (denah: E N lapangan; tegak / miring: jarak sepanjang strike, elevasi)
    pub fn ke_2d(&self, off: [f64; 2], p: P3) -> [f64; 2] {
        if self.datar { [p[0] + off[0], p[1] + off[1]] } else { [sd(self.u, self.c, p), p[2]] }
    }
    /// Kebalikan `ke_2d`: titik di bidang sayatan pada posisi `pos`
    pub fn dari_2d(&self, off: [f64; 2], q: [f64; 2], pos: f64) -> P3 {
        if self.datar {
            return [q[0] - off[0], q[1] - off[1], pos];
        }
        let k = (q[1] - self.c[2] - self.n[2] * pos) / self.w[2];
        std::array::from_fn(|i| self.c[i] + self.u[i] * q[0] + self.w[i] * k + self.n[i] * pos)
    }
    /// Sumbu penampang untuk renderer: datar, tegak, ke arah pemirsa
    pub fn sumbu_layar(&self) -> [P3; 3] {
        if self.datar { [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]] } else { [self.u, [0.0, 0.0, 1.0], [self.u[1], -self.u[0], 0.0]] }
    }
    pub fn sumbu(&self) -> [String; 2] {
        if self.datar { ["Easting (m)".into(), "Northing (m)".into()] } else { [format!("Jarak sepanjang strike {}° (m)", js::angka(js::r_fixed(norm_az(self.az), 1))), "Elevasi (m)".into()] }
    }
    /// Arah kamera tegak lurus bidang: (mata relatif, atas), eksagerasi Z diperhitungkan (`viewSection`)
    pub fn kamera(&self, zx: f64) -> (P3, P3) {
        if self.datar {
            return ([0.0, -0.001, 2.5], [0.0, 0.0, 1.0]);
        }
        let n = [self.n[0], self.n[1], self.n[2] / zx];
        let l = dot(n, n).sqrt();
        ([n[0] / l * 2.3, n[1] / l * 2.3, n[2] / l * 2.3 + if self.dip >= 89.9 { 0.15 } else { 0.0 }], [-self.w[0], -self.w[1], -self.w[2] * zx])
    }
}

/// Potongan garis dengan bidang sayatan di `pos`: ruas segitiga permukaan yang terpotong, untuk profil topografi / pit.
pub fn iris_segitiga(t: [P3; 3], g: &Geom, pos: f64) -> Option<[P3; 2]> {
    let d = t.map(|p| sd(g.n, g.c, p) - pos);
    let mut r: Vec<P3> = vec![];
    for (i, j) in [(0, 1), (1, 2), (2, 0)] {
        if (d[i] < 0.0) != (d[j] < 0.0) {
            let f = d[i] / (d[i] - d[j]);
            r.push(std::array::from_fn(|k| t[i][k] + (t[j][k] - t[i][k]) * f));
        }
    }
    (r.len() == 2).then(|| [r[0], r[1]])
}

/// Hasil garis bebas yang ditarik di jendela 3D.
#[derive(Debug, Clone, PartialEq)]
pub enum Bebas {
    Datar(f64),
    Garis { a: [f64; 2], b: [f64; 2], dip: f64, az: f64, seluruh: bool },
}

/// `s3Plane`: dua sinar kamera (dekat, jauh) di ujung garis dan satu di tengahnya → bidang sayatan
pub fn garis_bebas(ar: &Area, r1: [P3; 2], r2: [P3; 2], rm: [P3; 2], tegak: bool) -> Result<Bebas, &'static str> {
    let satuan = |v: P3| {
        let l = dot(v, v).sqrt();
        v.map(|x| x / l)
    };
    let mut n = satuan(cross(kurang(r2[0], r1[0]), kurang(r1[1], r1[0])));
    if !n.iter().all(|v| v.is_finite()) {
        return Err("Garis terlalu pendek.");
    }
    if n[2] < 0.0 {
        n = n.map(|v| -v);
    }
    let zc = (ar.g[4] + ar.g[5]) / 2.0;
    let ctr = [(ar.g[0] + ar.g[1]) / 2.0, (ar.g[2] + ar.g[3]) / 2.0, zc];
    let vd = satuan(kurang(rm[1], rm[0]));
    let kena = |r: [P3; 2]| {
        let d = kurang(r[1], r[0]);
        let den = dot(d, vd);
        let t = if den != 0.0 { dot(kurang(ctr, r[0]), vd) / den } else { 0.0 };
        std::array::from_fn::<f64, 3, _>(|k| r[0][k] + t * d[k])
    };
    let (q1, q2, qm) = (kena(r1), kena(r2), kena(rm));
    let h = hypot(n[0], n[1]);
    let mut dip = acos(n[2].min(1.0)) * 180.0 / PI;
    if tegak {
        if h < 0.08 {
            return Err("Dari sudut pandang ini garis sejajar bidang datar. Tekan Tampak atas atau putar kamera, lalu gambar lagi.");
        }
        dip = 90.0;
    } else if dip < 2.0 {
        return Ok(Bebas::Datar(qm[2]));
    }
    let mut u = [-n[1] / h, n[0] / h, 0.0];
    if tegak && dot(u, kurang(q2, q1)) < 0.0 {
        u = [-u[0], -u[1], 0.0];
    }
    let dd = if tegak { [0.0, 0.0, 1.0] } else { cross(n, u) };
    let mut r = qm;
    if dd[2].abs() > 1e-6 {
        let t = (zc - qm[2]) / dd[2];
        r = [qm[0] + t * dd[0], qm[1] + t * dd[1], zc];
    }
    let (mut t1, mut t2) = (dot(kurang(q1, r), u), dot(kurang(q2, r), u));
    if t1 > t2 {
        (t1, t2) = (t2, t1);
    }
    let dq = dot(kurang(q2, q1), kurang(q2, q1)).sqrt();
    let seluruh = t2 - t1 < 2.0 || (t2 - t1) < 0.5 * dq;
    if seluruh {
        (t1, t2) = (1e18, -1e18);
        for p in ar.sudut() {
            let t = (p[0] - r[0]) * u[0] + (p[1] - r[1]) * u[1];
            t1 = t1.min(t);
            t2 = t2.max(t);
        }
        t1 -= 10.0;
        t2 += 10.0;
    }
    let ujung = |t: f64| [r[0] + t * u[0], r[1] + t * u[1]];
    Ok(Bebas::Garis { a: ujung(t1), b: ujung(t2), dip: (dip * 10.0 + 0.5).floor() / 10.0, az: norm_az(atan2(u[0], u[1]) * 180.0 / PI), seluruh })
}
