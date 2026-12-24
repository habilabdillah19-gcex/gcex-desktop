//! Area project: jangkar koordinat lokal dan kotak data (`offX / offY`, `G`), dan perbaikan jangkar yang salah (`SA.reAnchor`).
use crate::js;
use crate::jsmath::{cos, sin};
use crate::model::Model;
use serde_json::{Value, json};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Area {
    pub off: [f64; 2],
    /// kotak data, lokal: x0 x1 y0 y1 z0 z1
    pub g: [f64; 6],
    /// `g` diperluas dengan block model: batas penggeser sayatan. `g` sendiri tidak diubah karena menentukan titik pusat
    /// sayatan yang tersimpan di project.
    pub luas: [f64; 6],
}

fn baris<'a>(d: &'a Value, k: &str) -> impl Iterator<Item = &'a Vec<Value>> {
    d.get(k).and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_array)
}
fn angka(b: &[Value], i: usize) -> f64 {
    b.get(i).and_then(Value::as_f64).unwrap_or(f64::NAN)
}
fn kunci(v: &Value) -> String {
    v.as_str().map_or_else(|| v.to_string(), Into::into)
}

impl Area {
    pub fn dari(d: &Value) -> Area {
        let anch: Option<[f64; 6]> = d.get("anch").and_then(Value::as_array).map(|a| std::array::from_fn(|i| angka(a, i)));
        let mut min = baris(d, "collars").fold([f64::INFINITY; 2], |m, c| [m[0].min(angka(c, 1)), m[1].min(angka(c, 2))]);
        if min[0].is_infinite() {
            min = anch.map_or([0.0; 2], |a| [a[0], a[2]]);
        }
        let off = min.map(|v| (v / 1000.0).floor() * 1000.0);
        let mut g: [f64; 6] = [1e18, -1e18, 1e18, -1e18, 1e18, -1e18];
        let mut sv: HashMap<String, Vec<[f64; 3]>> = HashMap::new();
        for s in baris(d, "surveys") {
            sv.entry(kunci(&s[0])).or_default().push([angka(s, 1), angka(s, 2), angka(s, 3)]);
        }
        let mut dalam: HashMap<String, f64> = HashMap::new();
        for a in baris(d, "assays") {
            let v = dalam.entry(kunci(&a[0])).or_insert(0.0);
            *v = v.max(angka(a, 2));
        }
        for c in baris(d, "collars") {
            let id = kunci(&c[0]);
            let atas = [angka(c, 1) - off[0], angka(c, 2) - off[1], angka(c, 3)];
            let mut s = sv.remove(&id).unwrap_or(vec![[0.0, 90.0, 0.0]]);
            s.sort_by(|a, b| a[0].total_cmp(&b[0]));
            if s[0][0] > 0.0 {
                s.insert(0, [0.0, s[0][1], s[0][2]]);
            }
            let maks = angka(c, 4).max(dalam.get(&id).copied().unwrap_or(0.0));
            for p in [atas, ujung(atas, &s, maks)] {
                for k in 0..3 {
                    g[2 * k] = g[2 * k].min(p[k]);
                    g[2 * k + 1] = g[2 * k + 1].max(p[k]);
                }
            }
        }
        if g[0] > 1e17 {
            g = match anch {
                Some(a) => [a[0] - off[0], a[1] - off[0], a[2] - off[1], a[3] - off[1], a[4], a[5]],
                None => [0.0, 100.0, 0.0, 100.0, 0.0, 100.0],
            };
        }
        Area::baru(off, g)
    }
    pub fn baru(off: [f64; 2], g: [f64; 6]) -> Area {
        Area { off, g, luas: g }
    }
    /// Model yang lebih luas dari area project tetap bisa disayat seluruhnya. Model yang terpisah jauh tidak ikut.
    pub fn sertakan(&mut self, m: &Model) {
        self.luas = self.g;
        if self.terpisah(m) || !m.ext.iter().all(|v| v.abs() < 1e17) {
            return;
        }
        for k in 0..6 {
            let v = m.ext[k] - if k < 4 { self.off[k / 2] } else { 0.0 };
            self.luas[k] = if k % 2 == 0 { self.luas[k].min(v) } else { self.luas[k].max(v) };
        }
    }
    pub fn sudut(&self) -> impl Iterator<Item = [f64; 3]> + '_ {
        (0..8).map(|i| [self.luas[i & 1], self.luas[2 + (i >> 1 & 1)], self.luas[4 + (i >> 2)]])
    }
    /// Model jauh dari area project.
    pub fn terpisah(&self, m: &Model) -> bool {
        let (e, g, o) = (&m.ext, &self.g, &self.off);
        e[1] - o[0] < g[0] - 2000.0 || e[0] - o[0] > g[1] + 2000.0 || e[3] - o[1] < g[2] - 2000.0 || e[2] - o[1] > g[3] + 2000.0
    }
}
/// Posisi lubang di kedalaman `d` (`getXYZ`).
fn ujung(p: [f64; 3], s: &[[f64; 3]], d: f64) -> [f64; 3] {
    let arah = |s: &[f64; 3]| {
        let (d, a) = (s[1].abs() * std::f64::consts::PI / 180.0, s[2] * std::f64::consts::PI / 180.0);
        [cos(d) * sin(a), cos(d) * cos(a), -sin(d)]
    };
    let mut p = p;
    for (i, q) in s.iter().enumerate() {
        let akhir = s.get(i + 1).filter(|b| b[0] <= d);
        let l = akhir.map_or(d, |b| b[0]) - q[0];
        let v = arah(q);
        (0..3).for_each(|k| p[k] += v[k] * l);
        if akhir.is_none() {
            break;
        }
    }
    p
}

