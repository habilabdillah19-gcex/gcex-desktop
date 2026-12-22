//! Ekspor data bor terfilter (port `f2exp` HTML): Collar, Survey, Assay, Geologi CSV dari lubang & interval
//! yang lolos filter. Dipakai juga oleh "Ekspor kampanye sebagai dataset" (`KP.hanya`).
use crate::bor::js_angka;
use crate::model::{Dataset, Iv, Lubang, Project};
use serde_json::Value as J;
use std::collections::HashMap;

/// `activeHoles`: (lubang, indeks dataset) semua dataset menyala; Hole_ID sama → dataset terakhir (kecuali append),
/// urutan = kemunculan pertama (seperti `Map` JavaScript).
pub fn lubang_aktif<'a>(p: &'a Project, on: &dyn Fn(usize) -> bool) -> Vec<(&'a Lubang, usize)> {
    let mut idx: HashMap<&str, usize> = HashMap::new();
    let mut out: Vec<(&Lubang, usize)> = Vec::new();
    for (i, d) in p.dataset.iter().enumerate() {
        if !on(i) {
            continue;
        }
        for h in &d.lubang {
            match idx.get(h.id.as_str()) {
                Some(&k) => {
                    if !d.append {
                        out[k] = (h, i);
                    }
                }
                None => {
                    idx.insert(&h.id, out.len());
                    out.push((h, i));
                }
            }
        }
    }
    out
}

/// `geoActive` / `asActive`: interval per Hole_ID dari dataset menyala (append: yang pertama menang),
/// urutan seperti `Map` JavaScript (posisi kemunculan pertama).
pub fn interval_aktif<'a>(p: &'a Project, on: &dyn Fn(usize) -> bool, ambil: fn(&Dataset) -> &crate::model::IntervalPerLubang) -> Vec<(&'a str, &'a Vec<Iv>)> {
    let mut idx: HashMap<&str, usize> = HashMap::new();
    let mut g: Vec<(&str, &Vec<Iv>)> = Vec::new();
    for (i, d) in p.dataset.iter().enumerate() {
        if !on(i) {
            continue;
        }
        for (id, iv) in ambil(d).iter() {
            match idx.get(id.as_str()) {
                Some(&k) => {
                    if !d.append {
                        g[k].1 = iv;
                    }
                }
                None => {
                    idx.insert(id.as_str(), g.len());
                    g.push((id.as_str(), iv));
                }
            }
        }
    }
    g
}

/// `ivPass`: topografi di titik tengah interval, `passPos` (geologi / pit / poligon), lalu kadar Au segmen `h.au`.
/// `aa` = interval assay aktif lubang itu (untuk filter kadar unsur selain Au).
pub fn iv_lolos(fl: &crate::saring::FilterBor, topo: Option<&dyn Fn(f64, f64) -> f64>, pos: Option<&dyn Fn(&Lubang, [f64; 3], f64) -> bool>, aa: Option<&[Iv]>, h: &Lubang, f: f64, t: f64) -> bool {
    let d = (f + t) / 2.0;
    let cum = cum_p(&h.p);
    let p = pos_at(&h.p, &cum, d);
    if fl.topo {
        if let Some(tz) = topo.map(|z| z(p[0], p[1])) {
            if !tz.is_nan() && p[2] > tz {
                return false;
            }
        }
    }
    if let Some(u) = pos {
        if !u(h, p, d) {
            return false;
        }
    }
    if let Some((lo, hi)) = fl.rentang_kadar() {
        let v = match fl.el_kadar() {
            Some(el) => Some(crate::unsur::nilai_pada(aa.unwrap_or(&[]), d, el)),
            None => au_pada(h, &cum, d),
        };
        match v {
            Some(v) if v.is_finite() && v >= lo && v <= hi => {}
            _ => return false,
        }
    }
    true
}

