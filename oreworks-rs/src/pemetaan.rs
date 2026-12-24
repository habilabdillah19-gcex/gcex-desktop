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

// ------------------------------------------------------------------ fitur pemetaan
/// `FMK`: kunci, nama, geometri (line / poly / pt), warna, awalan nama
pub const FMK: [(&str, &str, &str, &str, &str); 7] = [
    ("vein", "Vein pick-up", "line", "#c92a2a", "VN"),
    ("ch", "Channel sampling", "line", "#1971c2", "CH"),
    ("kon", "Kontak geologi", "line", "#212529", "KT"),
    ("sl", "Jejak struktur", "line", "#5f3dc4", "SL"),
    ("pol", "Poligon litologi / alterasi", "poly", "#2b8a3e", "PG"),
    ("grab", "Grab sample", "pt", "#e8590c", "GB"),
    ("obs", "Stasiun observasi / foto", "pt", "#495057", "OB"),
];

pub fn fmk(k: &str) -> (&'static str, &'static str, &'static str, &'static str, &'static str) {
    FMK.iter().copied().find(|x| x.0 == k).unwrap_or(FMK[2])
}

/// jenis isian atribut
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Isian {
    Teks,
    Angka,
    Tanggal,
    Pilih(&'static [&'static str]),
}

/// `FMATT`: atribut per jenis fitur (kunci, label, isian)
pub fn fmatt(k: &str) -> &'static [(&'static str, &'static str, Isian)] {
    use Isian::*;
    match k {
        "vein" => &[
            ("grup", "Layer / nama vein", Teks),
            ("jenis", "Jenis", Pilih(&["Vein", "Veinlet", "Stockwork", "Breksi hidrotermal", "Vein zone"])),
            ("tebal", "Tebal (m)", Angka),
            ("dip", "Dip", Angka),
            ("dd", "Dip direction", Angka),
            ("dalam", "Kedalaman ke bawah (m)", Angka),
            ("atas", "Tinggi ke atas (m)", Angka),
            ("mineral", "Mineralogi", Teks),
            ("tekstur", "Tekstur", Teks),
            ("ket", "Keterangan", Teks),
        ],
        "ch" => &[("grup", "Layer / grup", Teks), ("tgl", "Tanggal", Tanggal), ("geolog", "Geolog / sampler", Teks), ("lebar", "Lebar channel (cm)", Angka), ("lokasi", "Lokasi / bench", Teks), ("ket", "Keterangan", Teks)],
        "kon" => &[("grup", "Layer", Teks), ("dari", "Unit di satu sisi", Teks), ("ke", "Unit di sisi lain", Teks), ("jenis", "Jenis kontak", Pilih(&["Tajam", "Gradasional", "Sesar", "Intrusif", "Tidak pasti"])), ("ket", "Keterangan", Teks)],
        "sl" => &[("grup", "Layer", Teks), ("jenis", "Jenis", Pilih(&["Sesar", "Sesar dugaan", "Kekar", "Shear zone", "Breksi sesar", "Lainnya"])), ("dip", "Dip", Angka), ("dd", "Dip direction", Angka), ("ket", "Keterangan", Teks)],
        "pol" => &[("tipe", "Tipe", Pilih(&["Litologi", "Alterasi", "Mineralisasi", "Oksidasi", "Lainnya"])), ("kode", "Kode / layer (mis. AND, ARG, QV)", Teks), ("ket", "Deskripsi", Teks)],
        "grab" => &[("grup", "Layer / grup", Teks), ("sid", "Sample_ID", Teks), ("tgl", "Tanggal", Tanggal), ("lith", "Litologi", Teks), ("alt", "Alterasi", Teks), ("ket", "Deskripsi", Teks)],
        "obs" => &[("grup", "Layer", Teks), ("stasiun", "Stasiun", Teks), ("tgl", "Tanggal", Tanggal), ("foto", "No. foto", Teks), ("ket", "Catatan", Teks)],
        _ => &[],
    }
}

/// isian yang ditawari saran dari isian sebelumnya (`FMTEKS`)
pub const FMTEKS: [&str; 9] = ["lith", "alt", "mineral", "tekstur", "dari", "ke", "kode", "geolog", "lokasi"];

pub fn pts(f: &J) -> Vec<[f64; 3]> {
    f.get("pts").and_then(|v| v.as_array()).map(|a| a.iter().map(|p| [0, 1, 2].map(|k| p.get(k).and_then(|x| x.as_f64()).unwrap_or(f64::NAN))).collect()).unwrap_or_default()
}

