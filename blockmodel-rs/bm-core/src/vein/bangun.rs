//! Bangun solid satu periode (`SV.build`) lalu satukan pulau yang bertampalan (`SVB.satukan`).
use super::geometri::{P3, Tri, belah, bersih, ccw, gabung, jarak, jarak_ruas, loft, luas_muka, luas_segitiga, perhalus, pusat, sederhana, sisi_cacat, telinga, volume};
use super::{Param, Vein, ZAtap, boolean, f2};
use crate::asmined::teks;
use crate::js::{self, to_fixed};
use crate::jsmath::{atan2, cos, sin};
use crate::mesh::Mesh;
use crate::poligon::{P2, batas, dalam};
use crate::setelan::angka;
use crate::tin::{Tin, js_hypot, tinz};
use indexmap::IndexMap;
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap};

/// Dua poligon yang bertampalan di satu flitch: luas dan volume yang terhitung ganda
#[derive(Debug, Clone, PartialEq)]
pub struct Tampal {
    pub a: String,
    pub b: String,
    pub top: f64,
    pub luas: f64,
    pub vol: f64,
}
impl Tampal {
    pub(super) fn dari(v: &Value) -> Tampal {
        let f = |k: &str| angka(v.get(k)).unwrap_or(f64::NAN);
        Tampal { a: teks(v.get("a")), b: teks(v.get("b")), top: f("top"), luas: f("area"), vol: f("vol") }
    }
    pub(super) fn ke(&self) -> Value {
        json!({"a": self.a, "b": self.b, "top": js::nilai(self.top), "area": js::nilai(self.luas), "vol": js::nilai(self.vol)})
    }
}
/// Satu solid. `tri` kosong bila hanya ringkasannya yang dibaca dari project.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Pulau {
    pub n: usize,
    pub tri: Vec<Tri>,
    pub n_tri: usize,
    pub vol: f64,
    pub luas: f64,
    pub tertutup: bool,
    pub terbuka: usize,
    pub ganda: usize,
    pub top: f64,
    pub bot: f64,
    pub n_poligon: usize,
    pub n_flitch: usize,
    pub poligon: Vec<String>,
    pub tampak: bool,
}
impl Pulau {
    pub(super) fn dari(v: &Value) -> Pulau {
        let f = |k: &str| angka(v.get(k)).unwrap_or(f64::NAN);
        let u = |k: &str| f(k) as usize;
        Pulau {
            n: u("n"),
            tri: vec![],
            n_tri: u("nt"),
            vol: f("vol"),
            luas: f("area"),
            tertutup: v["closed"] == true,
            terbuka: u("open"),
            ganda: u("dup"),
            top: f("top"),
            bot: f("bot"),
            n_poligon: u("nPoly"),
            n_flitch: u("nLv"),
            poligon: super::daftar_teks(&v["polys"]),
            tampak: v["vis"] != false,
        }
    }
    pub(super) fn ke(&self) -> Value {
        let n = js::nilai;
        json!({"n": self.n, "vol": n(self.vol), "area": n(self.luas), "closed": self.tertutup, "open": self.terbuka, "dup": self.ganda, "top": n(self.top), "bot": n(self.bot),
            "nPoly": self.n_poligon, "nLv": self.n_flitch, "nt": self.n_tri, "polys": self.poligon, "vis": self.tampak})
    }
}
/// Hasil penyatuan pulau
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Uni {
    pub masuk: usize,
    pub keluar: usize,
    pub vol_masuk: f64,
    pub vol: f64,
    /// cangkang yang ikut digabung
    pub gabung: usize,
    pub serpih: usize,
    pub gagal: Vec<String>,
}
impl Uni {
    pub(super) fn dari(v: &Value) -> Option<Uni> {
        let f = |k: &str| angka(v.get(k)).unwrap_or(0.0);
        let u = |k: &str| f(k) as usize;
        v.is_object().then(|| Uni { masuk: u("nIn"), keluar: u("nOut"), vol_masuk: f("volIn"), vol: f("vol"), gabung: u("nGab"), serpih: u("nSerpih"), gagal: super::daftar_teks(&v["gagal"]) })
    }
    pub(super) fn ke(&self) -> Value {
        json!({"nIn": self.masuk, "nOut": self.keluar, "volIn": js::nilai(self.vol_masuk), "vol": js::nilai(self.vol), "nGab": self.gabung, "nSerpih": self.serpih, "gagal": self.gagal})
    }
}
/// Solid yang baru dibangun: titik koordinat lokal dan pulaunya, terbesar dulu
#[derive(Debug, Clone, Default)]
pub struct Bangun {
    pub v: Vec<P3>,
    pub pulau: Vec<Pulau>,
    pub awas: Vec<String>,
    pub info: Vec<String>,
    pub tampal: Vec<Tampal>,
    pub n_tri: usize,
    pub uni: Option<Uni>,
}
impl Bangun {
    /// Volume pulau yang tertutup, seperti `Hasil::volume`
    pub fn volume(&self) -> f64 {
        self.pulau.iter().filter(|p| p.tertutup).fold(0.0, |s, p| s + p.vol)
    }
    /// Satu himpunan segitiga menjadi mesh koordinat dunia; titik bernomor menurut kemunculannya
    pub fn mesh(&self, t: &[Tri], off: P2, nama: String) -> Mesh {
        let mut no: HashMap<usize, u32> = HashMap::new();
        let mut v = vec![];
        let t = t.iter().map(|t| {
            t.map(|i| {
                *no.entry(i).or_insert_with(|| {
                    let p = self.v[i];
                    v.push([p[0] + off[0], p[1] + off[1], p[2]]);
                    v.len() as u32 - 1
                })
            })
        });
        let t = t.collect();
        Mesh { nama, v, t, buang: 0 }
    }
    pub fn ringkas(&self, waktu: String) -> super::Hasil {
        super::Hasil {
            waktu,
            n_tri: self.n_tri,
            awas: self.awas.clone(),
            info: self.info.clone(),
            tampal: self.tampal.clone(),
            pulau: self.pulau.iter().map(|p| Pulau { tri: vec![], ..p.clone() }).collect(),
            uni: self.uni.clone(),
        }
    }
}

