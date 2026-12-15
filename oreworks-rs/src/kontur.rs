//! Kontur poligon dari TIN — port `konturTIN` Ore Works HTML (pemilik 28 Nov 2026) beserta aturan
//! bawaan `sfBuild` untuk topografi: berkas bergaya pick-up (banyak RL per string) otomatis memakai
//! kontur (`kt`), berkas kontur memakai sisi segitiga maks otomatis (`maxE`, mode `tepi`).
//! Urutan `Map` JavaScript (urutan sisip) ditiru agar poligon dan urutannya sama.

use crate::model::{JenisPermukaan, Permukaan};
use crate::tin::{tin, Tin};
use serde_json::{json, Value as J};
use std::collections::HashMap;

/// Kunci titik ujung segmen: rusuk TIN (`ek(p,q)`) atau titik batas (`'v'+i`).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Kunci {
    Rusuk(u32, u32),
    Titik(u32),
}

fn ek(p: u32, q: u32) -> Kunci {
    if p < q { Kunci::Rusuk(p, q) } else { Kunci::Rusuk(q, p) }
}

/// Peta berurutan sisip (seperti `Map` JavaScript).
struct Urut<K, V> {
    i: HashMap<K, usize>,
    v: Vec<(K, V)>,
}

impl<K: std::hash::Hash + Eq + Clone, V> Urut<K, V> {
    fn new() -> Self {
        Urut { i: HashMap::new(), v: Vec::new() }
    }
    fn ambil(&mut self, k: &K, baru: impl FnOnce() -> V) -> &mut V {
        let n = match self.i.get(k) {
            Some(&n) => n,
            None => {
                self.i.insert(k.clone(), self.v.len());
                self.v.push((k.clone(), baru()));
                self.v.len() - 1
            }
        };
        &mut self.v[n].1
    }
    fn get(&self, k: &K) -> Option<&V> {
        self.i.get(k).map(|&n| &self.v[n].1)
    }
}

/// Titik kontur `[E, N, RL]` + penanda titik batas TIN (tidak digeser Chaikin).
type Tk = ([f64; 3], bool);
type Seg = [(Kunci, Tk); 2];

#[derive(Debug, Clone)]
pub struct Kontur {
    pub z: f64,
    pub pts: Vec<[f64; 3]>,
    pub tutup: bool,
    /// titik batas area (bukan garis kontur)
    pub b: Vec<bool>,
}

#[derive(Debug, Clone)]
pub struct HasilKontur {
    pub d: f64,
    pub max_e: f64,
    pub k: Vec<Kontur>,
    pub z0: f64,
    pub z1: f64,
    /// rusuk batas TIN (dipakai satu segitiga)
    pub b: Vec<[u32; 2]>,
}

#[derive(Debug, Clone, Copy)]
pub struct Opsi {
    pub d: f64,
    pub max_e: f64,
    pub halus: u32,
    pub tutup: bool,
    pub min_l: Option<f64>,
}

impl Default for Opsi {
    fn default() -> Self {
        Opsi { d: 0.0, max_e: 0.0, halus: 2, tutup: true, min_l: None }
    }
}

fn js_round(v: f64) -> f64 {
    (v + 0.5).floor()
}

/// `nice(v)`
fn nice(v: f64) -> f64 {
    let p = 10f64.powf(v.log10().floor());
    let m = v / p;
    (if m <= 1.0 { 1.0 } else if m <= 2.0 { 2.0 } else if m <= 5.0 { 5.0 } else { 10.0 }) * p
}

/// Sisi segitiga maks otomatis: 5 × median sisi (contoh ≤ 4000 segitiga), dibatasi 10–60 m.
pub fn max_e_otomatis(x: &[f64], y: &[f64], t: &[u32]) -> f64 {
    let mut e = Vec::new();
    let st = 1.max(t.len() / 3 / 4000);
    let mut k = 0;
    while k < t.len() {
        for j in 0..3 {
            let (a, b) = (t[k + j] as usize, t[k + (j + 1) % 3] as usize);
            e.push((x[a] - x[b]).hypot(y[a] - y[b]));
        }
        k += 3 * st;
    }
    e.sort_by(|p, q| p.partial_cmp(q).unwrap());
    let m = e.get(e.len() >> 1).copied().filter(|v| *v != 0.0 && !v.is_nan()).unwrap_or(5.0);
    (m * 5.0).max(10.0).min(60.0)
}

