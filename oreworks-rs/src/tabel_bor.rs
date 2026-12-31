//! Editor tabel bor ("Validasi & edit tabel", `vgOpen` HTML): bagian tanpa UI — tabel mentah
//! dataset (`raw`), susunan baris tampil (cari / saring / urut), ekspor CSV & laporan masalah,
//! sisip / hapus baris, dan bangun ulang dataset dari tabel yang sudah diedit.

use crate::bor::{ds_build_opsi, Berkas, Csv, Lama, OpsiBor};
use crate::validasi::{vg_gcat, vg_mapped, vg_num, HasilCek, KS};
use serde_json::{json, Map, Value as J};
use std::cmp::Ordering;
use std::collections::HashMap;

/// Satu tabel mentah: nama berkas, isi (header asli + baris + pemisah) dan kategori kolom.
#[derive(Debug, Clone)]
pub struct Tabel {
    pub name: String,
    pub tb: Csv,
    pub map: Vec<String>,
}

/// Tabel mentah dataset (`d.raw`): `kind` (jenis lubang saat impor) + tabel per jenis (urutan `KS`).
#[derive(Debug, Clone, Default)]
pub struct Mentah {
    pub kind: String,
    /// pilihan impor: nilai di bawah batas deteksi dibaca ½ DL (`raw.dl == "half"`)
    pub dl_separuh: bool,
    /// pilihan impor: desurvey minimum curvature (`raw.ds == "mc"`); tanpa itu tangent (project lama)
    pub mc: bool,
    pub t: [Option<Tabel>; 4],
}

impl Mentah {
    /// Dari objek `raw` dataset HTML (`{kind, t:{collar:{name, tb:{hd0, rows, sep}, map}}}`).
    pub fn dari_json(r: &J) -> Option<Mentah> {
        let t = r.get("t")?.as_object()?;
        let s = |v: &J| -> String {
            match v {
                J::String(s) => s.clone(),
                J::Null => String::new(),
                J::Number(n) => crate::bor::js_angka(n.as_f64().unwrap_or(f64::NAN)),
                x => x.to_string(),
            }
        };
        let mut m = Mentah { kind: r.get("kind").and_then(J::as_str).unwrap_or("auto").to_string(), dl_separuh: r.get("dl").and_then(J::as_str) == Some("half"), mc: r.get("ds").and_then(J::as_str) == Some("mc"), t: Default::default() };
        for (i, k) in KS.iter().enumerate() {
            let Some(x) = t.get(*k) else { continue };
            let tb = x.get("tb")?;
            let hd0: Vec<String> = tb.get("hd0")?.as_array()?.iter().map(s).collect();
            let rows: Vec<Vec<String>> = tb.get("rows").and_then(J::as_array).map(|a| a.iter().map(|r| r.as_array().map(|c| c.iter().map(s).collect()).unwrap_or_default()).collect()).unwrap_or_default();
            let sep = tb.get("sep").and_then(J::as_str).and_then(|c| c.chars().next()).unwrap_or(',');
            let hd = hd0.iter().map(|h| h.trim().to_lowercase()).collect();
            let map = x.get("map").and_then(J::as_array).map(|a| a.iter().map(s).collect()).unwrap_or_default();
            m.t[i] = Some(Tabel { name: x.get("name").map(s).unwrap_or_default(), tb: Csv { sep, hd0, hd, rows }, map });
        }
        Some(m)
    }

    pub fn ke_json(&self) -> J {
        let mut t = Map::new();
        for (i, k) in KS.iter().enumerate() {
            if let Some(x) = &self.t[i] {
                t.insert((*k).into(), json!({"name": x.name, "tb": {"hd0": x.tb.hd0, "rows": x.tb.rows, "sep": x.tb.sep.to_string()}, "map": x.map}));
            }
        }
        let mut o = json!({"kind": self.kind, "t": t});
        if self.dl_separuh {
            o["dl"] = json!("half");
        }
        if self.mc {
            o["ds"] = json!("mc");
        }
        o
    }
}

/// `base`: nama berkas tanpa ekstensi
pub fn dasar(n: &str) -> String {
    let n = if n.is_empty() { "tabel" } else { n };
    match n.rfind('.') {
        Some(i) if !n[i + 1..].is_empty() => n[..i].to_string(),
        _ => n.to_string(),
    }
}

/// `toCsv`: header asli & pemisah asli, baris dipisah CRLF; nilai berisi pemisah / kutip / baris baru dikutip.
pub fn ke_csv(tb: &Csv) -> String {
    let sp = tb.sep;
    let q = |v: &String| -> String {
        if v.contains(sp) || v.contains(['"', '\n', '\r']) {
            format!("\"{}\"", v.replace('"', "\"\""))
        } else {
            v.clone()
        }
    };
    let mut out: Vec<String> = Vec::with_capacity(tb.rows.len() + 1);
    out.push(tb.hd0.iter().map(q).collect::<Vec<_>>().join(&sp.to_string()));
    for r in &tb.rows {
        out.push(r.iter().map(q).collect::<Vec<_>>().join(&sp.to_string()));
    }
    out.join("\r\n")
}

