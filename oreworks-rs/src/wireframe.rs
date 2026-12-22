//! Impor wireframe (port panel **Wireframe geologi** HTML): Leapfrog `.msh` (`readMsh`), Surpac `.dtm` + `.str`
//! pasangannya (`readDtm` / `dtmBin`, teks & biner), `.obj` (`readObj`), DXF 3DFACE / polyface mesh (`readDxfMesh`).
//! Objek tersimpan seperti `prjState().wireframe` HTML (`wiAdd` / `wiBuild`).
use crate::impor::str_read;
use crate::model::Wireframe;
use anyhow::{anyhow, bail, Result};
use serde_json::{json, Map, Value as J};
use std::collections::HashMap;

/// Palet warna wireframe baru (`WPAL`).
pub const WPAL: [&str; 10] = ["#1e88e5", "#e53935", "#43a047", "#fb8c00", "#8e24aa", "#00897b", "#6d4c41", "#d81b60", "#3949ab", "#c0ca33"];

/// Hasil baca: verteks (E, N, RL) datar + indeks segitiga.
#[derive(Debug, Clone, PartialEq)]
pub struct Mesh {
    pub v: Vec<f64>,
    pub t: Vec<u32>,
}

/// Ekstensi huruf kecil (`fext`).
pub fn ext(nm: &str) -> String {
    nm.rsplit_once('.').map(|x| x.1.to_lowercase()).unwrap_or_default()
}

/// `Number(s)` JS untuk teks yang sudah dipangkas (kosong = 0, tak terbaca = NaN).
fn js_num(s: &str) -> f64 {
    let s = s.trim();
    if s.is_empty() {
        return 0.0;
    }
    if s.chars().any(|c| c.is_ascii_alphabetic() && !matches!(c, 'e' | 'E')) {
        return match s {
            "Infinity" | "+Infinity" => f64::INFINITY,
            "-Infinity" => f64::NEG_INFINITY,
            _ => f64::NAN,
        };
    }
    s.parse().unwrap_or(f64::NAN)
}

/// `parseInt(s, 10)` JS (awalan angka; None = NaN).
fn js_int(s: &str) -> Option<i64> {
    let s = s.trim_start();
    let (neg, r) = match s.as_bytes().first() {
        Some(b'-') => (true, &s[1..]),
        Some(b'+') => (false, &s[1..]),
        _ => (false, s),
    };
    let d: String = r.chars().take_while(|c| c.is_ascii_digit()).collect();
    if d.is_empty() {
        return None;
    }
    let v: i64 = d.parse().unwrap_or(i64::MAX);
    Some(if neg { -v } else { v })
}

/// Indeks Uint32Array dari angka JS (NaN → 0, negatif → modulo 2³²).
fn u32_js(x: f64) -> u32 {
    if !x.is_finite() {
        return 0;
    }
    (x.trunc() as i64).rem_euclid(1 << 32) as u32
}