/// Kotak seluruh data project tanpa bor (block model, topografi, desain pit), untuk menghitung ulang jangkar ketika salah satunya
/// (`tanpa`) dihapus atau diganti. `None` = tidak ada data lagi.
pub fn kotak_data(d: &Value, m: Option<&Model>, tanpa: &str) -> Option<[f64; 6]> {
    let mut g = m.map_or(crate::spasial::KOTAK_KOSONG, |m| m.ext);
    for k in ["topoData", "pitData"].into_iter().filter(|k| *k != tanpa) {
        baris(d, k).for_each(|p| crate::spasial::perluas(&mut g, [angka(p, 0), angka(p, 1), angka(p, 2)]));
    }
    if g[4] > 1e17 {
        (g[4], g[5]) = (0.0, 100.0);
    }
    (g[1] >= g[0]).then_some(g)
}
/// Batas koordinat project tanpa bor diambil dari block model bila belum ada, atau bila jangkarnya > 100 km dari model.
/// Hasil: data baru dan jumlah titik topografi / pit (> 50 km dari model) yang dibuang.
pub fn jangkar(d: &Value, m: &Model) -> Option<(Value, usize)> {
    if baris(d, "collars").next().is_some() || !m.ext.iter().all(|v| v.is_finite()) {
        return None;
    }
    let baru: Vec<Value> = js::larik(&m.ext);
    let mut d2 = d.clone();
    let Some(_) = d.get("anch").filter(|a| a.is_array()) else {
        d2["anch"] = json!(baru);
        return Some((d2, 0));
    };
    let a = Area::dari(d);
    if (m.ext[0] - a.off[0]).abs() <= 1e5 && (m.ext[2] - a.off[1]).abs() <= 1e5 {
        return None;
    }
    let mut buang = 0;
    for k in ["topoData", "pitData"] {
        if let Some(l) = d2.get_mut(k).and_then(Value::as_array_mut) {
            l.retain(|p| {
                let Some(q) = p.as_array() else { return false };
                let dekat = (angka(q, 0) - (m.ext[0] + m.ext[1]) / 2.0).abs() < 5e4 && (angka(q, 1) - (m.ext[2] + m.ext[3]) / 2.0).abs() < 5e4;
                buang += !dekat as usize;
                dekat
            });
        }
    }
    d2["anch"] = json!(baru);
    Some((d2, buang))
}
