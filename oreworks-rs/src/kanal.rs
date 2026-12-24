//! Channel / trench hasil impor data bor → fitur **Channel sampling** di Pemetaan, dan dataset
//! turunan "Channel sampling (pemetaan)": port `fmElKey`, `fmElUse`, `dsChToFm`, `fmChDs` HTML.
//!
//! Alurnya mengikuti HTML: fitur channel dihitung saat impor (`ch_ke_fm`), lalu saat menyimpan
//! digabung ke bagian `pemetaan` berkas (`gabung_kanal`: perbarui channel bernama sama atau tambah
//! dengan id berikutnya) dan dataset turunan dibangun ulang dari semua channel (`fm_ch_ds`).

use crate::bor::{js_trim, JsObj, Titik};
use crate::simpan::tetap3;
use regex::Regex;
use serde_json::{json, Map, Value as J};
use std::collections::HashSet;
use std::sync::LazyLock;

static R_SXS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^s(x|c)s|^scis").unwrap());
static R_PCT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"pct|%").unwrap());
static R_EL: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(au|ag|cu|pb|zn|as|sb|mo|hg|fe|mn)(?:_?(ppm|ppb|gpt|g_t|pct|%))?$").unwrap());
static R_SPASI: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[\s.]+").unwrap());
static R_LITH: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^(lith|litho|litologi|rock)").unwrap());
static R_ALT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^(alt|alter)").unwrap());
static R_DESC: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^(desc|desk|ket|remark|catatan)").unwrap());
static R_AU: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^au([_\s(]|$)").unwrap());

/// `fmAuKey`
pub fn au_key(els: &[String]) -> Option<String> {
    els.iter().find(|e| R_AU.is_match(e)).cloned()
}

/// `fmElKey`: nama kolom unsur → kunci baku (mis. "AU_PPM" → "Au_ppm", "Cu %" → "Cu_pct").
pub fn fm_el_key(e: &str) -> String {
    let s = js_trim(e).to_string();
    let l = R_SPASI.replace_all(&s.to_lowercase(), "_").into_owned();
    if R_SXS.is_match(&l) {
        return if R_PCT.is_match(&l) { s } else { "SxS_pct".into() };
    }
    let Some(m) = R_EL.captures(&l) else { return s };
    let u = &m[1];
    let sat = match m.get(2).map(|x| x.as_str()) {
        Some("ppb") => "ppb",
        Some("pct") | Some("%") => "pct",
        _ => "ppm",
    };
    format!("{}{}_{sat}", u[..1].to_uppercase(), &u[1..])
}

/// `fmElUse`: kunci yang sudah ada (tanpa beda huruf besar/kecil) atau tambahkan.
pub fn fm_el_use(els: &mut Vec<String>, k: &str) -> String {
    if let Some(x) = els.iter().find(|e| e.to_lowercase() == k.to_lowercase()) {
        return x.clone();
    }
    els.push(k.to_string());
    k.to_string()
}

fn hypot3(a: f64, b: f64, c: f64) -> f64 {
    crate::bor::hypot3(a, b, c)
}

fn fm_cum(pts: &[Titik]) -> Vec<f64> {
    let mut c = vec![0.0];
    for k in 1..pts.len() {
        c.push(c[k - 1] + hypot3(pts[k][0] - pts[k - 1][0], pts[k][1] - pts[k - 1][1], pts[k][2] - pts[k - 1][2]));
    }
    c
}

/// Hasil `ch_ke_fm`.
pub struct ChFm {
    /// fitur channel (tanpa `id`; id diberikan saat digabung ke berkas)
    pub fitur: Vec<J>,
    /// `FM.els` sesudah unsur kolom assay ditambahkan
    pub els: Vec<String>,
    pub n_baru: usize,
    pub n_ubah: usize,
    pub n_iv: usize,
}

fn teks_v(g: &J, k: Option<&str>) -> String {
    match k.and_then(|k| g.get(k)) {
        Some(J::String(s)) => js_trim(s).to_string(),
        Some(J::Null) | None => String::new(),
        Some(x) => x.to_string(),
    }
}

/// `dsChToFm` bagian fitur: lubang `ch` (src CH, `p` desimeter relatif `o`) → fitur Channel sampling.
/// `d` = dataset hasil `dsBuild` (dibaca `ael`, `geo`, `acols`, `gcols`, `nm`); `sid` = `_sid`;
/// `ada` = nama channel yang sudah ada di Pemetaan (dihitung "diperbarui").
pub fn ch_ke_fm(d: &J, ch: &[J], sid: &J, els0: &[String], ada: &HashSet<String>, o: Titik) -> ChFm {
    let mut els = els0.to_vec();
    let mut em: std::collections::HashMap<String, String> = std::collections::HashMap::new();
    for e in d["acols"].as_array().into_iter().flatten().filter_map(|x| x.as_str()) {
        let k = fm_el_use(&mut els, &fm_el_key(e));
        em.insert(e.to_string(), k);
    }
    let gc: Vec<&str> = d["gcols"].as_array().into_iter().flatten().filter_map(|x| x.as_str()).collect();
    let (kl, ka, kd) = (gc.iter().copied().find(|c| R_LITH.is_match(c)), gc.iter().copied().find(|c| R_ALT.is_match(c)), gc.iter().copied().find(|c| R_DESC.is_match(c)));
    let nm_ds = d["nm"].as_str().unwrap_or("").to_string();
    let (mut fitur, mut n_baru, mut n_ubah, mut n_iv) = (Vec::new(), 0, 0, 0);
    let mut sudah: HashSet<String> = HashSet::new();
    for h in ch {
        let id = h["id"].as_str().unwrap_or("").to_string();
        let p: Vec<f64> = h["p"].as_array().into_iter().flatten().map(|x| x.as_f64().unwrap_or(f64::NAN)).collect();
        let pp: Vec<Titik> = p.chunks_exact(3).map(|c| [c[0] / 10.0 + o[0], c[1] / 10.0 + o[1], c[2] / 10.0 + o[2]]).collect();
        if pp.len() < 2 {
            continue;
        }
        // buang titik tengah yang segaris (sinus sudut ≤ 0,0035)
        let mut pts = vec![pp[0]];
        for i in 1..pp.len() - 1 {
            let (a, b, c) = (pts[pts.len() - 1], pp[i], pp[i + 1]);
            let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
            let v = [c[0] - b[0], c[1] - b[1], c[2] - b[2]];
            let (lu, lv) = (hypot3(u[0], u[1], u[2]), hypot3(v[0], v[1], v[2]));
            if lu < 1e-6 || lv < 1e-6 {
                continue;
            }
            if hypot3(u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]) / (lu * lv) > 0.0035 {
                pts.push(b);
            }
        }
        pts.push(pp[pp.len() - 1]);
        for q in pts.iter_mut() {
            *q = [tetap3(q[0]), tetap3(q[1]), tetap3(q[2])];
        }
        let tot = *fm_cum(&pts).last().unwrap();
        let a_ = d["ael"].get(&id).and_then(|v| v.as_array()).cloned().unwrap_or_default();
        let g_ = d["geo"].get(&id).and_then(|v| v.as_array()).cloned().unwrap_or_default();
        let s_ = sid.get(&id).and_then(|v| v.as_array()).cloned().unwrap_or_default();
        let num = |x: &J, k: &str| x[k].as_f64().unwrap_or(f64::NAN);
        let g_at = |f: f64, t: f64| -> J {
            let (mut b, mut bo): (Option<&J>, f64) = (None, 0.0);
            for g in &g_ {
                let ov = t.min(num(g, "t")) - f.max(num(g, "f"));
                if ov > bo {
                    bo = ov;
                    b = Some(g);
                }
            }
            b.map(|g| g.get("v").cloned().unwrap_or(json!({}))).unwrap_or(json!({}))
        };
        let ivo = |f: f64, t: f64, sid: &str, v: J, g: &J| json!({"f": tetap3(f), "t": tetap3(t), "sid": sid, "v": v, "lith": teks_v(g, kl), "alt": teks_v(g, ka), "desc": teks_v(g, kd)});
        let mut iv: Vec<J> = a_
            .iter()
            .map(|q| {
                let (f, t) = (num(q, "f"), num(q, "t"));
                let s = s_.iter().find(|x| (x[0].as_f64().unwrap_or(f64::NAN) - f).abs() < 1e-6 && (x[1].as_f64().unwrap_or(f64::NAN) - t).abs() < 1e-6);
                let g = g_at(f, t);
                let mut v = JsObj::new();
                if let Some(o) = q["v"].as_object() {
                    for (e, x) in o {
                        if let Some(x) = x.as_f64().filter(|x| x.is_finite()) {
                            v.set(em.get(e).map(|s| s.as_str()).unwrap_or(e), x);
                        }
                    }
                }
                ivo(f, t, s.and_then(|s| s[2].as_str()).unwrap_or(""), v.ke_json(|x| json!(x)), &g)
            })
            .collect();
        if iv.is_empty() {
            iv = if !g_.is_empty() {
                g_.iter().map(|g| ivo(num(g, "f"), num(g, "t"), "", json!({}), &g.get("v").cloned().unwrap_or(json!({})))).collect()
            } else {
                vec![json!({"f": 0, "t": tetap3(tot), "sid": "", "v": {}, "lith": "", "alt": "", "desc": ""})]
            };
        }
        let geo: Vec<J> = g_
            .iter()
            .map(|g| {
                let v = g.get("v").cloned().unwrap_or(json!({}));
                json!({"f": g["f"], "t": g["t"], "v": {"Lith": teks_v(&v, kl), "Alt": teks_v(&v, ka), "Deskripsi": teks_v(&v, kd)}})
            })
            .filter(|g| ["Lith", "Alt", "Deskripsi"].iter().any(|k| g["v"][k].as_str().is_some_and(|s| !s.is_empty())))
            .collect();
        let ivm = iv.first().map_or(0.0, |v| tetap3(v["t"].as_f64().unwrap_or(0.0) - v["f"].as_f64().unwrap_or(0.0)));
        n_iv += iv.len();
        if ada.contains(&id) || !sudah.insert(id.clone()) {
            n_ubah += 1;
        } else {
            n_baru += 1;
        }
        let mut f = Map::new();
        f.insert("k".into(), json!("ch"));
        f.insert("nm".into(), json!(id));
        f.insert("pts".into(), json!(pts));
        f.insert("on".into(), json!(true));
        f.insert("a".into(), json!({"grup": nm_ds, "ket": "impor CSV Data bor"}));
        f.insert("iv".into(), J::Array(iv));
        f.insert("ivm".into(), json!(ivm));
        f.insert("geo".into(), J::Array(geo));
        fitur.push(J::Object(f));
    }
    ChFm { fitur, els, n_baru, n_ubah, n_iv }
}