/// `fmQ`
fn fm_q(v: &str) -> String {
    if v.contains(['"', ',', ';', '\n', '\r']) {
        format!("\"{}\"", v.replace('"', "\"\""))
    } else {
        v.to_string()
    }
}

/// Nama tabel di UI (`KN`)
pub fn nama_tabel(k: &str) -> &'static str {
    match k {
        "collar" => "Collar",
        "survey" => "Survey",
        "assay" => "Assay",
        _ => "Geologi",
    }
}

/// Ekspor "Laporan masalah": satu baris per isu semua tabel.
pub fn laporan(t: &[Option<Tabel>; 4], r: &HashMap<&'static str, HasilCek>) -> String {
    let mut l: Vec<String> = vec!["Tabel,File,Baris,Hole_ID,Kolom,Nilai,Tingkat,Aturan,Pesan".into()];
    for (i, k) in KS.iter().enumerate() {
        let (Some(t), Some(h)) = (&t[i], r.get(k)) else { continue };
        let iid = t.map.iter().position(|m| m == "id");
        for q in &h.iss {
            let row = t.tb.rows.get(q.r);
            let sel = |c: Option<usize>| c.and_then(|c| row.and_then(|r| r.get(c))).map(String::as_str).unwrap_or("");
            let b = [
                nama_tabel(k).to_string(),
                t.name.clone(),
                (q.r + 2).to_string(),
                sel(iid).to_string(),
                t.tb.hd0.get(q.c).cloned().unwrap_or_default(),
                sel(Some(q.c)).to_string(),
                if q.lv == 'E' { "Galat" } else { "Peringatan" }.to_string(),
                q.rule.to_string(),
                q.msg.clone(),
            ];
            l.push(b.iter().map(|x| fm_q(x)).collect::<Vec<_>>().join(","));
        }
    }
    l.join("\r\n")
}

/// Nama berkas laporan: `Laporan_validasi_<dataset|impor>.csv`
pub fn nama_laporan(ds: Option<&str>) -> String {
    let b = match ds {
        Some(n) => {
            let re = regex::Regex::new(r"[^\w-]+").unwrap();
            re.replace_all(&dasar(n), "_").into_owned()
        }
        None => "impor".into(),
    };
    format!("Laporan_validasi_{b}.csv")
}

/// Pembanding teks mirip `localeCompare(…, 'id', {numeric:true})`: deret angka dibandingkan sebagai
/// bilangan, huruf tanpa membedakan besar-kecil.
pub fn banding_alami(a: &str, b: &str) -> Ordering {
    fn potong(s: &str) -> Vec<(bool, String)> {
        let mut v: Vec<(bool, String)> = Vec::new();
        for ch in s.chars() {
            let d = ch.is_ascii_digit();
            match v.last_mut() {
                Some((dd, t)) if *dd == d => t.push(ch),
                _ => v.push((d, ch.to_string())),
            }
        }
        v
    }
    let (pa, pb) = (potong(a), potong(b));
    for (x, y) in pa.iter().zip(pb.iter()) {
        let o = match (x.0, y.0) {
            (true, true) => {
                let (u, w) = (x.1.trim_start_matches('0'), y.1.trim_start_matches('0'));
                u.len().cmp(&w.len()).then_with(|| u.cmp(w))
            }
            _ => x.1.to_lowercase().cmp(&y.1.to_lowercase()),
        };
        if o != Ordering::Equal {
            return o;
        }
    }
    pa.len().cmp(&pb.len()).then_with(|| a.cmp(b))
}

/// `buildView`: indeks baris yang tampil (cari, hanya baris bermasalah, saringan aturan, urutan kolom).
pub fn susun_tampil(tb: &Csv, r: Option<&HasilCek>, cari: &str, hanya: bool, rule: Option<&str>, urut: Option<(usize, bool)>) -> Vec<usize> {
    let q = cari.trim().to_lowercase();
    let rule_rows: Option<std::collections::HashSet<usize>> = rule.and_then(|ru| r.map(|r| r.iss.iter().filter(|x| x.rule == ru).map(|x| x.r).collect()));
    let mut v: Vec<usize> = (0..tb.rows.len())
        .filter(|&i| !hanya || r.is_some_and(|r| r.rows.contains_key(&i)))
        .filter(|i| rule_rows.as_ref().is_none_or(|s| s.contains(i)))
        .filter(|&i| q.is_empty() || tb.rows[i].iter().any(|x| x.to_lowercase().contains(&q)))
        .collect();
    if let Some((c, dn)) = urut {
        let sp = tb.sep;
        let sel = |i: usize| tb.rows[i].get(c).map(String::as_str);
        let num = v.iter().all(|&i| sel(i).is_none_or(|x| x.trim().is_empty() || vg_num(Some(x), sp).is_finite()));
        v.sort_by(|&a, &b| {
            let r = if num {
                let f = |i| {
                    let p = vg_num(sel(i), sp);
                    if p.is_finite() { p } else { f64::NEG_INFINITY }
                };
                let (p, q) = (f(a), f(b));
                if p == q { Ordering::Equal } else { p.partial_cmp(&q).unwrap_or(Ordering::Equal) }
            } else {
                banding_alami(sel(a).unwrap_or(""), sel(b).unwrap_or(""))
            };
            (if dn { r.reverse() } else { r }).then(a.cmp(&b))
        });
    }
    v
}