pub fn set_pts(f: &mut J, p: &[[f64; 3]]) {
    f["pts"] = J::Array(p.iter().map(|q| json!([jn(q[0]), jn(q[1]), jn(q[2])])).collect());
}

pub fn kunci(f: &J) -> String {
    crate::plan::teks(&f["k"])
}

/// `fmCum`: panjang kumulatif 3D
pub fn fm_cum(p: &[[f64; 3]]) -> Vec<f64> {
    let mut c = vec![0.0];
    for k in 1..p.len() {
        let d = ((p[k][0] - p[k - 1][0]).powi(2) + (p[k][1] - p[k - 1][1]).powi(2) + (p[k][2] - p[k - 1][2]).powi(2)).sqrt();
        c.push(c[k - 1] + d);
    }
    c
}

/// `fmLen`
pub fn fm_len(f: &J) -> f64 {
    let p = pts(f);
    let c = fm_cum(&p);
    let mut l = *c.last().unwrap_or(&0.0);
    if fmk(&kunci(f)).2 == "poly" && p.len() > 2 {
        let (a, b) = (p[0], p[p.len() - 1]);
        l += (a[0] - b[0]).hypot(a[1] - b[1]);
    }
    l
}

/// `fmArea`: luas datar dikurangi lubang
pub fn fm_area(f: &J) -> f64 {
    let ar = |p: &[[f64; 3]]| {
        let mut a = 0.0;
        for i in 0..p.len() {
            let q = p[(i + 1) % p.len()];
            a += p[i][0] * q[1] - q[0] * p[i][1];
        }
        a.abs() / 2.0
    };
    let hol: f64 = f.get("hol").and_then(|v| v.as_array()).map(|h| h.iter().map(|r| ar(&pts(&json!({"pts": r})))).sum()).unwrap_or(0.0);
    (ar(&pts(f)) - hol).max(0.0)
}

fn iv_lama(old: &[J], i: usize) -> J {
    let o = old.get(i).cloned().unwrap_or(json!({}));
    let s = |k: &str| o.get(k).filter(|v| !v.is_null() && v.as_str() != Some("")).cloned().unwrap_or(json!(""));
    json!({"sid": s("sid"), "v": o.get("v").filter(|v| v.is_object()).cloned().unwrap_or(json!({})), "lith": s("lith"), "alt": s("alt"), "desc": s("desc")})
}

fn iv_satu(f: f64, t: f64, o: J) -> J {
    let r3 = |x: f64| jn(crate::komposit::to_fixed(x, 3));
    let mut m = Map::new();
    m.insert("f".into(), r3(f));
    m.insert("t".into(), r3(t));
    if let J::Object(x) = o {
        m.extend(x);
    }
    J::Object(m)
}

fn ivs(f: &J) -> Vec<J> {
    f.get("iv").and_then(|v| v.as_array()).cloned().unwrap_or_default()
}

/// `fmIvN`: N interval sama panjang
pub fn iv_n(f: &mut J, n: f64) {
    let n = crate::struktur::js_round(n).max(1.0) as usize;
    let c = fm_cum(&pts(f));
    let t = *c.last().unwrap_or(&0.0);
    let old = ivs(f);
    let iv: Vec<J> = (0..n).map(|i| iv_satu(t * i as f64 / n as f64, if i == n - 1 { t } else { t * (i + 1) as f64 / n as f64 }, iv_lama(&old, i))).collect();
    f["iv"] = J::Array(iv);
    f["ivm"] = json!(-3);
    f["ivn"] = json!(n);
}

/// `fmIvSeg`: satu interval per segmen titik
pub fn iv_seg(f: &mut J) {
    f["ivn"] = json!(0);
    f["ivm"] = json!(0);
    let c = fm_cum(&pts(f));
    let old = ivs(f);
    let mut iv = Vec::new();
    for k in 1..c.len() {
        if c[k] - c[k - 1] < 1e-6 {
            continue;
        }
        let o = iv_lama(&old, iv.len());
        iv.push(iv_satu(c[k - 1], c[k], o));
    }
    f["iv"] = J::Array(iv);
}

/// `fmIvLen`: interval tiap L m
pub fn iv_len(f: &mut J, l: f64) {
    f["ivn"] = json!(0);
    f["ivm"] = jn(l);
    let c = fm_cum(&pts(f));
    let t = *c.last().unwrap_or(&0.0);
    let old = ivs(f);
    let mut iv = Vec::new();
    let (mut a, mut i) = (0.0, 0);
    while a < t - 1e-6 {
        iv.push(iv_satu(a, t.min(a + l), iv_lama(&old, i)));
        a += l;
        i += 1;
    }
    f["iv"] = J::Array(iv);
}