/// `cumP` (meter)
pub fn cum_p(p: &[[f64; 3]]) -> Vec<f64> {
    let mut c = vec![0.0];
    for w in p.windows(2) {
        let l = ((w[1][0] - w[0][0]).powi(2) + (w[1][1] - w[0][1]).powi(2) + (w[1][2] - w[0][2]).powi(2)).sqrt();
        c.push(c[c.len() - 1] + l);
    }
    c
}

/// `posAt`: titik (relatif origin) pada kedalaman d
pub fn pos_at(p: &[[f64; 3]], cum: &[f64], d: f64) -> [f64; 3] {
    for i in 0..cum.len().saturating_sub(1) {
        if d <= cum[i + 1] || i + 2 == cum.len() {
            let t = if cum[i + 1] > cum[i] { ((d - cum[i]) / (cum[i + 1] - cum[i])).clamp(0.0, 1.0) } else { 0.0 };
            return [p[i][0] + (p[i + 1][0] - p[i][0]) * t, p[i][1] + (p[i + 1][1] - p[i][1]) * t, p[i][2] + (p[i + 1][2] - p[i][2]) * t];
        }
    }
    p[0]
}

/// nilai Au interval pada kedalaman d (`ivPass` → `h.au[k]` segmen yang memuat d)
pub fn au_pada(h: &Lubang, cum: &[f64], d: f64) -> Option<f64> {
    let k = (0..cum.len().saturating_sub(1)).find(|&i| cum[i] <= d && d < cum[i + 1])?;
    h.au.get(k).copied()
}

/// `fmQ`: kutip nilai CSV bila perlu
pub fn fm_q(v: &str) -> String {
    if v.contains([',', ';', '"', '\n', '\r']) {
        format!("\"{}\"", v.replace('"', "\"\""))
    } else {
        v.to_string()
    }
}

/// `String(v)` JavaScript untuk nilai sel JSON
pub fn js_str(v: &J) -> String {
    match v {
        J::Null => String::new(),
        J::String(s) => s.clone(),
        J::Bool(b) => b.to_string(),
        J::Number(n) => match n.as_i64() {
            Some(i) => i.to_string(),
            None => js_angka(n.as_f64().unwrap_or(f64::NAN)),
        },
        x => x.to_string(),
    }
}

/// `(+x.toFixed(n))` lalu `String()`
pub fn tetap(x: f64, n: usize) -> String {
    let s = format!("{:.*}", n, x);
    js_angka(s.parse::<f64>().unwrap_or(x))
}