struct Simpul {
    id: String,
    nama: String,
    lv: usize,
    b: [f64; 2],
    /// nomor ring
    ring: usize,
    p: Vec<P2>,
    c: P2,
    anak: Vec<usize>,
    induk: Vec<usize>,
    titik: Vec<P3>,
    pulau: usize,
    atas_sambung: bool,
    bawah_sambung: bool,
}

/// `zRoof` / `zIdw`
struct Atap<'a> {
    par: &'a Param,
    top: f64,
    q: &'a [P3],
    tin: Option<Tin>,
}
impl<'a> Atap<'a> {
    fn baru(par: &'a Param, top: f64, q: &'a [P3]) -> Self {
        Atap { par, top, q, tin: if par.z == ZAtap::Tin { tinz(q, 0.0, false) } else { None } }
    }
    fn z(&self, x: f64, y: f64) -> f64 {
        if self.par.z == ZAtap::Datar || self.q.is_empty() {
            return self.top;
        }
        if let Some(z) = self.tin.as_ref().and_then(|t| t.z(x, y)).filter(|z| z.is_finite()) {
            return z;
        }
        let r = if self.par.radius != 0.0 { self.par.radius } else { 6.0 };
        let (mut sw, mut sz) = (0.0, 0.0);
        for q in self.q {
            let (dx, dy) = (q[0] - x, q[1] - y);
            let d2 = dx * dx + dy * dy;
            if d2 > r * r {
                continue;
            }
            if d2 < 4e-4 {
                // sudut poligon = titik pick-up: Z-nya dipakai persis
                return q[2];
            }
            sw += 1.0 / d2;
            sz += 1.0 / d2 * q[2];
        }
        if sw > 0.0 { sz / sw } else { self.top }
    }
}
/// Permukaan satu poligon dari Z sudut-sudutnya
struct Muka {
    l: Vec<P3>,
    tin: Option<Tin>,
}
impl Muka {
    fn z(&self, x: f64, y: f64) -> f64 {
        self.tin.as_ref().and_then(|t| t.z(x, y)).unwrap_or_else(|| {
            let (mut sw, mut sz) = (0.0, 0.0);
            for q in &self.l {
                let (dx, dy) = (q[0] - x, q[1] - y);
                let d2 = dx * dx + dy * dy;
                if d2 < 1e-8 {
                    return q[2];
                }
                sw += 1.0 / d2;
                sz += 1.0 / d2 * q[2];
            }
            sz / sw
        })
    }
}