/// `fmGeomDone`: susun ulang interval channel sesudah bentuk berubah
pub fn geom_done(f: &mut J) {
    if kunci(f) != "ch" {
        return;
    }
    let ivn = f.get("ivn").and_then(|v| v.as_f64()).unwrap_or(0.0);
    let ivm = f.get("ivm").and_then(|v| v.as_f64()).unwrap_or(f64::NAN);
    if ivn > 0.0 {
        iv_n(f, ivn);
    } else if ivm > 0.0 {
        iv_len(f, ivm);
    } else if ivm == -1.0 {
        let c = fm_cum(&pts(f));
        let t = *c.last().unwrap_or(&0.0);
        let mut iv: Vec<J> = ivs(f).into_iter().filter(|v| v["f"].as_f64().unwrap_or(0.0) < t - 1e-3).collect();
        if let Some(l) = iv.last_mut() {
            l["t"] = jn(crate::komposit::to_fixed(t, 3));
        }
        f["iv"] = J::Array(iv);
    } else {
        iv_seg(f);
    }
}

/// `fmCode`
pub fn fm_code(f: &J) -> String {
    let a = &f["a"];
    let k = crate::plan::teks(&a["kode"]);
    if !k.is_empty() && !a["kode"].is_null() {
        return k;
    }
    let t = crate::plan::teks(&a["tipe"]);
    if a["tipe"].is_null() { String::new() } else { t }
}

/// `fmGrp`: nama kelompok (layer) fitur
pub fn fm_grp(f: &J) -> String {
    let a = &f["a"];
    let s = |k: &str| if a[k].is_null() { String::new() } else { crate::plan::teks(&a[k]) };
    if kunci(f) == "pol" {
        let t = s("tipe");
        let k = s("kode");
        format!("{}{}", if t.is_empty() { String::new() } else { format!("{t}: ") }, if k.is_empty() { "(tanpa kode)".into() } else { k })
    } else {
        let g = s("grup");
        if g.is_empty() { "(tanpa layer)".into() } else { g }
    }
}

/// `fmHariIni` (tanggal lokal YYYY-MM-DD) — diberikan pemanggil agar fungsi tetap murni
/// `fmIkutTerakhir`: atribut dari fitur terakhir sekategori + isian sesi lapangan
pub fn ikut_terakhir(f: &mut J, semua: &[J], sesi: &J, hari_ini: &str) {
    let k = kunci(f);
    let at = fmatt(&k);
    let last = semua.iter().rev().find(|q| kunci(q) == k && q.get("id") != f.get("id")).cloned();
    let kosong = |v: Option<&J>| v.is_none_or(|v| v.is_null() || v.as_str() == Some(""));
    if let Some(l) = last {
        for (kk, _, _) in at {
            if ["sid", "ket", "stasiun", "foto", "tgl", "dip", "dd", "tebal"].contains(kk) {
                continue;
            }
            if kosong(f["a"].get(*kk)) && !kosong(l["a"].get(*kk)) {
                f["a"][*kk] = l["a"][*kk].clone();
            }
        }
    }
    for kk in ["geolog", "lokasi"] {
        let s = sesi.get(kk).filter(|v| !kosong(Some(v)));
        if let Some(v) = s {
            if at.iter().any(|a| a.0 == kk) {
                f["a"][kk] = v.clone();
            }
        }
    }
    if at.iter().any(|a| a.0 == "tgl") && kosong(f["a"].get("tgl")) {
        let t = sesi.get("tgl").filter(|v| !kosong(Some(v))).cloned().unwrap_or(json!(hari_ini));
        f["a"]["tgl"] = t;
    }
}