/// Gabungkan fitur channel ke bagian `pemetaan` (urutan kunci seperti `fmSave`): channel bernama
/// sama diperbarui (`pts`, `iv`, `geo`, `ivm`), selain itu ditambah dengan `id = FM.id++`.
pub fn gabung_kanal(pm: &mut J, fitur: &[J], els: &[String]) {
    if !pm.is_object() {
        *pm = json!({"pf": [], "F": [], "els": ["Au_ppm", "Ag_ppm", "Cu_ppm", "Pb_ppm", "Zn_ppm"], "pc": {}, "id": 1, "pid": 1});
    }
    let o = pm.as_object_mut().unwrap();
    if !o.get("F").is_some_and(|f| f.is_array()) {
        o.insert("F".into(), json!([]));
    }
    let mut id = o.get("id").and_then(|v| v.as_f64()).filter(|x| *x != 0.0).map(|x| x as i64);
    let n_f = o["F"].as_array().unwrap().len() as i64;
    let mut id_berikut = id.take().unwrap_or(n_f + 1);
    {
        let ff = o.get_mut("F").unwrap().as_array_mut().unwrap();
        for f in fitur {
            let nm = f["nm"].as_str().unwrap_or("");
            if let Some(x) = ff.iter_mut().find(|x| x["k"] == "ch" && x["nm"] == nm).and_then(|x| x.as_object_mut()) {
                for k in ["pts", "iv", "geo", "ivm"] {
                    x.insert(k.into(), f[k].clone());
                }
            } else {
                let mut b = Map::new();
                b.insert("id".into(), json!(id_berikut));
                id_berikut += 1;
                for k in ["k", "nm", "pts", "on", "a", "iv", "ivm", "geo"] {
                    b.insert(k.into(), f[k].clone());
                }
                ff.push(J::Object(b));
            }
        }
    }
    o.insert("els".into(), json!(els));
    o.insert("id".into(), json!(id_berikut));
}