struct Kerja {
    v: Vec<P3>,
    rings: Vec<Vec<usize>>,
    n: Vec<Simpul>,
    /// simpul yang dipakai (yang digabung keluar dari sini)
    hidup: Vec<usize>,
    lv: Vec<Vec<usize>>,
    awas: Vec<String>,
    info: Vec<String>,
}

pub fn bangun(d: &Vein, i: usize, off: P2) -> Result<Bangun, String> {
    let par = &d.periode[i].par;
    let tingkat = d.tingkat(i);
    let mut k = Kerja { v: vec![], rings: vec![], n: vec![], hidup: vec![], lv: vec![], awas: vec![], info: vec![] };
    // 1. ring tiap poligon (berlawanan jarum jam, Z atap)
    let tol = par.tol_pakai();
    for (li, (b, l)) in tingkat.iter().enumerate() {
        let q: Vec<P3> = d.titik_flitch(b[0], tol).iter().map(|q| [q.p[0] - off[0], q.p[1] - off[1], q.p[2]]).collect();
        let atap = Atap::baru(par, b[0], &q);
        let mut baris = vec![];
        for x in l.iter().filter(|x| x.aktif) {
            let p = ccw(bersih(&x.p));
            if p.len() < 3 {
                continue;
            }
            if !sederhana(&p) {
                k.awas.push(format!("Poligon {} RL {} memotong dirinya sendiri: hasil di situ bisa cacat.", x.label(), f2(x.b[0])));
            }
            let z: Vec<f64> = p.iter().map(|q| atap.z(q[0], q[1])).collect();
            baris.push(k.simpul(x.id.clone(), x.label().into(), li, *b, p, &z, q.clone()));
        }
        k.lv.push(baris);
    }
    if k.n.is_empty() {
        return Err("Belum ada poligon yang aktif.".into());
    }
    let mut tampal = k.tampalan();
    if par.gabung && !tampal.is_empty() {
        k.gabung_tampalan(&mut tampal);
    }
    let pasang = k.pasangan(par, &tingkat);
    // 3. segitiga: dinding, tutup atas (pulau teratas, atap mengikuti pick-up), lantai (terbawah)
    let mut t: Vec<(Tri, usize)> = vec![];
    for &(up, dn, u, d) in &pasang {
        t.extend(loft(&k.v, &k.rings[up], &k.rings[dn], par.cara).into_iter().map(|x| (x, u)));
        k.n[d].atas_sambung = true;
        k.n[u].bawah_sambung = true;
    }
    for &s in &k.hidup {
        let (n, ring) = (&k.n[s], &k.rings[k.n[s].ring]);
        if n.induk.is_empty() || !n.atas_sambung {
            let mut tutup = telinga(&k.v, ring);
            if par.atap_titik {
                let q: Vec<P3> = n.titik.iter().copied().filter(|q| dalam(&n.p, q[0], q[1])).collect();
                tutup = perhalus(&mut k.v, tutup, ring, &q);
            }
            t.extend(tutup.into_iter().map(|x| (x, s)));
        }
        if n.anak.is_empty() || !n.bawah_sambung {
            // lantai datar di RL bawah flitch: dinding tegak dan tutup bawah
            let awal = k.v.len();
            for &r in ring {
                let p = k.v[r];
                k.v.push([p[0], p[1], n.b[1]]);
            }
            let m = ring.len();
            for i in 0..m {
                let j = (i + 1) % m;
                t.extend([([ring[i], awal + i, ring[j]], s), ([ring[j], awal + i, awal + j], s)]);
            }
            let lantai: Vec<usize> = (awal..awal + m).collect();
            t.extend(telinga(&k.v, &lantai).into_iter().map(|x| ([x[0], x[2], x[1]], s)));
        }
    }
    let r = Bangun { n_tri: t.len(), pulau: k.pulau(&t), v: k.v, awas: k.awas, info: k.info, tampal, uni: None };
    Ok(if par.satukan { satukan(r, off) } else { r })
}