/// `vgadd`: baris baru di bawah `cur` — Hole_ID disalin, From = To baris sumber.
/// Mengembalikan (indeks baris baru, kolom yang dipilih sesudahnya).
pub fn sisip_baris(t: &mut Tabel, cur: Option<usize>) -> (usize, usize) {
    let cur = cur.unwrap_or(t.tb.rows.len().saturating_sub(1));
    let mut row = vec![String::new(); t.tb.hd0.len()];
    let pos = |r: &str| t.map.iter().position(|m| m == r);
    let (iid, ifr, ito) = (pos("id"), pos("fr"), pos("to"));
    let src = t.tb.rows.get(cur);
    if let (Some(i), Some(s)) = (iid, src) {
        row[i] = s.get(i).cloned().unwrap_or_default();
    }
    if let (Some(f), Some(o), Some(s)) = (ifr, ito, src) {
        if let Some(v) = s.get(o) {
            row[f] = v.clone();
        }
    }
    let at = (cur + 1).min(t.tb.rows.len());
    t.tb.rows.insert(at, row);
    (at, if ifr.is_some() { ito.unwrap_or(0) } else { 0 })
}

/// Tombol "Bangun ulang dataset": dataset dibangun dari tabel mentah yang sudah diedit, dengan
/// nama / mode / `fm` / `on` dataset lama. `prev` = lubang dataset lain yang tampil (dataset ini
/// dianggap mati, seperti `d.on=false` di HTML). Hasil = objek dataset seperti yang disimpan HTML.
pub fn bangun_ulang(lama: &J, raw: &Mentah, origin: [f64; 3], prev: &HashMap<String, Lama>) -> Result<J, String> {
    let bad: Vec<&str> = KS.iter().enumerate().filter(|(i, k)| raw.t[*i].as_ref().is_some_and(|t| !crate::validasi::vg_err(k, &t.map).is_empty())).map(|(_, k)| nama_tabel(k)).collect();
    if !bad.is_empty() {
        return Err(format!("Perbaiki pemetaan kolom dulu: {}", bad.join(", ")));
    }
    let files: Vec<Berkas> = KS
        .iter()
        .enumerate()
        .filter_map(|(i, k)| {
            let t = raw.t[i].as_ref()?;
            Some(Berkas { name: t.name.clone(), txt: String::new(), kind: (*k).into(), au: t.map.iter().position(|m| m == "au"), tb: Some(vg_mapped(k, &t.tb, &t.map)) })
        })
        .collect();
    let g = |k: &str| lama.get(k).cloned().unwrap_or(J::Null);
    let nm = lama.get("nm").and_then(J::as_str).unwrap_or("dataset");
    let mode = lama.get("mode").and_then(J::as_str).unwrap_or("upsert");
    let kind = if raw.kind.is_empty() { "auto" } else { raw.kind.as_str() };
    let (mut d, _) = ds_build_opsi(&files, nm, mode, kind, Some(origin), prev, OpsiBor { separuh: raw.dl_separuh, mc: raw.mc });
    let kosong_holes = d.get("holes").and_then(J::as_array).is_none_or(|a| a.is_empty());
    let kosong_geo = d.get("geo").and_then(J::as_object).is_none_or(|o| o.is_empty());
    if kosong_holes && kosong_geo {
        return Err("Tidak ada lubang atau geologi yang bisa dibangun dari tabel ini.".into());
    }
    let mut ambil = |k: &str| d.as_object_mut().and_then(|o| o.remove(k)).unwrap_or(J::Null);
    let mut o = Map::new();
    o.insert("nm".into(), ambil("nm"));
    o.insert("mode".into(), ambil("mode"));
    o.insert("on".into(), g("on"));
    let fm = g("fm");
    if !fm.is_null() && fm.as_bool() != Some(false) {
        o.insert("fm".into(), fm);
    }
    for k in ["dlx", "holes", "hi", "info", "geo", "gcols", "ael", "acols"] {
        let v = ambil(k);
        if !v.is_null() {
            o.insert(k.into(), v);
        }
    }
    let gcat = raw.t[3].as_ref().map(|t| vg_gcat(&t.tb, &t.map)).unwrap_or_default();
    o.insert("gcat".into(), J::Object(gcat.into_iter().map(|(a, b)| (a, J::String(b))).collect()));
    o.insert("raw".into(), raw.ke_json());
    Ok(J::Object(o))
}