/// `fmChDs`: dataset "Channel sampling (pemetaan)" dari semua channel ber-interval di `pemetaan`
/// (kunci seperti `prjState`). `None` bila tidak ada channel ber-interval.
pub fn fm_ch_ds(pm: &J, o: Titik) -> Option<J> {
    let els: Vec<String> = pm["els"].as_array().into_iter().flatten().filter_map(|x| x.as_str().map(str::to_string)).collect();
    let auk = els.iter().find(|e| R_AU.is_match(e)).cloned();
    let ch: Vec<&J> = pm["F"].as_array().into_iter().flatten().filter(|f| f["k"] == "ch" && f["iv"].as_array().is_some_and(|a| !a.is_empty())).collect();
    if ch.is_empty() {
        return None;
    }
    let rel = |q: Titik| json!([(q[0] - o[0]) * 10.0, (q[1] - o[1]) * 10.0, (q[2] - o[2]) * 10.0]);
    let (mut holes, mut hi, mut geo, mut ael) = (Vec::new(), JsObj::<J>::new(), JsObj::<J>::new(), JsObj::<J>::new());
    for f in ch {
        let nm = f["nm"].as_str().unwrap_or("").to_string();
        let pts: Vec<Titik> = f["pts"].as_array().into_iter().flatten().map(|q| [0, 1, 2].map(|i| q[i].as_f64().unwrap_or(f64::NAN))).collect();
        if pts.is_empty() {
            continue;
        }
        let iv = f["iv"].as_array().unwrap();
        let c = fm_cum(&pts);
        let mut nd: Vec<f64> = vec![0.0];
        let tambah = |x: f64, nd: &mut Vec<f64>| {
            if !nd.contains(&x) {
                nd.push(x);
            }
        };
        tambah(c[c.len() - 1], &mut nd);
        for v in iv {
            tambah(v["f"].as_f64().unwrap_or(f64::NAN), &mut nd);
            tambah(v["t"].as_f64().unwrap_or(f64::NAN), &mut nd);
        }
        nd.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let (mut p, mut au, mut hs) = (Vec::new(), Vec::new(), Vec::new());
        for i in 0..nd.len() {
            p.extend(rel(crate::bor::path_at(&pts, &c, nd[i])).as_array().unwrap().iter().cloned());
            if i == nd.len() - 1 {
                break;
            }
            let mid = (nd[i] + nd[i + 1]) / 2.0;
            let v = iv.iter().find(|q| q["f"].as_f64().is_some_and(|f| f <= mid) && q["t"].as_f64().is_some_and(|t| mid < t));
            let a = match (v, &auk) {
                (Some(v), Some(k)) => v["v"][k].as_f64().filter(|x| x.is_finite()).unwrap_or(0.0),
                _ => 0.0,
            };
            au.push(json!(a));
            if a >= 0.5 {
                hs.push(json!({"p": rel(crate::bor::path_at(&pts, &c, mid)), "au": a}));
            }
        }
        holes.push(json!({"id": nm, "src": "CH", "p": p, "au": au}));
        if !hs.is_empty() {
            hi.set(&nm, J::Array(hs));
        }
        let g: Vec<J> = match f["geo"].as_array().filter(|g| !g.is_empty()) {
            Some(g) => g.clone(),
            None => iv
                .iter()
                .filter(|v| ["lith", "alt", "desc"].iter().any(|k| v[k].as_str().is_some_and(|s| !s.is_empty())))
                .map(|v| json!({"f": v["f"], "t": v["t"], "v": {"Lith": v["lith"], "Alt": v["alt"], "Deskripsi": v["desc"]}}))
                .collect(),
        };
        if !g.is_empty() {
            geo.set(&nm, J::Array(g));
        }
        ael.set(
            &nm,
            J::Array(
                iv.iter()
                    .map(|v| {
                        let mut o = Map::new();
                        for e in &els {
                            if let Some(x) = v["v"].get(e).and_then(|x| x.as_f64()).filter(|x| x.is_finite()) {
                                o.insert(e.clone(), json!(x));
                            }
                        }
                        json!({"f": v["f"], "t": v["t"], "v": o})
                    })
                    .collect(),
            ),
        );
    }
    let n = holes.len();
    Some(json!({
        "nm": "Channel sampling (pemetaan)", "mode": "upsert", "on": true, "fm": true, "holes": holes,
        "hi": hi.ke_json(|v| v.clone()), "info": format!("{n} channel dari pemetaan lapangan"),
        "geo": geo.ke_json(|v| v.clone()), "gcols": ["Lith", "Alt", "Deskripsi"], "ael": ael.ke_json(|v| v.clone()), "acols": els,
    }))
}

#[cfg(test)]
mod uji {
    use super::*;

    #[test]
    fn kunci_unsur_seperti_html() {
        for (a, b) in [("Au_ppm", "Au_ppm"), ("AU", "Au_ppm"), ("Cu %", "Cu_pct"), ("ag ppb", "Ag_ppb"), ("Au (g/t)", "Au (g/t)"), ("SxS", "SxS_pct"), ("sxs_pct", "sxs_pct"), ("Fe_gpt", "Fe_ppm")] {
            assert_eq!(fm_el_key(a), b, "{a}");
        }
        let mut els = vec!["Au_ppm".to_string()];
        assert_eq!(fm_el_use(&mut els, "AU_PPM"), "Au_ppm");
        assert_eq!(fm_el_use(&mut els, "Cu_pct"), "Cu_pct");
        assert_eq!(els, ["Au_ppm", "Cu_pct"]);
    }
}
