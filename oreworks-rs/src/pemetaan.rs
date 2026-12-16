//! Pemetaan lapangan (versi HTML: `FM`, panel `<h2>Pemetaan lapangan</h2>`): titik pick-up (`fmParse`, `fmpCek`),
//! fitur pemetaan, impor DXF, ekspor. Data disimpan apa adanya sebagai JSON bagian `pemetaan` (`fmSave`).

use crate::struktur::csv_rows;
use serde_json::{json, Map, Value as J};

/// `parseFloat` JS: awalan angka terpanjang
pub fn parse_float(s: &str) -> f64 {
    let t = s.trim_start();
    let b = t.as_bytes();
    let mut i = 0;
    if i < b.len() && (b[i] == b'+' || b[i] == b'-') {
        i += 1;
    }
    if t[i..].starts_with("Infinity") {
        return if b.first() == Some(&b'-') { f64::NEG_INFINITY } else { f64::INFINITY };
    }
    let (mut dig, mut titik) = (false, false);
    while i < b.len() {
        match b[i] {
            b'0'..=b'9' => dig = true,
            b'.' if !titik => titik = true,
            _ => break,
        }
        i += 1;
    }
    if !dig {
        return f64::NAN;
    }
    let mut j = i;
    if j < b.len() && (b[j] == b'e' || b[j] == b'E') {
        let mut k = j + 1;
        if k < b.len() && (b[k] == b'+' || b[k] == b'-') {
            k += 1;
        }
        let s0 = k;
        while k < b.len() && b[k].is_ascii_digit() {
            k += 1;
        }
        if k > s0 {
            j = k;
        }
    }
    t[..j].parse().unwrap_or(f64::NAN)
}

/// `fmNum`: koma desimal tunggal diterima
pub fn fm_num(v: &str) -> f64 {
    let v = v.trim();
    let b = v.strip_prefix('-').unwrap_or(v);
    let koma = b.split_once(',').is_some_and(|(a, c)| !a.is_empty() && !c.is_empty() && a.bytes().all(|x| x.is_ascii_digit()) && c.bytes().all(|x| x.is_ascii_digit()));
    if koma {
        parse_float(&v.replacen(',', ".", 1))
    } else {
        parse_float(v)
    }
}

/// angka JSON (bulat tanpa ".0")
pub fn jn(x: f64) -> J {
    crate::plan::jn(x)
}

fn cari(h: &[String], pola: &str) -> i64 {
    let re = regex::Regex::new(pola).unwrap();
    h.iter().position(|x| re.is_match(x)).map(|i| i as i64).unwrap_or(-1)
}

/// `fmParse`: CSV pick-up → baris [ID, E, N, RL, Code]; RL kosong dari `topo` (bila NaN: `z0`).
pub fn fm_parse(t: &str, topo: &dyn Fn(f64, f64) -> f64, z0: f64) -> Result<(Vec<J>, usize), String> {
    let (rows, _) = csv_rows(t);
    if rows.is_empty() {
        return Err("file kosong".into());
    }
    let h: Vec<String> = rows[0].iter().map(|v| v.trim().to_lowercase()).collect();
    let has_h = h.iter().any(|v| !v.is_empty() && !fm_num(v).is_finite());
    let (id, e, n, z, c);
    if has_h {
        id = cari(&h, r"^(id|no|pt|point|nama|name|titik|stn|station|pid)");
        e = cari(&h, r"^(x|e|east|easting|timur)$");
        n = cari(&h, r"^(y|n|north|northing|utara)$");
        z = cari(&h, r"^(z|rl|elev|elevasi|elevation|h|height)$");
        c = cari(&h, r"^(code|kode|desc|d1|ket|keterangan|string|str|remarks?)");
        if e < 0 || n < 0 {
            return Err(format!("kolom X/East dan Y/North tidak dikenali (header: {})", rows[0].join(", ")));
        }
    } else {
        let r0 = rows.iter().find(|r| r.len() >= 3).unwrap_or(&rows[0]);
        let big: Vec<usize> = r0.iter().enumerate().filter(|(_, v)| fm_num(v).abs() >= 1e4).map(|(i, _)| i).collect();
        if big.len() < 2 {
            return Err("kolom koordinat (East, North) tidak ditemukan".into());
        }
        let (ee, nn) = (big[0], big[1]);
        id = if ee > 0 { 0 } else { -1 };
        e = ee as i64;
        n = nn as i64;
        z = if nn + 1 < r0.len() { nn as i64 + 1 } else { -1 };
        c = if nn + 2 < r0.len() { nn as i64 + 2 } else { -1 };
    }
    let sel = |r: &Vec<String>, i: i64| -> Option<String> { if i >= 0 { r.get(i as usize).cloned() } else { None } };
    let mut p = Vec::new();
    let mut ntopo = 0;
    for (k, r) in rows.iter().skip(if has_h { 1 } else { 0 }).enumerate() {
        let ee = fm_num(&sel(r, e).unwrap_or_default());
        let nn = fm_num(&sel(r, n).unwrap_or_default());
        if !ee.is_finite() || !nn.is_finite() {
            continue;
        }
        // r[ix.z] undefined → fmNum('') = NaN
        let mut zz = if z >= 0 { fm_num(&sel(r, z).unwrap_or_default()) } else { f64::NAN };
        if !zz.is_finite() {
            zz = topo(ee, nn);
            ntopo += 1;
        }
        let idv = sel(r, id).map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).unwrap_or_else(|| (k + 1).to_string());
        // r[ix.c]==null → ''; String(undefined) tidak terjadi karena ==null
        let cv = if c >= 0 { sel(r, c).map(|s| s.trim().to_string()).unwrap_or_default() } else { String::new() };
        p.push(json!([idv, jn(ee), jn(nn), jn(if zz.is_finite() { zz } else { z0 }), cv]));
    }
    if p.is_empty() {
        return Err("tidak ada baris berkoordinat".into());
    }
    Ok((p, ntopo))
}