/// `fmNew`: fitur baru di `fm` (bagian pemetaan); `grp` = isian Layer. Mengembalikan indeks fitur.
pub fn fitur_baru(fm: &mut J, k: &str, p: &[[f64; 3]], grp: &str, hari_ini: &str) -> usize {
    let kk = fmk(k);
    let semua = fm["F"].as_array().cloned().unwrap_or_default();
    let n = semua.iter().filter(|f| kunci(f) == k).count() + 1;
    let id = fm.get("id").and_then(|v| v.as_i64()).unwrap_or(semua.len() as i64 + 1);
    fm["id"] = json!(id + 1);
    let mut f = json!({"id": id, "k": k, "nm": format!("{}-{:03}", kk.4, n), "pts": [], "on": true, "a": {}});
    set_pts(&mut f, p);
    let gv = grp.trim();
    if !gv.is_empty() {
        f["a"][if k == "pol" { "kode" } else { "grup" }] = json!(gv);
    }
    if k == "pol" {
        let kode = fm_code(&f);
        if let Some(l) = semua.iter().rev().find(|q| kunci(q) == "pol" && fm_code(q) == kode) {
            f["a"]["tipe"] = l["a"]["tipe"].clone();
        }
    }
    let sesi = fm.get("sesi").cloned().unwrap_or(json!({}));
    ikut_terakhir(&mut f, &semua, &sesi, hari_ini);
    if k == "ch" {
        iv_seg(&mut f);
    }
    if k == "grab" {
        f["a"]["sid"] = f["nm"].clone();
    }
    // Studio Pemetaan (pemilik): poligon dengan layer aktif ikut grup
    let a = fm["F"].as_array_mut().unwrap();
    a.push(f);
    a.len() - 1
}

/// `fmSmooth`: tambah titik & bulatkan tikungan (Chaikin)
pub fn haluskan(f: &mut J) {
    let p = pts(f);
    let cl = fmk(&kunci(f)).2 == "poly";
    if p.len() < 3 {
        return;
    }
    let n = p.len();
    let mut o = if cl { vec![] } else { vec![p[0]] };
    let seg = if cl { n } else { n - 1 };
    for i in 0..seg {
        let (a, b) = (p[i], p[(i + 1) % n]);
        o.push([0, 1, 2].map(|k| 0.75 * a[k] + 0.25 * b[k]));
        o.push([0, 1, 2].map(|k| 0.25 * a[k] + 0.75 * b[k]));
    }
    if !cl {
        o.push(p[n - 1]);
    }
    set_pts(f, &o);
    geom_done(f);
}

/// `fmSimplify`: Douglas–Peucker 3D dengan toleransi `tol`
pub fn luruskan(f: &mut J, tol: f64) {
    let p = pts(f);
    if p.len() < 3 {
        return;
    }
    let mut keep = vec![false; p.len()];
    keep[0] = true;
    keep[p.len() - 1] = true;
    let dist = |q: [f64; 3], a: [f64; 3], b: [f64; 3]| {
        let ab = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let ap = [q[0] - a[0], q[1] - a[1], q[2] - a[2]];
        let l2 = ab.iter().map(|v| v * v).sum::<f64>();
        let l2 = if l2 == 0.0 { 1e-12 } else { l2 };
        let t = ((ap[0] * ab[0] + ap[1] * ab[1] + ap[2] * ab[2]) / l2).clamp(0.0, 1.0);
        (0..3).map(|k| (q[k] - (a[k] + ab[k] * t)).powi(2)).sum::<f64>().sqrt()
    };
    let mut st = vec![(0usize, p.len() - 1)];
    while let Some((i, j)) = st.pop() {
        let (mut mx, mut mi) = (-1.0, 0);
        for k in i + 1..j {
            let d = dist(p[k], p[i], p[j]);
            if d > mx {
                mx = d;
                mi = k;
            }
        }
        if mx > tol {
            keep[mi] = true;
            st.push((i, mi));
            st.push((mi, j));
        }
    }
    let o: Vec<[f64; 3]> = p.iter().enumerate().filter(|(i, _)| keep[*i]).map(|(_, q)| *q).collect();
    if fmk(&kunci(f)).2 == "poly" && o.len() < 3 {
        return;
    }
    set_pts(f, &o);
    geom_done(f);
}

/// balik arah garis
pub fn balik(f: &mut J) {
    let mut p = pts(f);
    p.reverse();
    set_pts(f, &p);
    geom_done(f);
}

