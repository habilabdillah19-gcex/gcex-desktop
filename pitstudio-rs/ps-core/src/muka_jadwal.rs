//! Permukaan jadwal blok per periode dan face position (Pit Schedule cara Klik blok / Otomatis). Port dari Pit Studio HTML:
//! a54 `plFaceMask` / `plFaceLines` / `plFaceStr` / `plFaceDxf`, a105 `plFaceHalus`, a102 `plSurfZ`.
//! Kunci jawaban: `data/jadwal/face45.json.gz` (HTML 0.1.45).

use crate::bentuk_blok::js_round;
use crate::jalur::Kisi;
use crate::js::to_fixed;
use indexmap::{IndexMap, IndexSet};
use std::collections::{HashMap, HashSet};
use std::fmt::Write;

type P3 = [f64; 3];

/// Grid, blok tambang dan urutan selesainya.
pub struct Galian<'a> {
    pub g: &'a Kisi,
    /// tinggi bench (m); lebar strip dan panjang blok dalam kotak
    pub bh: f64,
    pub ns: i64,
    pub nk: i64,
    /// lantai per kotak
    pub fl: &'a [Option<f64>],
    /// blok (k, s, b)
    pub blok: Vec<(i32, i32, i32)>,
    /// blok selesai → periode, urut selesai (`PL.res.done`)
    pub selesai: Vec<(usize, usize)>,
    sel: HashMap<(i32, i32), Vec<usize>>,
}

/// Permukaan sesudah sebuah periode: elevasi, blok yang terakhir digali dan periodenya per kotak.
pub struct Permukaan {
    pub z: Vec<f32>,
    pub blok: Vec<Option<usize>>,
    pub periode: Vec<usize>,
}

/// Urutan blok selesai dari hasil jadwal: fraksi galian dijumlahkan menurut urutan gali.
pub fn urut_selesai(h: &crate::jadwal::HasilJadwal) -> Vec<(usize, usize)> {
    let mut r = vec![1.0f64; h.selesai.len()];
    let mut o = Vec::new();
    for q in &h.periode {
        for &(i, f) in &q.frac {
            r[i] -= f;
            if r[i] <= 1e-6 && h.selesai[i].is_some() {
                o.push((i, q.p));
                r[i] = f64::INFINITY;
            }
        }
    }
    o
}

impl<'a> Galian<'a> {
    #[allow(clippy::too_many_arguments)]
    pub fn new(g: &'a Kisi, bh: f64, (ns, nk): (i64, i64), fl: &'a [Option<f64>], strip: &[Option<i32>], blokx: &[Option<i32>], blok: Vec<(i32, i32, i32)>, selesai: Vec<(usize, usize)>) -> Self {
        let mut sel: HashMap<(i32, i32), Vec<usize>> = HashMap::new();
        for c in 0..g.nx * g.ny {
            if let (Some(s), Some(b)) = (strip[c], blokx[c]) {
                sel.entry((s, b)).or_default().push(c);
            }
        }
        Galian { g, bh, ns: ns.max(1), nk: nk.max(1), fl, blok, selesai, sel }
    }

    fn z0(&self, c: usize) -> f64 {
        self.g.z0[c] as f64
    }
    /// `R.fl[c]` (NaN bila di luar)
    fn lantai(&self, c: usize) -> f64 {
        self.fl[c].unwrap_or(f64::NAN)
    }

    /// `plFaceMask`: kotak tergali kumulatif s/d periode `p`, per bench (urut selesai)
    fn topeng(&self, p: usize) -> IndexMap<i32, IndexSet<usize>> {
        let mut m: IndexMap<i32, IndexSet<usize>> = IndexMap::new();
        for &(i, _) in self.selesai.iter().filter(|q| q.1 <= p) {
            let (k, s, b) = self.blok[i];
            let t = m.entry(k).or_default();
            for &c in self.sel.get(&(s, b)).into_iter().flatten() {
                let top = self.z0(c).min((k + 1) as f64 * self.bh);
                let bot = self.lantai(c).max(k as f64 * self.bh);
                if top > bot + 1e-3 {
                    t.insert(c);
                }
            }
        }
        m
    }