/// pick-up dari string Surpac .str: satu titik per verteks, kode `S<n>`
pub fn pf_dari_str(ls: &[Vec<[f64; 3]>]) -> Vec<J> {
    let mut p = Vec::new();
    let mut k = 0;
    for (li, l) in ls.iter().enumerate() {
        for q in l {
            k += 1;
            p.push(json!([k.to_string(), jn(q[0]), jn(q[1]), jn(q[2]), format!("S{}", li + 1)]));
        }
    }
    p
}

/// satu baris pick-up: (id, E, N, RL, kode)
pub fn baris(r: &J) -> (String, f64, f64, f64, String) {
    let a = r.as_array().map(|a| a.as_slice()).unwrap_or(&[]);
    let t = |i: usize| a.get(i).map(crate::plan::teks).unwrap_or_default();
    let f = |i: usize| a.get(i).map(|v| crate::plan::angka(Some(v))).unwrap_or(f64::NAN);
    (t(0), f(1), f(2), f(3), t(4))
}

/// catatan pemeriksaan (`fmpCek`): t = rl / nt / jp / bk / id / ix / kd / no; lv 0 info, 1 peringatan, 2 galat
#[derive(Clone, Debug, PartialEq)]
pub struct Cek {
    pub t: &'static str,
    pub lv: u8,
    pub s: String,
    pub i: Option<usize>,
    pub dz: f64,
}

fn js_fixed(x: f64, n: usize) -> String {
    crate::komposit::to_fixed_s(x, n)
}

fn sg(v: f64) -> String {
    format!("{}{}", if v > 0.0 { "+" } else { "" }, js_fixed(v, 1))
}

fn median(a: &[f64]) -> f64 {
    let mut t = a.to_vec();
    t.sort_by(|x, y| x.partial_cmp(y).unwrap_or(std::cmp::Ordering::Equal));
    if t.is_empty() { f64::NAN } else { t[t.len() >> 1] }
}