/// `fmFollow`: sisip titik tiap `step` m dan tempel ke permukaan (`zf` = RL permukaan atau NaN). (disisipkan, di luar)
pub fn ikuti_topo(f: &mut J, step: f64, zf: &dyn Fn(f64, f64) -> f64) -> (usize, usize) {
    let p = pts(f);
    let n = p.len();
    let cl = fmk(&kunci(f)).2 == "poly" && n > 2;
    let mut o: Vec<[f64; 3]> = Vec::new();
    let mut idx = Vec::new();
    let mut miss = 0;
    let mut z = |e: f64, nn: f64, zd: f64| {
        let q = zf(e, nn);
        if q.is_finite() {
            q
        } else {
            miss += 1;
            zd
        }
    };
    for i in 0..n {
        let a = p[i];
        idx.push(o.len());
        o.push([a[0], a[1], z(a[0], a[1], a[2])]);
        if i == n - 1 && !cl {
            break;
        }
        let b = p[(i + 1) % n];
        let l = (b[0] - a[0]).hypot(b[1] - a[1]);
        let k = (l / step).floor() as usize;
        let ext = if l / step - k as f64 > 0.25 { 1 } else { 0 };
        for j in 1..k + ext {
            let t = j as f64 * step / l;
            if t >= 1.0 {
                break;
            }
            let (e, nn) = (a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t);
            o.push([e, nn, z(e, nn, a[2] + (b[2] - a[2]) * t)]);
        }
    }
    if kunci(f) == "ch" && !ivs(f).is_empty() {
        let (c0, c1) = (fm_cum(&p), fm_cum(&o));
        let map = |d: f64| {
            let mut k = 0;
            while k + 2 < c0.len() && c0[k + 1] < d {
                k += 1;
            }
            let dn = c0[k + 1] - c0[k];
            let u = (d - c0[k]) / if dn == 0.0 { 1.0 } else { dn };
            c1[idx[k]] + (c1[idx[k + 1]] - c1[idx[k]]) * u.clamp(0.0, 1.0)
        };
        let iv: Vec<J> = ivs(f)
            .into_iter()
            .map(|mut v| {
                let (a, b) = (v["f"].as_f64().unwrap_or(0.0), v["t"].as_f64().unwrap_or(0.0));
                v["f"] = jn(crate::komposit::to_fixed(map(a), 3));
                v["t"] = jn(crate::komposit::to_fixed(map(b), 3));
                v
            })
            .collect();
        f["iv"] = J::Array(iv);
        f["ivm"] = json!(-1);
    }
    set_pts(f, &o);
    (o.len() - n, miss)
}

/// `dlNum` (dengan `fmNum`)
pub fn dl_num(v: &str) -> f64 {
    let mut s = v.trim().to_string();
    if s.is_empty() {
        return f64::NAN;
    }
    if s.starts_with('<') || s.starts_with('≤') {
        s = regex::Regex::new(r"^[<≤]=?\s*").unwrap().replace(&s, "").into_owned();
    } else if s.starts_with('>') {
        s = regex::Regex::new(r"^>=?\s*").unwrap().replace(&s, "").into_owned();
    }
    let x = fm_num(&s);
    if !x.is_finite() {
        return f64::NAN;
    }
    if x < 0.0 {
        if x <= -90.0 {
            return f64::NAN;
        }
        return -x;
    }
    x
}

/// `fmTempel`: tempel tabel dari Excel ke interval channel; mengembalikan (baris terisi, unsur dikenali)
pub fn tempel(f: &mut J, els: &mut Vec<String>, t: &str) -> (usize, Vec<String>) {
    let rows: Vec<Vec<String>> = regex::Regex::new(r"\r?\n").unwrap().split(t).map(|l| regex::Regex::new(r"\t|;").unwrap().split(l).map(String::from).collect()).collect();
    let h: Vec<String> = rows[0].iter().map(|s| s.trim().to_string()).collect();
    let hl: Vec<String> = h.iter().map(|s| regex::Regex::new(r"[\s_.-]+").unwrap().replace_all(&s.to_lowercase(), "").into_owned()).collect();
    let pos = |re: &str| {
        let r = regex::Regex::new(re).unwrap();
        hl.iter().position(|x| r.is_match(x)).map(|i| i as i64).unwrap_or(-1)
    };
    let isid = pos(r"(?i)^(sampleid|sample|sid|sampel|nosampel|nosampel|kode sampel)$");
    let il = pos(r"^(lith|litho|litologi|lithology)$");
    let ia = pos(r"^(alt|alterasi|alteration)$");
    let idd = pos(r"^(desc|deskripsi|ket|keterangan|description|remarks?)$");
    let re_x = regex::Regex::new(r"(?i)^(from|to|dari|sampai|#|no)$").unwrap();
    let ie: Vec<(String, usize)> = h
        .iter()
        .enumerate()
        .filter(|(i, hh)| {
            let i = *i as i64;
            i != isid && i != il && i != ia && i != idd && !re_x.is_match(hh) && rows[1..].iter().any(|r| r.get(i as usize).is_some_and(|v| dl_num(v).is_finite()))
        })
        .map(|(i, hh)| (hh.clone(), i))
        .collect();
    for (hh, _) in &ie {
        if !els.contains(hh) {
            els.push(hh.clone());
        }
    }
    let mut iv = ivs(f);
    let (mut n, mut k) = (0, 0usize);
    for r in &rows[1..] {
        if !r.iter().any(|v| !v.trim().is_empty()) {
            continue;
        }
        let mut vi: Option<usize> = None;
        let sel = |i: i64| r.get(i as usize).cloned().unwrap_or_else(|| "undefined".into());
        if isid >= 0 {
            let s = sel(isid).trim().to_string();
            vi = iv.iter().position(|q| crate::plan::teks(&q["sid"]) == s);
            if vi.is_none() {
                vi = iv.iter().enumerate().position(|(j, q)| crate::plan::teks(&q["sid"]).is_empty() && j >= k);
                if let Some(j) = vi {
                    iv[j]["sid"] = json!(s);
                }
            }
        } else if k < iv.len() {
            vi = Some(k);
        }
        k += 1;
        let Some(j) = vi else { continue };
        let v = &mut iv[j];
        if !v["v"].is_object() {
            v["v"] = json!({});
        }
        for (hh, i) in &ie {
            let x = dl_num(&r.get(*i).cloned().unwrap_or_default());
            v["v"][hh] = if x.is_finite() { jn(x) } else { J::Null };
        }
        if il >= 0 {
            v["lith"] = json!(sel(il).trim());
        }
        if ia >= 0 {
            v["alt"] = json!(sel(ia).trim());
        }
        if idd >= 0 {
            v["desc"] = json!(sel(idd).trim());
        }
        n += 1;
    }
    f["iv"] = J::Array(iv);
    (n, ie.into_iter().map(|x| x.0).collect())
}