/// Port `konturTIN(X, Y, Z, T, o)`.
pub fn kontur_tin(x: &[f64], y: &[f64], z: &[f64], t: &[u32], o: Opsi) -> HasilKontur {
    let (mut z0, mut z1) = (1e18f64, -1e18f64);
    for &v in z {
        if v < z0 {
            z0 = v;
        }
        if v > z1 {
            z1 = v;
        }
    }
    let d = if o.d > 0.0 { o.d } else { nice(((z1 - z0) / 60.0).max(1e-6)) };
    let max_e = if o.max_e > 0.0 { o.max_e } else { max_e_otomatis(x, y, t) };
    let me2 = max_e * max_e;
    let eps = d * 1e-6;
    let zz = |i: usize| {
        let v = z[i];
        let r = v / d;
        if (r - js_round(r)).abs() < 1e-9 { v + eps } else { v }
    };
    let kunci_l = |l: f64| format!("{l:.6}");
    let mut seg: Urut<String, (f64, Vec<Seg>)> = Urut::new();
    let tambah = |seg: &mut Urut<String, (f64, Vec<Seg>)>, l: f64, s: Seg| {
        let k = kunci_l(l);
        let z = k.parse::<f64>().unwrap();
        seg.ambil(&k, || (z, Vec::new())).1.push(s);
    };
    let mut ecount: Urut<Kunci, u32> = Urut::new();
    let d2 = |a: usize, b: usize| (x[a] - x[b]).powi(2) + (y[a] - y[b]).powi(2);
    for k in (0..t.len()).step_by(3) {
        let (a, b, c) = (t[k] as usize, t[k + 1] as usize, t[k + 2] as usize);
        if d2(a, b) > me2 || d2(b, c) > me2 || d2(c, a) > me2 {
            continue;
        }
        for (p, q) in [(a, b), (b, c), (c, a)] {
            *ecount.ambil(&ek(p as u32, q as u32), || 0) += 1;
        }
        let (za, zb, zc) = (zz(a), zz(b), zz(c));
        let lo = za.min(zb).min(zc);
        let hi = za.max(zb).max(zc);
        let mut l = (lo / d).ceil() * d;
        while l < hi {
            if l > lo {
                let mut p_ = Vec::new();
                for (p, q, zp, zq) in [(a, b, za, zb), (b, c, zb, zc), (c, a, zc, za)] {
                    if (zp < l) != (zq < l) {
                        let s = (l - zp) / (zq - zp);
                        p_.push((ek(p as u32, q as u32), ([x[p] + (x[q] - x[p]) * s, y[p] + (y[q] - y[p]) * s, l], false)));
                    }
                }
                if p_.len() == 2 {
                    tambah(&mut seg, l, [p_[0], p_[1]]);
                }
            }
            l += d;
        }
    }
    let bt: Vec<[u32; 2]> = ecount
        .v
        .iter()
        .filter(|(_, c)| *c == 1)
        .map(|(k, _)| match k {
            Kunci::Rusuk(p, q) => [*p, *q],
            Kunci::Titik(_) => unreachable!(),
        })
        .collect();
    if o.tutup {
        let mut ls = Vec::new();
        let mut l = (z0 / d).ceil() * d;
        while l < z1 {
            ls.push(l);
            l += d;
        }
        for &l in &ls {
            for &[p, q] in &bt {
                let (pi, qi) = (p as usize, q as usize);
                let (zp, zq) = (zz(pi), zz(qi));
                let (ap, aq) = (zp >= l, zq >= l);
                if !ap && !aq {
                    continue;
                }
                let v = |i: u32| (Kunci::Titik(i), ([x[i as usize], y[i as usize], l], true));
                if ap && aq {
                    tambah(&mut seg, l, [v(p), v(q)]);
                } else {
                    let s = (l - zp) / (zq - zp);
                    let ii = (ek(p, q), ([x[pi] + (x[qi] - x[pi]) * s, y[pi] + (y[qi] - y[pi]) * s, l], false));
                    tambah(&mut seg, l, [if ap { v(p) } else { v(q) }, ii]);
                }
            }
        }
    }
    let mut out: Vec<(f64, Vec<Tk>, bool)> = Vec::new();
    for (_, (lz, s)) in &seg.v {
        let mut adj: Urut<Kunci, Vec<usize>> = Urut::new();
        for (i, sg) in s.iter().enumerate() {
            for e in 0..2 {
                adj.ambil(&sg[e].0, Vec::new).push(i);
            }
        }
        let mut used = vec![false; s.len()];
        let proses = |i0: usize, key0: Kunci, used: &mut Vec<bool>, out: &mut Vec<(f64, Vec<Tk>, bool)>| {
            if used[i0] {
                return;
            }
            let s0 = &s[i0];
            let e0 = if s0[0].0 == key0 { 0 } else { 1 };
            let mut pts = vec![s0[e0].1];
            let mut i = Some(i0);
            let mut key = key0;
            while let Some(ii) = i {
                if used[ii] {
                    break;
                }
                used[ii] = true;
                let sg = &s[ii];
                let e = if sg[0].0 == key { 0 } else { 1 };
                pts.push(sg[1 - e].1);
                key = sg[1 - e].0;
                i = adj.get(&key).and_then(|v| v.iter().copied().find(|&j| !used[j]));
            }
            let cl = key == s0[e0].0 && pts.len() > 3;
            if cl {
                pts.pop();
            }
            if pts.len() >= 2 {
                out.push((*lz, pts, cl));
            }
        };
        for (key, v) in &adj.v {
            if v.len() == 1 {
                proses(v[0], *key, &mut used, &mut out);
            }
        }
        for i in 0..s.len() {
            if !used[i] {
                proses(i, s[i][0].0, &mut used, &mut out);
            }
        }
    }
    // Chaikin; titik batas TIN tidak digeser
    let h = o.halus;
    if h > 0 {
        for (cz, p, tutup) in out.iter_mut() {
            for _ in 0..h {
                let m = p.len();
                if m < 3 {
                    break;
                }
                let mut q: Vec<Tk> = Vec::new();
                let cut = |a: &Tk, b: &Tk, w: f64| -> Tk { ([a.0[0] * (1.0 - w) + b.0[0] * w, a.0[1] * (1.0 - w) + b.0[1] * w, *cz], false) };
                if !*tutup {
                    q.push(p[0]);
                }
                let n = if *tutup { m } else { m - 1 };
                for i in 0..n {
                    let (a, b) = (&p[i], &p[(i + 1) % m]);
                    if a.1 && (*tutup || i > 0) {
                        q.push(*a);
                    }
                    if !(a.1 && b.1) {
                        if !a.1 {
                            q.push(cut(a, b, 0.25));
                        }
                        if !b.1 {
                            q.push(cut(a, b, 0.75));
                        }
                    }
                }
                if !*tutup {
                    q.push(p[m - 1]);
                }
                *p = q;
            }
        }
    }
    let min_l = o.min_l.unwrap_or(d * 2.0);
    let k = out
        .into_iter()
        .map(|(cz, p, tutup)| Kontur { z: cz, b: p.iter().map(|q| q.1).collect(), pts: p.iter().map(|q| [q.0[0], q.0[1], cz]).collect(), tutup })
        .filter(|c| c.pts.windows(2).map(|w| (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1])).sum::<f64>() >= min_l)
        .collect();
    HasilKontur { d, max_e, k, z0, z1, b: bt }
}