/// `fmpCek`: pemeriksaan otomatis file pick-up `f` (indeks `fi` di `pf`); `topo` = None bila tidak ada topografi
pub fn fmp_cek(pf: &[J], fi: usize, topo: Option<&dyn Fn(f64, f64) -> f64>) -> Vec<Cek> {
    let f = &pf[fi];
    let p: Vec<(String, f64, f64, f64, String)> = f.get("P").and_then(|v| v.as_array()).map(|a| a.iter().map(baris).collect()).unwrap_or_default();
    let mut w = Vec::new();
    if p.is_empty() {
        return w;
    }
    let cek = |t: &'static str, lv: u8, s: String| Cek { t, lv, s, i: None, dz: f64::NAN };
    let mut d = Vec::new();
    let mut luar = 0;
    if let Some(tz) = topo {
        for q in &p {
            let t = tz(q.1, q.2);
            if t.is_finite() {
                d.push(q.3 - t);
            } else {
                luar += 1;
            }
        }
    }
    if d.len() >= 3 {
        let m = median(&d);
        let sp = median(&d.iter().map(|x| (x - m).abs()).collect::<Vec<_>>());
        if m.abs() >= 5.0 && sp <= 1f64.max(m.abs() * 0.1) {
            w.push(Cek { dz: m, ..cek("rl", 2, format!("RL {} m dari topografi, hampir sama di {} titik. Kemungkinan tinggi antena / RL base salah di-setting: cek ke surveyor.", sg(m), d.len())) });
        } else if m > 2.0 {
            w.push(Cek { dz: m, ..cek("rl", 2, format!("RL rata-rata {} m di atas topografi (penggalian hanya menurunkan permukaan).", sg(m))) });
        }
    }
    if topo.is_some() && luar > 0 {
        w.push(cek("nt", 0, format!("{luar} dari {} titik di luar cakupan topografi: RL-nya tidak bisa dicek.", p.len())));
    }
    // kelompok per kode, urut kemunculan pertama (urutan kunci objek JS: kunci bilangan bulat dulu, menaik)
    let mut kode: Vec<String> = Vec::new();
    for q in &p {
        if !kode.contains(&q.4) {
            kode.push(q.4.clone());
        }
    }
    let is_idx = |s: &str| s == "0" || (!s.is_empty() && !s.starts_with('0') && s.len() <= 10 && s.bytes().all(|c| c.is_ascii_digit()) && s.parse::<u64>().is_ok_and(|n| n < 4294967295));
    let mut urut: Vec<&String> = kode.iter().filter(|s| is_idx(s)).collect();
    urut.sort_by_key(|s| s.parse::<u64>().unwrap_or(0));
    urut.extend(kode.iter().filter(|s| !is_idx(s)));
    for cd in urut {
        let ii: Vec<usize> = (0..p.len()).filter(|&i| &p[i].4 == cd).collect();
        if ii.len() < 3 {
            continue;
        }
        let st: Vec<f64> = (1..ii.len()).map(|k| (p[ii[k]].1 - p[ii[k - 1]].1).hypot(p[ii[k]].2 - p[ii[k - 1]].2)).collect();
        let m = 0.1f64.max(median(&st));
        for (k, dd) in st.iter().enumerate() {
            if *dd > 5f64.max(8.0 * m) {
                w.push(Cek { i: Some(ii[k + 1]), ..cek("jp", 2, format!("Lompatan {} m antara titik {} → {} (jarak biasa {} m): kemungkinan dua segmen.", js_fixed(*dd, 1), p[ii[k]].0, p[ii[k + 1]].0, js_fixed(m, 1))) });
            }
        }
        for k in 1..ii.len() - 1 {
            let (a, b, c) = (&p[ii[k - 1]], &p[ii[k]], &p[ii[k + 1]]);
            let (ux, uy, vx, vy) = (b.1 - a.1, b.2 - a.2, c.1 - b.1, c.2 - b.2);
            let (la, lb) = (ux.hypot(uy), vx.hypot(vy));
            if la < 0.3 || lb < 0.3 {
                continue;
            }
            let cs = (ux * vx + uy * vy) / (la * lb);
            if cs < -0.5 {
                if w.last().is_some_and(|x: &Cek| x.t == "bk" && x.i == Some(ii[k - 1])) {
                    continue;
                }
                let dz = b.3 - (a.3 + c.3) / 2.0;
                let sud = crate::struktur::js_round(cs.max(-1.0).acos() * 180.0 / std::f64::consts::PI);
                let rl = if dz.abs() >= 0.2 { format!(", RL {}{} m dari rata-rata tetangganya", if dz > 0.0 { "+" } else { "" }, js_fixed(dz, 2)) } else { String::new() };
                w.push(Cek { i: Some(ii[k]), ..cek("bk", 1, format!("Titik {} balik arah ({sud}°){rl}: cek urutan atau salah tembak.", b.0)) });
            }
        }
    }
    let mut n: Vec<(String, usize)> = Vec::new();
    for q in &p {
        match n.iter_mut().find(|x| x.0 == q.0) {
            Some(x) => x.1 += 1,
            None => n.push((q.0.clone(), 1)),
        }
    }
    let dup: Vec<&str> = n.iter().filter(|x| x.1 > 1).map(|x| x.0.as_str()).collect();
    if !dup.is_empty() {
        w.push(cek("id", 1, format!("ID ganda di file ini: {}{}.", dup.iter().take(6).copied().collect::<Vec<_>>().join(", "), if dup.len() > 6 { " …" } else { "" })));
    }
    let str_ = |g: &J| g.get("str").is_some_and(|v| !v.is_null() && v.as_bool() != Some(false));
    for (gi, g) in pf.iter().enumerate() {
        let gp: Vec<String> = g.get("P").and_then(|v| v.as_array()).map(|a| a.iter().map(|r| baris(r).0).collect()).unwrap_or_default();
        if gi == fi || str_(g) || str_(f) || (p[0].0 == "1" && gp.first().is_some_and(|x| x == "1")) {
            continue;
        }
        let mut x: Vec<&str> = Vec::new();
        for q in &p {
            if gp.contains(&q.0) && !x.contains(&q.0.as_str()) {
                x.push(&q.0);
            }
        }
        if !x.is_empty() {
            let nm = g.get("nm").map(crate::plan::teks).unwrap_or_default();
            w.push(cek("ix", 0, format!("ID {}{} juga dipakai di {nm}: nomor bentrok bila digabung.", x.iter().take(6).copied().collect::<Vec<_>>().join(", "), if x.len() > 6 { " …" } else { "" })));
        }
    }
    if !str_(f) {
        if p.iter().all(|q| q.4.is_empty()) {
            w.push(cek("kd", 0, "Tanpa kolom kode (VN / KT / CH …): semua titik masuk satu kategori.".into()));
        }
        let n0 = crate::saring::js_angka(&p[0].0);
        if p.iter().all(|q| !q.0.is_empty() && q.0.bytes().all(|c| c.is_ascii_digit())) && n0 > 1.0 {
            w.push(cek("no", 0, format!("Nomor titik mulai dari {} (1–{} tidak ada di file ini).", crate::bor::js_angka(n0), crate::bor::js_angka(n0 - 1.0))));
        }
    }
    w
}