/// Sample_ID otomatis: awalan + nomor mulai, lebar ≥ 3
pub fn isi_sid(f: &mut J, pre: &str, st: i64) {
    let mut iv = ivs(f);
    let w = 3.max((st + iv.len() as i64).to_string().len());
    for (i, v) in iv.iter_mut().enumerate() {
        v["sid"] = json!(format!("{pre}{:0w$}", st + i as i64));
    }
    f["a"]["pre"] = json!(pre);
    f["iv"] = J::Array(iv);
}

/// "dari pick-up": nomor `1-12`, `kode:VN`, `5` (pisah koma / spasi / titik koma); kosong = semua
pub fn pilih_pickup(p: &[J], s: &str) -> Result<Vec<J>, String> {
    let s = s.trim();
    if s.is_empty() {
        return Ok(p.to_vec());
    }
    let mut o = Vec::new();
    let re = regex::Regex::new(r"^([^-]+)-([^-]+)$").unwrap();
    for tk in regex::Regex::new(r"[;,\s]+").unwrap().split(s).filter(|x| !x.is_empty()) {
        let id = |x: &str| p.iter().position(|q| baris(q).0 == x);
        if let Some(m) = re.captures(tk) {
            let (Some(a), Some(b)) = (id(&m[1]), id(&m[2])) else { return Err(format!("Nomor {tk} tidak ditemukan.")) };
            if a <= b {
                o.extend(p[a..=b].iter().cloned());
            } else {
                o.extend(p[b..=a].iter().rev().cloned());
            }
        } else if tk.len() >= 5 && tk[..5].eq_ignore_ascii_case("kode:") {
            o.extend(p.iter().filter(|q| baris(q).4 == tk[5..]).cloned());
        } else {
            match id(tk) {
                Some(i) => o.push(p[i].clone()),
                None => return Err(format!("Nomor {tk} tidak ditemukan.")),
            }
        }
    }
    Ok(o)
}

// ---------------------------------------------------------------- ekspor (`fmChCsv`, Grab / Fitur CSV, `fmStr`)

/// `String(v)` JS untuk nilai JSON (null → "")
pub fn js_str(v: &J) -> String {
    match v {
        J::Null => String::new(),
        J::Number(n) => crate::bor::js_angka(n.as_f64().unwrap_or(0.0)),
        J::String(s) => s.clone(),
        J::Bool(b) => b.to_string(),
        J::Array(a) => a.iter().map(|x| if x.is_null() { String::new() } else { js_str(x) }).collect::<Vec<_>>().join(","),
        J::Object(_) => "[object Object]".into(),
    }
}

/// `v || ''`
fn atau_kosong(v: &J) -> String {
    match v {
        J::Null | J::Bool(false) => String::new(),
        J::Number(n) if n.as_f64() == Some(0.0) => String::new(),
        _ => js_str(v),
    }
}