impl Kerja {
    #[allow(clippy::too_many_arguments)]
    fn simpul(&mut self, id: String, nama: String, lv: usize, b: [f64; 2], p: Vec<P2>, z: &[f64], titik: Vec<P3>) -> usize {
        let ring = (self.v.len()..self.v.len() + p.len()).collect();
        self.v.extend(p.iter().zip(z).map(|(q, z)| [q[0], q[1], *z]));
        self.rings.push(ring);
        let s = self.n.len();
        self.n.push(Simpul { id, nama, lv, b, ring: self.rings.len() - 1, c: pusat(&p), p, anak: vec![], induk: vec![], titik, pulau: 0, atas_sambung: false, bawah_sambung: false });
        self.hidup.push(s);
        s
    }
    /// 1b. Poligon bertampalan di flitch yang sama: luas diukur dengan kisi, volume gandanya diperingatkan
    fn tampalan(&mut self) -> Vec<Tampal> {
        let mut o = vec![];
        for baris in &self.lv {
            for (ia, &a) in baris.iter().enumerate() {
                for &b in &baris[ia + 1..] {
                    let (a, b) = (&self.n[a], &self.n[b]);
                    let (ba, bb) = (batas(&a.p), batas(&b.p));
                    let (x0, x1, y0, y1) = (ba[0].max(bb[0]), ba[1].min(bb[1]), ba[2].max(bb[2]), ba[3].min(bb[3]));
                    if x1 <= x0 || y1 <= y0 {
                        continue;
                    }
                    let st = (((x1 - x0) * (y1 - y0)).sqrt() / 90.0).max(0.1);
                    let mut n = 0;
                    let mut x = x0 + st / 2.0;
                    while x < x1 {
                        let mut y = y0 + st / 2.0;
                        while y < y1 {
                            n += usize::from(dalam(&a.p, x, y) && dalam(&b.p, x, y));
                            y += st;
                        }
                        x += st;
                    }
                    let luas = n as f64 * st * st;
                    if luas < 0.5 {
                        continue;
                    }
                    let mz = |n: &Simpul| self.rings[n.ring].iter().fold(0.0, |s, &i| s + self.v[i][2]) / self.rings[n.ring].len() as f64;
                    let (za, zb) = (mz(a), mz(b));
                    let vol = luas * (za.min(zb) - a.b[1]).max(0.0);
                    let f = to_fixed;
                    self.awas.push(format!(
                        "RL {}: poligon {} dan {} BERTAMPALAN {} m² (atap rata-rata {} dan {}): sekitar {} m³ terhitung dua kali.",
                        f2(a.b[0]), a.nama, b.nama, f(luas, 1), f(za, 2), f(zb, 2), f(vol, 1)
                    ));
                    o.push(Tampal { a: a.id.clone(), b: b.id.clone(), top: a.b[0], luas, vol });
                }
            }
        }
        o
    }
    /// 1c. Poligon bertampalan digabung per flitch; atapnya permukaan tertinggi
    fn gabung_tampalan(&mut self, tampal: &mut Vec<Tampal>) {
        let mut par: Vec<usize> = (0..self.n.len()).collect();
        fn cari(p: &[usize], mut i: usize) -> usize {
            while p[i] != i {
                i = p[i];
            }
            i
        }
        for o in tampal.iter() {
            let s = |id: &str| self.n.iter().position(|n| n.id == id && (n.b[0] - o.top).abs() < 1e-6);
            if let (Some(a), Some(b)) = (s(&o.a), s(&o.b)) {
                let (a, b) = (cari(&par, a), cari(&par, b));
                par[a] = b;
            }
        }
        let mut g: IndexMap<usize, Vec<usize>> = IndexMap::new();
        (0..self.n.len()).for_each(|i| g.entry(cari(&par, i)).or_default().push(i));
        for m in g.into_values().filter(|m| m.len() > 1) {
            let n0 = &self.n[m[0]];
            let (lv, b) = (n0.lv, n0.b);
            let nama = m.iter().map(|&i| self.n[i].nama.as_str()).collect::<Vec<_>>().join(" + ");
            let Some(u) = m[1..].iter().try_fold(n0.p.clone(), |u, &i| gabung(&u, &self.n[i].p)) else {
                self.awas.push(format!("RL {}: {nama} tidak bisa digabung otomatis (bentuk tampalannya rumit): tetap terpisah, volume tampalan terhitung dua kali.", f2(b[0])));
                continue;
            };
            let u = ccw(bersih(&u));
            let muka: Vec<(&[P2], Muka)> = m
                .iter()
                .map(|&i| {
                    let l: Vec<P3> = self.rings[self.n[i].ring].iter().map(|&i| self.v[i]).collect();
                    (&self.n[i].p[..], Muka { tin: tinz(&l, 0.0, false), l })
                })
                .collect();
            // permukaan tertinggi di (x, y) dan banyak poligon yang memuatnya
            let tinggi = |x: f64, y: f64| {
                let (mut z, mut k) = (-1e18, 0);
                for (p, m) in &muka {
                    if (0..p.len()).any(|e| jarak_ruas([x, y], p[e], p[(e + 1) % p.len()]) < 1e-4) || dalam(p, x, y) {
                        let v = m.z(x, y);
                        if v > z {
                            z = v;
                        }
                        k += 1;
                    }
                }
                (if z > -1e17 { z } else { b[0] }, k)
            };
            let z: Vec<f64> = u.iter().map(|q| tinggi(q[0], q[1]).0).collect();
            let titik = n0.titik.iter().copied().filter(|q| { let h = tinggi(q[0], q[1]); h.1 < 2 || q[2] >= h.0 - 1e-6 }).collect();
            drop(muka);
            let id = m.iter().map(|&i| self.n[i].id.as_str()).collect::<Vec<_>>().join("+");
            let s = self.simpul(id, nama.clone(), lv, b, u, &z, titik);
            self.hidup.retain(|i| !m.contains(i));
            self.lv[lv].retain(|i| !m.contains(i));
            self.lv[lv].push(s);
            let mut luas = 0.0;
            tampal.retain(|o| {
                let ikut = |id: &str| m.iter().any(|&i| self.n[i].id == id);
                let ya = ikut(&o.a) && ikut(&o.b) && (o.top - b[0]).abs() < 1e-6;
                if ya {
                    luas += o.luas;
                }
                !ya
            });
            let awal = format!("RL {}:", f2(b[0]));
            self.awas.retain(|w| !(w.contains("BERTAMPALAN") && w.starts_with(&awal) && m.iter().any(|&i| w.contains(&format!("poligon {} dan ", self.n[i].nama)))));
            self.info.push(format!("RL {}: {nama} bertampalan {} m² → digabung jadi satu tubuh (atap = permukaan tertinggi).", f2(b[0]), to_fixed(luas, 1)));
        }
    }
    /// 2. Pasangan antar flitch berurutan: (ring atas, ring bawah, simpul atas, simpul bawah)
    fn pasangan(&mut self, par: &Param, tingkat: &[([f64; 2], Vec<&super::Poligon>)]) -> Vec<(usize, usize, usize, usize)> {
        for li in 0..self.lv.len().saturating_sub(1) {
            // flitch di antaranya tidak punya poligon = putus
            if (tingkat[li].0[1] - tingkat[li + 1].0[0]).abs() > 1e-3 {
                continue;
            }
            for &a in &self.lv[li] {
                for &b in &self.lv[li + 1] {
                    if jarak(&self.n[a].p, &self.n[b].p) <= par.jarak {
                        self.n[a].anak.push(b);
                        self.n[b].induk.push(a);
                    }
                }
            }
        }
        let mut o = vec![];
        let mut sub: Vec<usize> = vec![];
        for li in 0..self.lv.len().saturating_sub(1) {
            let mut sudah = vec![];
            for a in self.lv[li].clone() {
                if sudah.contains(&a) || self.n[a].anak.is_empty() {
                    continue;
                }
                let (mut u, mut dn, mut st) = (vec![a], vec![], vec![a]);
                while let Some(x) = st.pop() {
                    for &k in &self.n[x].anak {
                        if dn.contains(&k) {
                            continue;
                        }
                        dn.push(k);
                        for &p in &self.n[k].induk {
                            if !u.contains(&p) {
                                u.push(p);
                                st.push(p);
                            }
                        }
                    }
                }
                sudah.extend(&u);
                match (&u[..], &dn[..]) {
                    (&[u], &[d]) => o.push((self.n[u].ring, self.n[d].ring, u, d)),
                    (&[u], _) => o.extend(self.cabang(u, &dn, &mut sub).into_iter().map(|(r, d)| (r, self.n[d].ring, u, d))),
                    (_, &[d]) => o.extend(self.cabang(d, &u, &mut sub).into_iter().map(|(r, u)| (self.n[u].ring, r, u, d))),
                    _ => {
                        self.awas.push(format!("Pertemuan {} poligon RL {} dengan {} poligon di bawahnya: dipasangkan menurut centroid terdekat.", u.len(), f2(self.n[u[0]].b[0]), dn.len()));
                        let mut pakai = vec![];
                        for &u in &u {
                            let c = self.n[u].c;
                            let (mut best, mut bd) = (None, 1e18);
                            for &d in dn.iter().filter(|d| !pakai.contains(*d)) {
                                let e = self.n[d].c;
                                let j = js_hypot(c[0] - e[0], c[1] - e[1]);
                                if j < bd {
                                    (bd, best) = (j, Some(d));
                                }
                            }
                            match best {
                                Some(d) => {
                                    pakai.push(d);
                                    o.push((self.n[u].ring, self.n[d].ring, u, d));
                                }
                                None => self.n[u].anak.clear(),
                            }
                        }
                        dn.iter().filter(|d| !pakai.contains(d)).for_each(|&d| self.n[d].induk.clear());
                    }
                }
            }
        }
        o
    }
    /// `bis`: ring `s` dibelah menurut kelompok pasangannya
    fn cabang(&mut self, s: usize, grup: &[usize], sub: &mut Vec<usize>) -> Vec<(usize, usize)> {
        let ring = self.n[s].ring;
        let ikut: Vec<usize> = self.hidup.iter().map(|&i| self.n[i].ring).chain(sub.iter().copied()).collect();
        let r = self.belah_rekursif(ring, grup, f2(self.n[s].b[0]), &ikut);
        sub.extend(r.iter().map(|o| o.0).filter(|&r| r != ring));
        r
    }
    fn belah_rekursif(&mut self, ring: usize, grup: &[usize], rl: String, ikut: &[usize]) -> Vec<(usize, usize)> {
        if let [g] = grup {
            return vec![(ring, *g)];
        }
        let c: Vec<P2> = grup.iter().map(|&g| self.n[g].c).collect();
        // sumbu utama centroid, dipisah di celah terbesar
        let m = pusat(&c);
        let (mut sxx, mut sxy, mut syy) = (0.0, 0.0, 0.0);
        for q in &c {
            let (dx, dy) = (q[0] - m[0], q[1] - m[1]);
            sxx += dx * dx;
            sxy += dx * dy;
            syy += dy * dy;
        }
        let th = 0.5 * atan2(2.0 * sxy, sxx - syy);
        let (ax, ay) = (cos(th), sin(th));
        let mut urut: Vec<(usize, f64)> = grup.iter().zip(&c).map(|(&g, q)| (g, (q[0] - m[0]) * ax + (q[1] - m[1]) * ay)).collect();
        urut.sort_by(|a, b| a.1.total_cmp(&b.1));
        let (mut bi, mut bg) = (1, -1.0);
        for i in 1..urut.len() {
            let g = urut[i].1 - urut[i - 1].1;
            if g > bg {
                (bg, bi) = (g, i);
            }
        }
        let bagian = [&urut[..bi], &urut[bi..]].map(|u| u.iter().map(|x| x.0).collect::<Vec<_>>());
        let [c1, c2] = [0, 1].map(|i| {
            let g = &bagian[i];
            g.iter().fold([0.0, 0.0], |s, &x| [s[0] + self.n[x].c[0] / g.len() as f64, s[1] + self.n[x].c[1] / g.len() as f64])
        });
        let d = [c2[0] - c1[0], c2[1] - c1[1]];
        let l = js_hypot(d[0], d[1]);
        let l = if l == 0.0 { 1.0 } else { l };
        let belahan = belah(&mut self.v, &mut self.rings, ring, [(c1[0] + c2[0]) / 2.0, (c1[1] + c2[1]) / 2.0], [d[0] / l, d[1] / l], ikut);
        if belahan.iter().all(Option::is_none) {
            return vec![(ring, grup[0])];
        }
        let mut o = vec![];
        for (r, g) in belahan.into_iter().zip(&bagian) {
            match r {
                Some(r) => {
                    self.rings.push(r);
                    o.extend(self.belah_rekursif(self.rings.len() - 1, g, rl.clone(), ikut));
                }
                None => self.awas.push(format!("Cabang di RL {rl}: salah satu poligon pasangannya terlalu ke samping untuk dibelah; poligon itu ditutup sendiri (tidak disambung).")),
            }
        }
        o
    }
    /// 4. Pulau = simpul yang saling terpasang; tiap pulau diperiksa dan volumenya dibuat positif
    fn pulau(&mut self, t: &[(Tri, usize)]) -> Vec<Pulau> {
        let mut n = 0;
        for &s in &self.hidup {
            if self.n[s].pulau > 0 {
                continue;
            }
            n += 1;
            self.n[s].pulau = n;
            let mut st = vec![s];
            while let Some(x) = st.pop() {
                for y in [&self.n[x].anak[..], &self.n[x].induk[..]].concat() {
                    if self.n[y].pulau == 0 {
                        self.n[y].pulau = n;
                        st.push(y);
                    }
                }
            }
        }
        let mut o: Vec<Pulau> = (1..=n)
            .map(|k| {
                let nd: Vec<&Simpul> = self.hidup.iter().map(|&i| &self.n[i]).filter(|n| n.pulau == k).collect();
                let mut tri: Vec<Tri> = t.iter().filter(|(t, s)| self.n[*s].pulau == k && t[0] != t[1] && t[1] != t[2] && t[0] != t[2]).map(|x| x.0).collect();
                // segitiga segaris hanya dibuang bila solidnya tetap tertutup tanpanya
                let nyata: Vec<Tri> = tri.iter().copied().filter(|t| luas_segitiga(&self.v, *t) > 1e-9).collect();
                if nyata.len() == tri.len() || sisi_cacat(&nyata)[0] <= sisi_cacat(&tri)[0] {
                    tri = nyata;
                }
                let mut vol = volume(&self.v, &tri);
                if vol < 0.0 {
                    tri.iter_mut().for_each(|t| t.swap(1, 2));
                    vol = -vol;
                }
                let [terbuka, ganda] = sisi_cacat(&tri);
                let rl: std::collections::HashSet<String> = nd.iter().map(|n| to_fixed(n.b[0], 3)).collect();
                Pulau {
                    n: k,
                    n_tri: tri.len(),
                    vol,
                    luas: luas_muka(&self.v, &tri),
                    tertutup: terbuka == 0 && ganda == 0,
                    terbuka,
                    ganda,
                    top: nd.iter().fold(f64::NEG_INFINITY, |a, n| a.max(n.b[0])),
                    bot: nd.iter().fold(f64::INFINITY, |a, n| a.min(n.b[1])),
                    n_poligon: nd.len(),
                    n_flitch: rl.len(),
                    poligon: nd.iter().map(|n| n.id.clone()).collect(),
                    tampak: true,
                    tri,
                }
            })
            .collect();
        urutkan(&mut o);
        o
    }
}
fn urutkan(o: &mut [Pulau]) {
    o.sort_by(|a, b| b.vol.total_cmp(&a.vol));
    o.iter_mut().enumerate().for_each(|(i, p)| p.n = i + 1);
}