/// file pick-up baru (`{id, nm, P, on, lab, line[, str]}`)
pub fn pf_baru(id: i64, nm: &str, p: Vec<J>, str_: bool) -> J {
    let mut o = Map::new();
    o.insert("id".into(), json!(id));
    o.insert("nm".into(), json!(nm));
    o.insert("P".into(), J::Array(p));
    o.insert("on".into(), json!(true));
    o.insert("lab".into(), json!("id"));
    o.insert("line".into(), json!(false));
    if str_ {
        o.insert("str".into(), json!(true));
    }
    J::Object(o)
}

/// koreksi RL semua titik sebesar `x` (`f.kor` diakumulasi)
pub fn koreksi_rl(f: &mut J, x: f64) {
    let r3 = |v: f64| crate::komposit::to_fixed(v, 3);
    if let Some(a) = f.get_mut("P").and_then(|v| v.as_array_mut()) {
        for r in a.iter_mut() {
            let z = baris(r).3;
            if let Some(c) = r.get_mut(3) {
                *c = jn(r3(z + x));
            }
        }
    }
    let kor = f.get("kor").and_then(|v| v.as_f64()).unwrap_or(0.0);
    f["kor"] = jn(r3(kor + x));
}

/// pecah file pick-up di titik `i`: file baru `<nm>_b` (sebelum ekstensi) berisi titik i…
pub fn pecah(f: &mut J, i: usize, id: i64) -> J {
    let nm = crate::plan::teks(&f["nm"]);
    let re = regex::Regex::new(r"(\.\w+)?$").unwrap();
    let nm2 = re.replace(&nm, "_b$1").into_owned();
    let p = f["P"].as_array().cloned().unwrap_or_default();
    let (a, b) = p.split_at(i.min(p.len()));
    let mut o = Map::new();
    o.insert("id".into(), json!(id));
    o.insert("nm".into(), json!(nm2));
    o.insert("P".into(), J::Array(b.to_vec()));
    for k in ["on", "lab", "line", "kor", "str"] {
        o.insert(k.into(), f.get(k).cloned().unwrap_or(J::Null));
    }
    f["P"] = J::Array(a.to_vec());
    // JSON.stringify membuang kunci bernilai undefined
    o.retain(|_, v| !v.is_null());
    J::Object(o)
}