/// `fmQ`
pub fn fm_q(v: &str) -> String {
    if v.contains(['"', ',', ';', '\n', '\r']) {
        format!("\"{}\"", v.replace('"', "\"\""))
    } else {
        v.to_string()
    }
}

fn els_dari(fm: &J) -> Vec<String> {
    fm["els"].as_array().map(|a| a.iter().map(js_str).collect()).unwrap_or_default()
}

fn fx(x: f64, n: usize) -> String {
    crate::komposit::to_fixed_s(x, n)
}

fn nilai_unsur(v: &J) -> String {
    match v.as_f64() {
        Some(x) if x.is_finite() => crate::bor::js_angka(x),
        _ => String::new(),
    }
}

/// `fmChCsv`: [collar, survey, assay, geologi] (tanpa BOM)
pub fn ch_csv(fm: &J) -> Option<[String; 4]> {
    let ff = fm["F"].as_array()?;
    let ch: Vec<&J> = ff.iter().filter(|f| kunci(f) == "ch").collect();
    if ch.is_empty() {
        return None;
    }
    let e = els_dari(fm);
    let mut co = vec!["Holeid,X,Y,Z,Maxdepth,Type,Tanggal,Geolog,Lebar_cm,Lokasi".to_string()];
    let mut sv = vec!["Holeid,Depth,Dip,Azimuth".to_string()];
    let mut asy = vec![format!("Holeid,From,To,Sample_ID,{}", e.iter().map(|x| fm_q(x)).collect::<Vec<_>>().join(","))];
    let mut ge = vec!["Holeid,From,To,Lith,Alt,Deskripsi".to_string()];
    for f in ch {
        let p = pts(f);
        let c = fm_cum(&p);
        let t = *c.last().unwrap_or(&0.0);
        let p0 = p[0];
        let a = &f["a"];
        let nm = js_str(&f["nm"]);
        co.push([nm.clone(), fx(p0[0], 3), fx(p0[1], 3), fx(p0[2], 3), fx(t, 3), "CH".into(), atau_kosong(&a["tgl"]), atau_kosong(&a["geolog"]), js_str(&a["lebar"]), atau_kosong(&a["lokasi"])].iter().map(|x| fm_q(x)).collect::<Vec<_>>().join(","));
        for k in 1..p.len() {
            let (pa, pb) = (p[k - 1], p[k]);
            let dh = (pb[0] - pa[0]).hypot(pb[1] - pa[1]);
            if c[k] - c[k - 1] < 1e-6 {
                continue;
            }
            let az = ((pb[0] - pa[0]).atan2(pb[1] - pa[1]) * 180.0 / std::f64::consts::PI + 360.0) % 360.0;
            let dip = (pa[2] - pb[2]).atan2(dh) * 180.0 / std::f64::consts::PI;
            sv.push([fm_q(&nm), fx(c[k - 1], 3), fx(dip, 2), fx(az, 2)].join(","));
        }
        for v in f["iv"].as_array().map(|x| x.as_slice()).unwrap_or(&[]) {
            let (vf, vt) = (v["f"].as_f64().unwrap_or(0.0), v["t"].as_f64().unwrap_or(0.0));
            let mut r = vec![fm_q(&nm), fx(vf, 3), fx(vt, 3), fm_q(&js_str(&v["sid"]))];
            r.extend(e.iter().map(|x| nilai_unsur(&v["v"][x.as_str()])));
            asy.push(r.join(","));
            let (l, al, d) = (atau_kosong(&v["lith"]), atau_kosong(&v["alt"]), atau_kosong(&v["desc"]));
            if !l.is_empty() || !al.is_empty() || !d.is_empty() {
                ge.push([nm.clone(), fx(vf, 3), fx(vt, 3), js_str(&v["lith"]), js_str(&v["alt"]), js_str(&v["desc"])].iter().map(|x| fm_q(x)).collect::<Vec<_>>().join(","));
            }
        }
    }
    let j = |v: Vec<String>| v.join("\r\n") + "\r\n";
    Some([j(co), j(sv), j(asy), j(ge)])
}