// ---------------------------------------------------------------- satukan pulau
fn kotak(v: &[P3], t: &[Tri]) -> [f64; 6] {
    let mut b = crate::spasial::KOTAK_KOSONG;
    t.iter().flatten().for_each(|&i| crate::spasial::perluas(&mut b, v[i]));
    b
}
fn bertemu(a: &[f64; 6], b: &[f64; 6]) -> bool {
    (0..3).all(|k| a[2 * k] <= b[2 * k + 1] + 1e-6 && b[2 * k] <= a[2 * k + 1] + 1e-6)
}
/// `SVB.satukan`: pulau yang kotak batasnya bersinggungan digabung dengan boolean union; yang lain tidak disentuh
fn satukan(mut r: Bangun, off: P2) -> Bangun {
    let jumlah = |l: &[Pulau]| l.iter().fold(0.0, |s, p| s + p.vol);
    let (masuk, vol_masuk) = (r.pulau.len(), jumlah(&r.pulau));
    let tetap = Uni { masuk, keluar: masuk, vol_masuk, vol: vol_masuk, ..Default::default() };
    // satuan kerja = cangkang tertutup: satu pulau bisa berisi beberapa cangkang yang saling menembus
    let mut is: Vec<Pulau> = vec![];
    for s in &r.pulau {
        let mut p: HashMap<usize, usize> = HashMap::new();
        fn cari(p: &HashMap<usize, usize>, mut i: usize) -> usize {
            while p[&i] != i {
                i = p[&i];
            }
            i
        }
        for t in &s.tri {
            for &v in t {
                p.entry(v).or_insert(v);
            }
            let a = cari(&p, t[0]);
            for &v in &t[1..] {
                let b = cari(&p, v);
                p.insert(b, a);
            }
            // jalan ke akar dipendekkan supaya jaring besar tetap cepat
            p.extend(t.iter().map(|&v| (v, a)));
        }
        let mut c: BTreeMap<usize, Vec<Tri>> = BTreeMap::new();
        s.tri.iter().for_each(|t| c.entry(cari(&p, t[0])).or_default().push(*t));
        if c.len() == 1 {
            is.push(s.clone());
        } else {
            is.extend(c.into_values().map(|tri| Pulau { vol: volume(&r.v, &tri).abs(), tri, ..s.clone() }));
        }
    }
    let b: Vec<[f64; 6]> = is.iter().map(|s| kotak(&r.v, &s.tri)).collect();
    let mut par: Vec<usize> = (0..is.len()).collect();
    let cari = |par: &[usize], mut i: usize| {
        while par[i] != i {
            i = par[i];
        }
        i
    };
    for i in 0..is.len() {
        for j in i + 1..is.len() {
            if bertemu(&b[i], &b[j]) {
                let (a, c) = (cari(&par, i), cari(&par, j));
                par[a] = c;
            }
        }
    }
    let mut g: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    (0..is.len()).for_each(|i| g.entry(cari(&par, i)).or_default().push(i));
    if g.values().all(|g| g.len() == 1) {
        r.uni = Some(tetap);
        return r;
    }
    let mut u = tetap;
    let mut v: Vec<P3> = vec![];
    let mut out: Vec<Pulau> = vec![];
    for g in g.values() {
        let mut tubuh = None;
        if g.len() > 1 {
            let m: Vec<Mesh> = g.iter().map(|&i| r.mesh(&is[i].tri, off, String::new())).collect();
            match boolean::gabung(&m.iter().collect::<Vec<_>>()) {
                Ok(t) => {
                    u.serpih += t.serpih;
                    u.gabung += g.len();
                    tubuh = Some(t.isi);
                }
                Err(e) => u.gagal.push(format!("{}: {e}", g.iter().map(|&i| format!("#{}", is[i].n)).collect::<Vec<_>>().join("+"))),
            }
        }
        let Some(tubuh) = tubuh else {
            for &i in g {
                let mut no = HashMap::new();
                let tri = is[i].tri.iter().map(|t| {
                    t.map(|k| {
                        *no.entry(k).or_insert_with(|| {
                            v.push(r.v[k]);
                            v.len() - 1
                        })
                    })
                });
                let tri = tri.collect();
                out.push(Pulau { tri, ..is[i].clone() });
            }
            continue;
        };
        for (m, vol) in tubuh {
            let o = v.len();
            v.extend(m.v.iter().map(|p| [p[0] - off[0], p[1] - off[1], p[2]]));
            let tri: Vec<Tri> = m.t.iter().map(|t| t.map(|i| o + i as usize)).collect();
            let bx = kotak(&v, &tri);
            let asal: Vec<&Pulau> = g.iter().filter(|&&i| bertemu(&b[i], &bx)).map(|&i| &is[i]).collect();
            let [terbuka, ganda] = sisi_cacat(&tri);
            let mut poligon: Vec<String> = vec![];
            for id in asal.iter().flat_map(|s| &s.poligon) {
                if !poligon.contains(id) {
                    poligon.push(id.clone());
                }
            }
            out.push(Pulau {
                n: 0,
                n_tri: tri.len(),
                vol: vol.abs(),
                luas: luas_muka(&v, &tri),
                tertutup: terbuka == 0 && ganda == 0,
                terbuka,
                ganda,
                top: bx[5],
                bot: bx[4],
                n_poligon: if poligon.is_empty() { asal.iter().map(|s| s.n_poligon).sum() } else { poligon.len() },
                n_flitch: asal.iter().map(|s| s.n_flitch).max().unwrap_or(0),
                poligon,
                tampak: true,
                tri,
            });
        }
    }
    urutkan(&mut out);
    out.iter_mut().for_each(|p| p.n_tri = p.tri.len());
    (u.keluar, u.vol) = (out.len(), jumlah(&out));
    r.awas.extend(u.gagal.iter().map(|g| format!("Satukan pulau {g} -- pulau itu tetap terpisah.")));
    r.n_tri = out.iter().map(|p| p.tri.len()).sum();
    (r.v, r.pulau, r.uni) = (v, out, Some(u));
    r
}