/// `gayaKontur(s)`: tiap string satu RL.
pub fn gaya_kontur(s: &Permukaan) -> bool {
    let (mut n, mut k) = (0usize, 0usize);
    for l in s.garis.iter().filter(|l| l.len() >= 3) {
        n += 1;
        let z = l[0][2];
        if l.iter().all(|q| (q[2] - z).abs() < 1e-3) {
            k += 1;
        }
    }
    n >= 5 && k as f64 / n as f64 > 0.8
}

/// `gayaPickup(s)`: sebagian besar string (≥ 5 titik) punya lebih dari 3 RL berbeda.
pub fn gaya_pickup(s: &Permukaan) -> bool {
    if s.garis.is_empty() {
        return false;
    }
    let (mut banyak, mut n) = (0usize, 0usize);
    for l in s.garis.iter().filter(|l| l.len() >= 5) {
        n += 1;
        let mut st = std::collections::HashSet::new();
        for q in l {
            st.insert(js_round(q[2] * 10.0) as i64);
            if st.len() > 3 {
                break;
            }
        }
        if st.len() > 3 {
            banyak += 1;
        }
    }
    n > 0 && banyak as f64 / n as f64 > 0.5
}

/// Opsi kontur dari `s.kt` (`hasil(s)` HTML).
pub fn opsi_kt(kt: &J) -> Opsi {
    let f = |k: &str| kt[k].as_f64().filter(|v| !v.is_nan()).unwrap_or(0.0);
    Opsi { d: f("d"), max_e: f("maxE"), halus: kt["halus"].as_f64().map(|v| v as u32).unwrap_or(2), tutup: true, min_l: None }
}