// ------------------------------------------------------------------ .msh Leapfrog
pub fn baca_msh(b: &[u8], nm: &str) -> Result<Mesh> {
    let hd: String = b[..b.len().min(4096)].iter().map(|&c| c as char).collect();
    if !hd.starts_with("%ARANZ") {
        bail!("{nm}: bukan mesh Leapfrog (ARANZ)");
    }
    let bi = hd.find("[binary]").ok_or_else(|| anyhow!("{nm}: blok [binary] tidak ditemukan"))?;
    let ii = hd.find("[index]").map(|i| i + 7).unwrap_or(6);
    let idx: Vec<Vec<String>> = hd[ii.min(bi)..bi]
        .split(';')
        .map(|l| l.split_whitespace().map(String::from).collect::<Vec<_>>())
        .filter(|a| a.len() >= 3)
        .map(|a| if a.len() == 3 { vec![a[0].clone(), a[1].clone(), "1".into(), a[2].clone()] } else { a })
        .collect();
    let mut o = bi + 8;
    let le = !(b.get(o) == Some(&0x00) && b.get(o + 1) == Some(&0xf0));
    o += 4;
    let f64_at = |o: usize| -> Result<f64> {
        let s: [u8; 8] = b.get(o..o + 8).ok_or_else(|| anyhow!("{nm}: berkas terpotong"))?.try_into().unwrap();
        Ok(if le { f64::from_le_bytes(s) } else { f64::from_be_bytes(s) })
    };
    let i32_at = |o: usize| -> Result<i32> {
        let s: [u8; 4] = b.get(o..o + 4).ok_or_else(|| anyhow!("{nm}: berkas terpotong"))?.try_into().unwrap();
        Ok(if le { i32::from_le_bytes(s) } else { i32::from_be_bytes(s) })
    };
    if (f64_at(o)? - 1.23456789).abs() > 1e-6 {
        bail!("{nm}: format biner mesh tidak dikenali");
    }
    o += 8;
    let (mut v, mut tr): (Option<Vec<f64>>, Option<Vec<f64>>) = (None, None);
    for a in &idx {
        let (name, ty, nc, n) = (&a[0], a[1].to_lowercase(), js_num(&a[2]) as usize, js_num(&a[3]) as usize);
        let sz = if ty.starts_with("double") { 8 } else { 4 };
        let len = nc * n * sz;
        let nl = name.to_lowercase();
        if nl.starts_with("loc") && sz == 8 && nc == 3 {
            v = Some((0..n * 3).map(|i| f64_at(o + i * 8)).collect::<Result<_>>()?);
        } else if nl.starts_with("tri") && nc == 3 {
            tr = Some((0..n * 3).map(|j| if sz == 4 { i32_at(o + j * 4).map(|x| x as f64) } else { f64_at(o + j * 8) }).collect::<Result<_>>()?);
        }
        o += len;
    }
    let (Some(v), Some(tr)) = (v, tr) else { bail!("{nm}: data Location / Tri tidak ditemukan") };
    let mut t: Vec<u32> = tr.iter().map(|&x| u32_js(x)).collect();
    let nv = (v.len() / 3) as u32;
    let mn = t.iter().copied().min().unwrap_or(u32::MAX);
    let mx = t.iter().copied().max();
    if mn >= 1 && mx == Some(nv) {
        t.iter_mut().for_each(|k| *k -= 1);
    } else if mx.is_some_and(|m| m >= nv) {
        bail!("{nm}: indeks segitiga di luar jumlah titik");
    }
    Ok(Mesh { v, t })
}

// ------------------------------------------------------------------ .dtm Surpac
/// `dtmBin`: segitiga DTM biner (indeks 0-based) + indeks titik terbesar (1-based).
fn dtm_bin(u: &[u8]) -> Result<Option<(Vec<i64>, i64)>> {
    let lim = u.len().saturating_sub(3).min(4096);
    let Some(hdr) = (0..lim).find(|&i| &u[i..i + 3] == b"END").map(|i| i + 3) else { return Ok(None) };
    let i32_at = |o: usize| -> i64 { u.get(o..o + 4).map(|s| i32::from_be_bytes(s.try_into().unwrap()) as i64).unwrap_or(0) };
    let (mut o, mut tri, mut mx, mut nb, mut rs) = (hdr, Vec::new(), 0i64, false, 0usize);
    while o < u.len() && u[o] == 0 {
        o += 1;
    }
    while o < u.len() {
        let t = u[o];
        if t == 1 {
            o += 9;
            while o < u.len() && u[o] == 0 {
                o += 1;
            }
            continue;
        }
        if t == 2 {
            let mut j = o + 5;
            while j < u.len() && u[j] != 0 {
                j += 1;
            }
            let txt = String::from_utf8_lossy(&u[(o + 5).min(j)..j]).to_lowercase();
            nb = regex::Regex::new(r"neighbours\s*=\s*yes").unwrap().is_match(&txt);
            o = j;
            while o < u.len() && u[o] == 0 {
                o += 1;
            }
            rs = 0;
            continue;
        }
        if t == 3 {
            if rs == 0 {
                let id0 = i32_at(o + 1);
                for c in [if nb { 33 } else { 21 }, 33, 21, 29, 25, 37, 41] {
                    let q = o + c;
                    if q >= u.len() || u[q] == 255 || (u[q] == 3 && i32_at(q + 1) == id0 + 1) || u[q] == 1 || u[q] == 2 {
                        rs = c;
                        break;
                    }
                }
                if rs == 0 {
                    bail!("struktur record segitiga DTM biner tidak dikenali");
                }
            }
            let (a, b, c) = (i32_at(o + 5), i32_at(o + 9), i32_at(o + 13));
            if a < 1 || b < 1 || c < 1 {
                bail!("indeks titik DTM biner tidak valid (record di byte {o})");
            }
            tri.extend([a - 1, b - 1, c - 1]);
            mx = mx.max(a).max(b).max(c);
            o += rs;
            continue;
        }
        if t == 255 || t == 0 {
            break;
        }
        bail!("record DTM biner tidak dikenali (tipe {t} di byte {o})");
    }
    Ok(Some((tri, mx)))
}