    /// `plFaceLines`: garis batas galian kumulatif per bench
    pub fn garis(&self, p: usize) -> Vec<Vec<P3>> {
        type S = (i64, i64);
        let (nx, ny) = (self.g.nx, self.g.ny);
        let mut out = Vec::new();
        for (k, s) in self.topeng(p) {
            let z = k as f64 * self.bh;
            let mut e: IndexMap<S, Vec<S>> = IndexMap::new();
            let mut add = |a: S, b: S| {
                e.entry(a).or_default().push(b);
                e.entry(b).or_default().push(a);
            };
            for &c in &s {
                let (i, j) = ((c % nx) as i64, (c / nx) as i64);
                if j == 0 || !s.contains(&(c - nx)) {
                    add((i, j), (i + 1, j));
                }
                if i as usize == nx - 1 || !s.contains(&(c + 1)) {
                    add((i + 1, j), (i + 1, j + 1));
                }
                if j as usize == ny - 1 || !s.contains(&(c + nx)) {
                    add((i, j + 1), (i + 1, j + 1));
                }
                if i == 0 || !s.contains(&(c - 1)) {
                    add((i, j), (i, j + 1));
                }
            }
            let ek = |a: S, b: S| if a < b { (a, b) } else { (b, a) };
            let mut used: HashSet<(S, S)> = HashSet::new();
            for (&a0, l0) in &e {
                for &b0 in l0 {
                    if !used.insert(ek(a0, b0)) {
                        continue;
                    }
                    let mut l = vec![a0, b0];
                    let mut b = b0;
                    while let Some(&n) = e[&b].iter().find(|&&q| !used.contains(&ek(b, q))) {
                        used.insert(ek(b, n));
                        l.push(n);
                        b = n;
                    }
                    out.push(self.halus(&l).into_iter().map(|q| { let w = self.g.sudut(q[0], q[1]); [w[0], w[1], z] }).collect());
                }
            }
        }
        out
    }

    /// `plFaceHalus`: ruas tangga yang bukan garis batas blok dihaluskan (Chaikin 2×)
    fn halus(&self, l: &[(i64, i64)]) -> Vec<[f64; 2]> {
        let p: Vec<[f64; 2]> = l.iter().map(|q| [q.0 as f64, q.1 as f64]).collect();
        if p.len() < 3 {
            return p;
        }
        let (i0, j0) = (js_round(self.g.s0 / self.g.bx) as i64, js_round(self.g.t0 / self.g.by) as i64);
        let on_b = |a: (i64, i64), b: (i64, i64)| if a.1 == b.1 { (j0 + a.1).rem_euclid(self.ns) == 0 } else if a.0 == b.0 { (i0 + a.0).rem_euclid(self.nk) == 0 } else { false };
        let n = p.len() - 1;
        let tutup = l[0] == l[n];
        let mid = |m: usize| [(p[m][0] + p[m + 1][0]) / 2.0, (p[m][1] + p[m + 1][1]) / 2.0];
        let sb: Vec<bool> = (0..n).map(|m| on_b(l[m], l[m + 1])).collect();
        let Some(pertama) = sb.iter().position(|&v| v) else {
            let mut q: Vec<[f64; 2]> = (0..n).map(mid).collect();
            if !tutup {
                q.insert(0, p[0]);
                q.push(p[n]);
                return chaikin(q);
            }
            q.push(q[0]);
            let mut s = chaikin(q);
            *s.last_mut().unwrap() = s[0];
            return s;
        };
        let st = if tutup { pertama } else { 0 };
        let mut out: Vec<[f64; 2]> = Vec::new();
        let mut run: Vec<[f64; 2]> = Vec::new();
        fn flush(run: &mut Vec<[f64; 2]>, out: &mut Vec<[f64; 2]>, end: [f64; 2]) {
            if run.is_empty() {
                return;
            }
            run.push(end);
            let s = chaikin(std::mem::take(run));
            let lompat = usize::from(!out.is_empty());
            out.extend(s.into_iter().skip(lompat));
        }
        for m in 0..n {
            let k = if tutup { (st + m) % n } else { m };
            if sb[k] {
                flush(&mut run, &mut out, p[k]);
                if out.is_empty() {
                    out.push(p[k]);
                }
                out.push(p[k + 1]);
            } else {
                if run.is_empty() {
                    run.push(out.last().copied().unwrap_or(p[k]));
                }
                run.push(mid(k));
            }
        }
        flush(&mut run, &mut out, if tutup { p[st] } else { p[n] });
        out
    }