pub struct HasilEkspor {
    /// (jenis: Collar / Survey / Assay / Geologi, isi CSV) — hanya tabel yang berisi baris
    pub berkas: Vec<(&'static str, String)>,
    pub n_lubang: usize,
    pub n_assay: usize,
    pub n_geo: usize,
}

/// Ekspor lubang yang lolos `lolos` dan interval yang lolos `iv_lolos(h, f, t)`.
pub fn ekspor_terfilter(
    p: &Project,
    ds_on: &dyn Fn(usize) -> bool,
    lolos: &dyn Fn(&Lubang) -> bool,
    iv_lolos: &dyn Fn(&Lubang, f64, f64) -> bool,
    kp_nama: &dyn Fn(&Lubang) -> String,
) -> HasilEkspor {
    let o = p.origin;
    let m = lubang_aktif(p, ds_on);
    let ga = interval_aktif(p, ds_on, |d| &d.geo);
    let aa = interval_aktif(p, ds_on, |d| &d.ael);
    // kolom: urutan kemunculan pertama kunci `q.v` (Set JavaScript)
    let kolom = |map: &[(&str, &Vec<Iv>)]| -> Vec<String> {
        let mut k: Vec<String> = Vec::new();
        for (_, iv) in map {
            for q in iv.iter() {
                for c in q.v.keys() {
                    if !k.contains(c) {
                        k.push(c.clone());
                    }
                }
            }
        }
        k
    };
    let ac = kolom(&aa);
    let gc = kolom(&ga);
    let aa: HashMap<&str, &Vec<Iv>> = aa.into_iter().collect();
    let ga: HashMap<&str, &Vec<Iv>> = ga.into_iter().collect();
    let mut col = vec![["Hole_ID", "Easting", "Northing", "RL", "Total_Depth", "Hole_Type", "Campaign"].map(String::from).to_vec()];
    let mut sv = vec![["Hole_ID", "Depth", "Dip", "Azimuth"].map(String::from).to_vec()];
    let mut asy = vec![["Hole_ID", "From", "To"].iter().map(|s| s.to_string()).chain(ac.iter().cloned()).collect::<Vec<_>>()];
    let mut geo = vec![["Hole_ID", "From", "To"].iter().map(|s| s.to_string()).chain(gc.iter().cloned()).collect::<Vec<_>>()];
    let kosong = Vec::new();
    let mut nh = 0;
    for (h, di) in m {
        if !lolos(h) || p.dataset[di].pemetaan {
            continue;
        }
        let id = h.id.as_str();
        let ia: Vec<&Iv> = aa.get(id).copied().unwrap_or(&kosong).iter().filter(|q| iv_lolos(h, q.f, q.t)).collect();
        let ig: Vec<&Iv> = ga.get(id).copied().unwrap_or(&kosong).iter().filter(|q| iv_lolos(h, q.f, q.t)).collect();
        if ia.is_empty() && ig.is_empty() {
            continue;
        }
        nh += 1;
        let q = &h.p;
        let cum = cum_p(q);
        let c0 = [q[0][0] + o[0], q[0][1] + o[1], q[0][2] + o[2]];
        let tipe = match h.src.as_str() {
            "GC" => "GC",
            "CH" => "Channel",
            _ => "Exploration",
        };
        col.push(vec![id.into(), format!("{:.3}", c0[0]), format!("{:.3}", c0[1]), format!("{:.3}", c0[2]), tetap(cum[cum.len() - 1], 2), tipe.into(), kp_nama(h)]);
        for i in 0..cum.len().saturating_sub(1) {
            let (dx, dy, dz) = (q[i + 1][0] - q[i][0], q[i + 1][1] - q[i][1], q[i + 1][2] - q[i][2]);
            let l3 = (dx * dx + dy * dy + dz * dz).sqrt();
            if l3 < 1e-6 {
                continue;
            }
            if i > 0 {
                let (pd, pn, pz) = (q[i][0] - q[i - 1][0], q[i][1] - q[i - 1][1], q[i][2] - q[i - 1][2]);
                let pl = (pd * pd + pn * pn + pz * pz).sqrt();
                if pl > 1e-6 && (dx / l3 - pd / pl).abs() + (dy / l3 - pn / pl).abs() + (dz / l3 - pz / pl).abs() < 1e-4 {
                    continue;
                }
            }
            let dip = (dz / l3).asin().to_degrees();
            let az = (dx.atan2(dy).to_degrees() + 360.0) % 360.0;
            sv.push(vec![id.into(), tetap(cum[i], 2), tetap(dip, 2), tetap(az, 2)]);
        }
        let baris = |q: &Iv, k: &[String]| -> Vec<String> { [id.to_string(), js_angka(q.f), js_angka(q.t)].into_iter().chain(k.iter().map(|c| q.v.get(c).map(js_str).unwrap_or_default())).collect() };
        asy.extend(ia.iter().map(|q| baris(q, &ac)));
        geo.extend(ig.iter().map(|q| baris(q, &gc)));
    }
    let csv = |r: &[Vec<String>]| r.iter().map(|x| x.iter().map(|v| fm_q(v)).collect::<Vec<_>>().join(",")).collect::<Vec<_>>().join("\r\n");
    let (n_asy, n_geo) = (asy.len() - 1, geo.len() - 1);
    let mut berkas = Vec::new();
    if nh > 0 {
        for (n, r) in [("Collar", &col), ("Survey", &sv), ("Assay", &asy), ("Geologi", &geo)] {
            if r.len() > 1 {
                berkas.push((n, csv(r)));
            }
        }
    }
    HasilEkspor { berkas, n_lubang: nh, n_assay: n_asy, n_geo }
}