/// `readDtm(f, strs)`: `strs` = berkas .str yang dipilih bersama (nama, isi).
pub fn baca_dtm(u: &[u8], nm: &str, strs: &[(String, Vec<u8>)]) -> Result<Mesh> {
    let nl = u.iter().take(2000).position(|&c| c == 10).unwrap_or(u.len().min(2000));
    let head = String::from_utf8_lossy(&u[..nl]).into_owned();
    let rf = head.split(',').next().unwrap_or("").trim().to_string();
    let bin = u.iter().take((nl + 400).min(u.len())).skip(nl + 1).any(|&c| c == 0);
    let (mut tri, mut mx): (Vec<i64>, i64) = (Vec::new(), 0);
    if bin {
        if let Some((t, m)) = dtm_bin(u)? {
            tri = t;
            mx = m;
        }
    } else {
        let txt = String::from_utf8_lossy(u);
        let re = regex::Regex::new(r"^\s*\d+\s*$").unwrap();
        for l in txt.split('\n').skip(1) {
            let l = l.strip_suffix('\r').unwrap_or(l);
            let a: Vec<&str> = l.split(',').collect();
            if a.len() < 4 || !re.is_match(a[0]) {
                continue;
            }
            let (p, q, r) = (js_num(a[1]), js_num(a[2]), js_num(a[3]));
            if !(p > 0.0 && q > 0.0 && r > 0.0) {
                continue;
            }
            tri.extend([p as i64 - 1, q as i64 - 1, r as i64 - 1]);
            mx = mx.max(p as i64).max(q as i64).max(r as i64);
        }
    }
    if tri.is_empty() {
        bail!("{nm}: tidak ada segitiga di file DTM");
    }
    let low = rf.to_lowercase();
    let base = |n: &str| n.to_lowercase().rsplit(['\\', '/']).next().unwrap_or("").to_string();
    let s = strs
        .iter()
        .find(|x| {
            let n = base(&x.0);
            !low.is_empty() && (n == low || n.ends_with(&format!("_{low}")) || n.ends_with(&format!("-{low}")) || n.ends_with(&low))
        })
        .or(if low.is_empty() && strs.len() == 1 { strs.first() } else { None });
    let Some(s) = s else {
        let pilih = if strs.is_empty() { String::new() } else { format!(" — file yang dipilih ({}) bukan pasangannya", strs.iter().map(|x| x.0.as_str()).collect::<Vec<_>>().join(", ")) };
        let r = if rf.is_empty() { "*.str".to_string() } else { rf.clone() };
        let r2 = if rf.is_empty() { ".str".to_string() } else { rf.clone() };
        bail!("{nm}: titik DTM ini tersimpan di file string \"{r}\"{pilih}. Pilih file \"{r2}\" bersama file .dtm ini (nama file jangan diubah).");
    };
    let segs = str_read(&s.1, &s.0)?;
    let p: Vec<[f64; 3]> = segs.iter().flatten().copied().collect();
    let ps: Vec<Option<[f64; 3]>> = segs.iter().flat_map(|g| g.iter().map(|q| Some(*q)).chain([None])).collect();
    let ok_p = mx <= p.len() as i64;
    let mut ok_s = mx <= ps.len() as i64;
    if ok_s && tri.iter().any(|&k| ps.get(k as usize).copied().flatten().is_none()) {
        ok_s = false;
    }
    let med = |get: &dyn Fn(i64) -> Option<[f64; 3]>| -> f64 {
        let st = 3usize.max(tri.len() / 3 / 3000 * 3);
        let mut l = Vec::new();
        let mut t = 0;
        while t < tri.len() {
            if let (Some(a), Some(b)) = (get(tri[t]), get(tri[t + 1])) {
                l.push((a[0] - b[0]).hypot(a[1] - b[1]));
            }
            t += st;
        }
        l.sort_by(|a, b| a.total_cmp(b));
        if l.is_empty() { f64::INFINITY } else { l[l.len() >> 1] }
    };
    let gp = |k: i64| p.get(k as usize).copied();
    let gs = |k: i64| ps.get(k as usize).copied().flatten();
    let use_s = ok_s && (!ok_p || segs.len() > 1 && med(&gs) < med(&gp));
    if !ok_p && !ok_s {
        bail!(
            "{nm}: DTM merujuk titik ke-{} tetapi {} hanya berisi {} titik ({} record termasuk pemisah string): file string tidak cocok.",
            crate::fmt_ribu(mx as usize),
            s.0,
            crate::fmt_ribu(p.len()),
            crate::fmt_ribu(ps.len())
        );
    }
    if use_s {
        let mut map = vec![-1i64; ps.len()];
        let mut n = 0;
        for (k, q) in ps.iter().enumerate() {
            if q.is_some() {
                map[k] = n;
                n += 1;
            }
        }
        for k in tri.iter_mut() {
            *k = map[*k as usize];
        }
    }
    Ok(Mesh { v: p.iter().flatten().copied().collect(), t: tri.iter().map(|&k| u32_js(k as f64)).collect() })
}