    /// `plSurfZ`: topografi diturunkan oleh blok yang selesai s/d periode `p` (None = topografi awal)
    pub fn permukaan(&self, p: Option<usize>) -> Permukaan {
        let n = self.g.nx * self.g.ny;
        let mut o = Permukaan { z: self.g.z0.clone(), blok: vec![None; n], periode: vec![0; n] };
        let mut per = vec![usize::MAX; self.blok.len()];
        self.selesai.iter().for_each(|q| per[q.0] = q.1);
        let Some(p) = p else { return o };
        for (i, &(k, s, b)) in self.blok.iter().enumerate().filter(|q| per[q.0] <= p) {
            let (bt, tt) = (k as f64 * self.bh, (k + 1) as f64 * self.bh);
            for &c in self.sel.get(&(s, b)).into_iter().flatten() {
                let z0 = self.z0(c);
                let bot = self.lantai(c).max(bt);
                if !z0.is_finite() || z0.min(tt) <= bot + 1e-3 || !(bot < o.z[c] as f64 - 1e-3) {
                    continue;
                }
                (o.z[c], o.blok[c], o.periode[c]) = (bot as f32, Some(i), per[i]);
            }
        }
        o
    }

    /// `plFaceStr`: garis face position periode `per` (nomor string = periode + 1)
    pub fn str(&self, nama: &str, tgl: &str, lab: &[(usize, String)]) -> String {
        let mut o = format!("{nama}_face,{tgl},,ssi_styles:survey.ssi\r\n0, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000\r\n");
        for (p, lab) in lab {
            let lab = lab.replace(',', " ");
            for l in self.garis(*p) {
                for v in l {
                    let _ = write!(o, "{}, {}, {}, {}, face_periode_{}, {lab}\r\n", p + 1, to_fixed(v[1], 3), to_fixed(v[0], 3), to_fixed(v[2], 3), p + 1);
                }
                o += "0, 0.000, 0.000, 0.000,\r\n";
            }
        }
        o + "0, 0.000, 0.000, 0.000, END\r\n"
    }

    /// `plFaceDxf`: 3DFACE permukaan sesudah periode `p` (layer FACE_P<n>)
    pub fn dxf(&self, p: usize) -> String {
        let (nx, ny) = (self.g.nx, self.g.ny);
        let mut z = self.g.z0.clone();
        for (k, s) in self.topeng(p) {
            for c in s {
                z[c] = (z[c] as f64).min(self.lantai(c).max(k as f64 * self.bh)) as f32;
            }
        }
        let mut o = String::from("0\nSECTION\n2\nHEADER\n9\n$ACADVER\n1\nAC1009\n0\nENDSEC\n0\nSECTION\n2\nENTITIES\n");
        for j in 0..ny {
            for i in 0..nx {
                let v = z[j * nx + i] as f64;
                if v.is_nan() {
                    continue;
                }
                let q = [(0, 0), (1, 0), (1, 1), (0, 1)].map(|(a, b)| self.g.sudut((i + a) as f64, (j + b) as f64));
                let zt = to_fixed(v, 3);
                for t in [[0, 1, 2, 2], [0, 2, 3, 3]] {
                    let _ = write!(o, "0\n3DFACE\n8\nFACE_P{}\n", p + 1);
                    for (n, &a) in t.iter().enumerate() {
                        let _ = write!(o, "{}\n{}\n{}\n{}\n{}\n{zt}\n", 10 + n, to_fixed(q[a][0], 3), 20 + n, to_fixed(q[a][1], 3), 30 + n);
                    }
                }
            }
        }
        o + "0\nENDSEC\n0\nEOF\n"
    }
}

fn chaikin(mut q: Vec<[f64; 2]>) -> Vec<[f64; 2]> {
    for _ in 0..2 {
        if q.len() < 3 {
            return q;
        }
        let mut o = vec![q[0]];
        for w in q.windows(2) {
            o.push([0, 1].map(|i| 0.75 * w[0][i] + 0.25 * w[1][i]));
            o.push([0, 1].map(|i| 0.25 * w[0][i] + 0.75 * w[1][i]));
        }
        o.push(q[q.len() - 1]);
        q = o;
    }
    q
}