/// Grab CSV (`fmxgb`)
pub fn grab_csv(fm: &J) -> Option<String> {
    let ff = fm["F"].as_array()?;
    let g: Vec<&J> = ff.iter().filter(|f| kunci(f) == "grab").collect();
    if g.is_empty() {
        return None;
    }
    let e = els_dari(fm);
    let mut o = vec![format!("Sample_ID,X,Y,Z,{},Tanggal,Litologi,Alterasi,Deskripsi", e.iter().map(|x| fm_q(x)).collect::<Vec<_>>().join(","))];
    for f in g {
        let p = pts(f)[0];
        let a = &f["a"];
        let sid = { let s = atau_kosong(&a["sid"]); if s.is_empty() { js_str(&f["nm"]) } else { s } };
        let mut r: Vec<String> = [sid, fx(p[0], 3), fx(p[1], 3), fx(p[2], 3)].iter().map(|x| fm_q(x)).collect();
        r.extend(e.iter().map(|x| { let v = &a["v"][x.as_str()]; if v.is_null() { String::new() } else { js_str(v) } }));
        r.extend([atau_kosong(&a["tgl"]), atau_kosong(&a["lith"]), atau_kosong(&a["alt"]), atau_kosong(&a["ket"])].iter().map(|x| fm_q(x)));
        o.push(r.join(","));
    }
    Some(o.join("\r\n") + "\r\n")
}

/// Fitur CSV (`fmxft`)
pub fn fitur_csv(fm: &J) -> Option<String> {
    let ff = fm["F"].as_array().filter(|a| !a.is_empty())?;
    let mut keys: Vec<String> = Vec::new();
    for f in ff {
        if let Some(o) = f["a"].as_object() {
            for k in o.keys() {
                if k != "v" && k != "pre" && !keys.contains(k) {
                    keys.push(k.clone());
                }
            }
        }
    }
    let mut o = vec![format!("Kategori,ID,Urut,X,Y,Z,{}", keys.iter().map(|x| fm_q(x)).collect::<Vec<_>>().join(","))];
    for f in ff {
        let nmk = fmk(&kunci(f)).1;
        for (i, p) in pts(f).iter().enumerate() {
            let mut r = vec![nmk.to_string(), js_str(&f["nm"]), (i + 1).to_string(), fx(p[0], 3), fx(p[1], 3), fx(p[2], 3)];
            r.extend(keys.iter().map(|k| if i > 0 { String::new() } else { js_str(&f["a"][k.as_str()]) }));
            o.push(r.iter().map(|x| fm_q(x)).collect::<Vec<_>>().join(","));
        }
    }
    Some(o.join("\r\n") + "\r\n")
}

/// `fmStr`: `judul` = nama project, `tanggal` = "16-Dec-26"
pub fn fm_str(fm: &J, judul: &str, tanggal: &str) -> Option<String> {
    let ff = fm["F"].as_array().filter(|a| !a.is_empty())?;
    let c = |s: String| s.replace(',', " ");
    let mut o = vec![format!("{},{tanggal},,Ore Works pemetaan lapangan", judul.replace(',', " ")), "0, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000".to_string()];
    for f in ff {
        let k = kunci(f);
        let sn = FMK.iter().position(|x| x.0 == k).map(|i| i + 1).unwrap_or(0);
        let mut p = pts(f);
        let cu = fm_cum(&p);
        if fmk(&k).2 == "poly" && !p.is_empty() {
            p.push(p[0]);
        }
        for (i, q) in p.iter().enumerate() {
            let d2 = match k.as_str() {
                "ch" => {
                    let ci = cu.get(i).copied().unwrap_or(0.0);
                    f["iv"].as_array().and_then(|a| a.iter().find(|v| (v["f"].as_f64().unwrap_or(f64::NAN) - ci).abs() < 1e-3)).map(|v| atau_kosong(&v["sid"])).unwrap_or_default()
                }
                "pol" => fm_code(f),
                "grab" => atau_kosong(&f["a"]["sid"]),
                _ => atau_kosong(&f["a"]["jenis"]),
            };
            o.push(format!("{sn}, {}, {}, {}, {}, {}", fx(q[1], 3), fx(q[0], 3), fx(q[2], 3), c(js_str(&f["nm"])), c(d2)));
        }
        o.push("0, 0.000, 0.000, 0.000,".into());
    }
    o.push("0, 0.000, 0.000, 0.000, END".into());
    Some(o.join("\r\n") + "\r\n")
}

/// objek dataset `fmChDs` di HTML juga membawa `used` / `warn` kosong (setelah `info`)
pub fn lengkapi_ds(ds: &mut J) {
    let Some(o) = ds.as_object_mut() else { return };
    let mut m = serde_json::Map::new();
    for (k, v) in std::mem::take(o) {
        let info = k == "info";
        m.insert(k, v);
        if info {
            m.insert("used".into(), J::Array(vec![]));
            m.insert("warn".into(), J::Array(vec![]));
        }
    }
    *o = m;
}