// ------------------------------------------------------------------ .obj
pub fn baca_obj(txt: &str, nm: &str) -> Result<Mesh> {
    let (mut v, mut t) = (Vec::new(), Vec::new());
    for l in txt.split('\n') {
        let l = l.strip_suffix('\r').unwrap_or(l);
        let a: Vec<&str> = l.split_whitespace().collect();
        if a.first() == Some(&"v") && a.len() >= 4 {
            v.extend([js_num(a[1]), js_num(a[2]), js_num(a[3])]);
        } else if a.first() == Some(&"f") && a.len() >= 4 {
            let n = (v.len() / 3) as f64;
            let ix: Vec<f64> = a[1..]
                .iter()
                .map(|s| match js_int(s.split('/').next().unwrap_or("")) {
                    Some(k) if k < 0 => n + k as f64,
                    Some(k) => (k - 1) as f64,
                    None => f64::NAN,
                })
                .collect();
            for j in 1..ix.len() - 1 {
                t.extend([u32_js(ix[0]), u32_js(ix[j]), u32_js(ix[j + 1])]);
            }
        }
    }
    if t.is_empty() {
        bail!("{nm}: tidak ada face di file OBJ");
    }
    Ok(Mesh { v, t })
}

// ------------------------------------------------------------------ DXF
pub fn baca_dxf_mesh(txt: &str, nm: &str) -> Result<Mesh> {
    let l: Vec<&str> = txt.split('\n').map(|x| x.strip_suffix('\r').unwrap_or(x)).collect();
    let mut v: Vec<f64> = Vec::new();
    let mut t: Vec<Option<u32>> = Vec::new();
    let mut kunci: HashMap<[u64; 3], u32> = HashMap::new();
    let norm = |x: f64| if x == 0.0 { 0u64 } else if x.is_nan() { f64::NAN.to_bits() } else { x.to_bits() };
    let mut vid = |v: &mut Vec<f64>, x: f64, y: f64, z: f64| -> u32 {
        *kunci.entry([norm(x), norm(y), norm(z)]).or_insert_with(|| {
            let i = (v.len() / 3) as u32;
            v.extend([x, y, z]);
            i
        })
    };
    struct Ent {
        t: String,
        g: Vec<(i64, String)>,
    }
    let mut pf: Option<Vec<u32>> = None;
    let mut tutup = |ent: &mut Option<Ent>, v: &mut Vec<f64>, t: &mut Vec<Option<u32>>, pf: &mut Option<Vec<u32>>| {
        let Some(e) = ent.take() else { return };
        let num = |c: i64| e.g.iter().find(|q| q.0 == c).map(|q| js_num(&q.1)).unwrap_or(0.0);
        match e.t.as_str() {
            "3DFACE" => {
                let a = vid(v, num(10), num(20), num(30));
                let b = vid(v, num(11), num(21), num(31));
                let c = vid(v, num(12), num(22), num(32));
                let d = vid(v, num(13), num(23), num(33));
                t.extend([Some(a), Some(b), Some(c)]);
                if d != c && d != a {
                    t.extend([Some(a), Some(c), Some(d)]);
                }
            }
            "POLYLINE" => *pf = if (num(70) as i64) & 64 != 0 { Some(Vec::new()) } else { None },
            "VERTEX" if pf.is_some() => {
                let fl = num(70) as i64;
                let p = pf.as_mut().unwrap();
                if fl & 128 != 0 && fl & 64 == 0 {
                    let ix: Vec<i64> = [71, 72, 73, 74].iter().map(|&c| num(c).abs() as i64).filter(|&x| x > 0).collect();
                    let g = |k: i64| p.get((k - 1) as usize).copied();
                    for j in 1..ix.len().saturating_sub(1) {
                        t.extend([g(ix[0]), g(ix[j]), g(ix[j + 1])]);
                    }
                } else {
                    let i = vid(v, num(10), num(20), num(30));
                    p.push(i);
                }
            }
            "SEQEND" => *pf = None,
            _ => {}
        }
    };
    let (mut in_e, mut ent): (bool, Option<Ent>) = (false, None);
    let mut i = 0;
    while i + 1 < l.len() {
        let (code, val) = (js_int(l[i]), l[i + 1].trim());
        i += 2;
        let Some(code) = code else { continue };
        if code == 0 {
            if val == "ENDSEC" {
                tutup(&mut ent, &mut v, &mut t, &mut pf);
                in_e = false;
                continue;
            }
            if in_e {
                tutup(&mut ent, &mut v, &mut t, &mut pf);
                ent = Some(Ent { t: val.to_string(), g: Vec::new() });
            }
            continue;
        }
        if code == 2 && val == "ENTITIES" && ent.is_none() {
            in_e = true;
            continue;
        }
        if let Some(e) = ent.as_mut() {
            e.g.push((code, val.to_string()));
        }
    }
    tutup(&mut ent, &mut v, &mut t, &mut pf);
    let t: Vec<u32> = t.into_iter().flatten().collect();
    if t.is_empty() {
        bail!("{nm}: tidak ada 3DFACE / polyface mesh di DXF");
    }
    Ok(Mesh { v, t })
}