/// Kontur tampil permukaan (`sfKontur(s)`): `None` bila `kt.on` tidak aktif.
pub fn kontur_permukaan(s: &Permukaan, t: &Tin) -> Option<HasilKontur> {
    let kt = s.kt.as_ref().filter(|k| k["on"] == true)?;
    Some(kontur_tin(&t.x, &t.y, &t.z, &t.t, opsi_kt(kt)))
}

/// Aturan `sfBuild` HTML untuk topografi (impor baru dan project yang dibuka):
/// - belum punya `kt` dan bergaya pick-up → `kt = {on, d:0, maxE:0, halus:2, auto:1}`
/// - berkas kontur tanpa `kt` / saringan / `maxE` → `maxE` = sisi maks otomatis (dibulatkan ke atas), `maxEm` = "tepi"
/// - `kt.auto == 1` tanpa `maxE` → `maxE` otomatis, `maxEm` = "tepi", `kt.auto` = 2
pub fn terapkan_bawaan(s: &mut Permukaan, origin: [f64; 3]) {
    if s.jenis != JenisPermukaan::Topo {
        return;
    }
    if s.kt.is_none() && gaya_pickup(s) {
        s.kt = Some(json!({"on": true, "d": 0, "maxE": 0, "halus": 2, "auto": 1}));
    }
    let perlu_kontur = s.kt.is_none() && !(s.max_e > 0.0) && gaya_kontur(s);
    let perlu_kt = s.kt.as_ref().is_some_and(|k| k["on"] == true && k["auto"].as_f64() == Some(1.0)) && !(s.max_e > 0.0);
    if !perlu_kontur && !perlu_kt {
        return;
    }
    let Ok(t) = tin(s, origin) else { return };
    if s.kt.is_none() && !t.dimask && !(s.max_e > 0.0) && gaya_kontur(s) {
        s.max_e = max_e_otomatis(&t.x, &t.y, &t.t).ceil();
        s.max_em = Some("tepi".into());
        return;
    }
    if let Some(kt) = s.kt.as_mut().filter(|k| k["on"] == true) {
        if kt["auto"].as_f64() == Some(1.0) && !(s.max_e > 0.0) {
            let me = if kt["maxE"].as_f64().is_some_and(|v| v > 0.0) { kt["maxE"].as_f64().unwrap() } else { max_e_otomatis(&t.x, &t.y, &t.t) };
            kt["auto"] = json!(2);
            s.max_e = me.ceil();
            s.max_em = Some("tepi".into());
        }
    }
}

/// Urutan kunci `kt` seperti HTML (`on, d, maxE, halus, auto`, lalu kunci lain).
pub fn kt_urut(kt: J) -> J {
    let J::Object(mut o) = kt else { return kt };
    let mut m = serde_json::Map::new();
    for k in ["on", "d", "maxE", "halus", "auto"] {
        if let Some(v) = o.remove(k) {
            m.insert(k.into(), v);
        }
    }
    m.extend(o);
    J::Object(m)
}