/// Baca satu berkas wireframe menurut ekstensinya (`strs` = .str yang dipilih bersama, untuk .dtm).
pub fn baca(nm: &str, isi: &[u8], strs: &[(String, Vec<u8>)]) -> Result<Mesh> {
    match ext(nm).as_str() {
        "msh" => baca_msh(isi, nm),
        "dtm" => baca_dtm(isi, nm, strs),
        "obj" => baca_obj(&String::from_utf8_lossy(isi), nm),
        "dxf" => baca_dxf_mesh(&String::from_utf8_lossy(isi), nm),
        _ => bail!("{nm}: format tidak dikenali"),
    }
}

/// `m.info` (`wiBuild`): "N segitiga · RL z0–z1".
pub fn info(m: &Mesh) -> String {
    let (mut z0, mut z1) = (1e9f64, -1e9f64);
    for q in m.v.chunks_exact(3) {
        z0 = z0.min(q[2]);
        z1 = z1.max(q[2]);
    }
    format!("{} segitiga · RL {}–{}", crate::fmt_ribu(m.t.len() / 3), (z0 + 0.5).floor(), (z1 + 0.5).floor())
}

/// `+x.toFixed(3)` sebagai angka JSON.
fn n3(x: f64) -> J {
    let y = crate::simpan::tetap3(x);
    if y.fract() == 0.0 && y.abs() < 9e15 { json!(y as i64) } else { json!(y) }
}

/// Objek `wireframe` project (`prjState`): `{nm, dom?, useDom?, on, col, op, ms?, v, t}`.
pub fn json_wireframe(w: &Wireframe) -> J {
    let mut m = Map::new();
    m.insert("nm".into(), json!(w.nm));
    if let Some(d) = &w.dom {
        m.insert("dom".into(), json!(d));
    }
    if let Some(u) = w.use_dom {
        m.insert("useDom".into(), json!(u));
    }
    m.insert("on".into(), json!(w.on));
    m.insert("col".into(), json!(format!("#{:02x}{:02x}{:02x}", w.warna[0], w.warna[1], w.warna[2])));
    let op: f64 = format!("{}", w.opasitas).parse().unwrap_or(w.opasitas as f64);
    m.insert("op".into(), if op.fract() == 0.0 { json!(op as i64) } else { json!(op) });
    if let Some(ms) = w.ms {
        m.insert("ms".into(), json!(ms));
    }
    m.insert("v".into(), J::Array(w.v.iter().map(|&x| n3(x)).collect()));
    m.insert("t".into(), json!(w.t));
    J::Object(m)
}
