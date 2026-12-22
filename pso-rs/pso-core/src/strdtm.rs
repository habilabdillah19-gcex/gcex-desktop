//! Pembaca Surpac STR (ASCII & biner) dan DTM (ASCII & biner) — port `readStr`, `strSeqBin`, `dtmBin`, `readDtm`.
use regex::Regex;

#[derive(Debug, Clone)]
pub struct Seg {
    pub pts: Vec<[f64; 3]>,
    pub sn: Option<f64>,
}

#[derive(Debug, Clone)]
pub struct Solid {
    pub nama: String,
    pub v: Vec<f64>,
    pub t: Vec<u32>,
    pub nv: usize,
    pub nt: usize,
    pub bin: bool,
    pub drop: usize,
}

fn rxn(s: &str) -> bool {
    static R: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
    R.get_or_init(|| Regex::new(r"^[+-]?(\d+\.?\d*|\.\d+)([eE][+-]?\d+)?$").unwrap()).is_match(s)
}
fn be_dbl(u: &[u8], o: usize) -> f64 {
    u.get(o..o + 8).map_or(f64::NAN, |b| f64::from_be_bytes(b.try_into().unwrap()))
}
fn be_i32(u: &[u8], o: usize) -> i32 {
    u.get(o..o + 4).map_or(0, |b| i32::from_be_bytes(b.try_into().unwrap()))
}
fn ok1(v: f64) -> bool { v.is_finite() && v.abs() < 1e8 }
fn teks(u: &[u8]) -> String { String::from_utf8_lossy(u).into_owned() }
fn js_number(s: &str) -> f64 {
    let t = s.trim();
    if t.is_empty() { 0.0 } else { t.parse::<f64>().unwrap_or(f64::NAN) }
}
fn bname(n: &str) -> String {
    match n.rfind('.') { Some(i) if i + 1 < n.len() => n[..i].to_string(), _ => n.to_string() }
}

struct Pengumpul { segs: Vec<Seg>, cur: Vec<[f64; 3]>, csn: Option<f64> }
impl Pengumpul {
    fn new() -> Self { Pengumpul { segs: vec![], cur: vec![], csn: None } }
    fn flush(&mut self) {
        if !self.cur.is_empty() {
            self.segs.push(Seg { pts: std::mem::take(&mut self.cur), sn: self.csn });
        }
        self.cur.clear();
    }
}

fn str_seq_bin(u: &[u8], ds: usize, end: usize, yx: bool) -> Option<Vec<Seg>> {
    let sane = |p: usize| -> bool {
        if p + 29 > end { return false; }
        let (y0, x0, z0) = (be_dbl(u, p + 5), be_dbl(u, p + 13), be_dbl(u, p + 21));
        (x0 == 0.0 && y0 == 0.0 && z0 == 0.0) || (ok1(x0) && ok1(y0) && z0.abs() < 1e6 && (x0.abs() > 1e-3 || y0.abs() > 1e-3))
    };
    let tampil = |b: u8| (32..=126).contains(&b);
    let mut start: Option<usize> = None;
    for k in 0..=16 {
        let p = ds + k;
        if u.get(p) != Some(&0) || !sane(p) { continue; }
        let mut nx = p + 29;
        while nx < end && tampil(u[nx]) { nx += 1; }
        if nx + 29 > end || (u.get(nx) == Some(&0) && sane(nx)) { start = Some(p); break; }
    }
    let start = start?;
    let mut g = Pengumpul::new();
    let (mut pn, mut o, mut nd) = (-1i64, start, 0);
    while o + 29 <= end {
        if u[o] != 0 || !sane(o) {
            if end - o > 64 { return None; }
            break;
        }
        let no = be_i32(u, o + 1) as i64;
        let (mut yy, mut xx, zz) = (be_dbl(u, o + 5), be_dbl(u, o + 13), be_dbl(u, o + 21));
        if !yx { std::mem::swap(&mut xx, &mut yy); }
        if xx == 0.0 && yy == 0.0 && zz == 0.0 {
            g.flush();
            pn = -1;
        } else {
            if pn >= 0 && no != pn { g.flush(); }
            pn = no;
            g.csn = Some(no as f64);
            g.cur.push([xx, yy, zz]);
        }
        o += 29;
        let o1 = o;
        while o < end && tampil(u[o]) { o += 1; }
        if o > o1 { nd += 1; }
    }
    if nd == 0 { return None; }
    g.flush();
    Some(g.segs)
}

pub fn read_str(u: &[u8], yx: bool) -> Result<Vec<Seg>, String> {
    let (mut nl, mut ds) = (0, None);
    for (i, &b) in u.iter().enumerate() {
        if b == 10 {
            nl += 1;
            if nl == 2 { ds = Some(i + 1); break; }
        }
    }
    let Some(ds) = ds.filter(|&d| d < u.len()) else { return Err("format STR tidak dikenali".into()) };
    let c = u[ds];
    let mut g = Pengumpul::new();
    if (48..=57).contains(&c) || [32, 45, 13, 10, 9, 43, 46].contains(&c) {
        let txt = teks(u);
        let mut prev: Option<String> = None;
        let ws = Regex::new(r"\s+").unwrap();
        for l in txt.split('\n') {
            let l = l.strip_suffix('\r').unwrap_or(l);
            let ln = l.replace('\t', " ");
            let ln = ln.trim();
            if ln.is_empty() { continue; }
            let a: Vec<String> = if ln.contains(',') { ln.split(',').map(|s| s.trim().to_string()).collect() } else { ws.split(ln).map(|s| s.trim().to_string()).collect() };
            let (sn, mut x, mut y, z);
            if a.len() >= 4 && rxn(&a[0]) && rxn(&a[1]) && rxn(&a[2]) && rxn(&a[3]) {
                sn = a[0].clone(); x = js_number(&a[1]); y = js_number(&a[2]); z = js_number(&a[3]);
            } else if a.len() == 3 && rxn(&a[0]) && rxn(&a[1]) && rxn(&a[2]) {
                sn = "1".into(); x = js_number(&a[0]); y = js_number(&a[1]); z = js_number(&a[2]);
            } else { continue; }
            if yx { std::mem::swap(&mut x, &mut y); }
            if x == 0.0 && y == 0.0 && z == 0.0 { g.flush(); prev = None; continue; }
            if prev.as_ref().is_some_and(|p| *p != sn) { g.flush(); }
            g.csn = Some(js_number(&sn));
            prev = Some(sn);
            g.cur.push([x, y, z]);
        }
        g.flush();
        return Ok(g.segs);
    }
    let mut end = u.len();
    let mut k = u.len() as i64 - 3;
    while k >= ds as i64 && u.len() as i64 - k <= 64 {
        let kk = k as usize;
        if u[kk] == 69 && u[kk + 1] == 78 && u[kk + 2] == 68 { end = kk; break; }
        k -= 1;
    }
    if let Some(sq) = str_seq_bin(u, ds, end, yx) { return Ok(sq); }
    let (mut r, mut best) = (29usize, -1.0f64);
    let panjang = end as i64 - ds as i64;
    let mut rs = 29;
    while rs <= 29 + 8 * 12 {
        let o0 = (ds as i64 + panjang.rem_euclid(rs as i64) * if panjang < 0 { -1 } else { 1 }) as usize;
        let nr = ((end as i64 - o0 as i64) / rs as i64).max(0) as usize;
        let st = (nr / 3000).max(1);
        let (mut good, mut tot) = (0, 0);
        let mut q = 0;
        while q < nr {
            let p = o0 + q * rs;
            let (y0, x0, z0) = (be_dbl(u, p + 5), be_dbl(u, p + 13), be_dbl(u, p + 21));
            tot += 1;
            if (x0 == 0.0 && y0 == 0.0 && z0 == 0.0) || (ok1(x0) && ok1(y0) && z0.abs() < 1e6 && (x0.abs() > 1e-3 || y0.abs() > 1e-3)) { good += 1; }
            q += st;
        }
        let sc = if tot > 0 { good as f64 / tot as f64 } else { 0.0 };
        if sc > best + 1e-9 { best = sc; r = rs; }
        if sc == 1.0 { break; }
        rs += 8;
    }
    let mut o = ds + ((end - ds) % r);
    let mut pn = -1i64;
    while o + r <= end {
        let no = u[o + 1] as i64 * 16777216 + (((u[o + 2] as i64) << 16) | ((u[o + 3] as i64) << 8) | u[o + 4] as i64);
        let (mut yy, mut xx, zz) = (be_dbl(u, o + 5), be_dbl(u, o + 13), be_dbl(u, o + 21));
        if !yx { std::mem::swap(&mut xx, &mut yy); }
        if xx == 0.0 && yy == 0.0 && zz == 0.0 { g.flush(); pn = -1; }
        else {
            if pn >= 0 && no != pn { g.flush(); }
            pn = no;
            g.csn = Some(no as f64);
            g.cur.push([xx, yy, zz]);
        }
        o += r;
    }
    g.flush();
    Ok(g.segs)
}

fn dtm_bin(u: &[u8]) -> Result<Option<(Vec<i64>, i64)>, String> {
    let len = u.len();
    let mut hdr_end: Option<usize> = None;
    let mut i = 1;
    while i + 3 < len {
        if u[i] == 69 && u[i + 1] == 78 && u[i + 2] == 68 && u[i - 1] == 0 {
            let mut j = i + 3;
            while j < len && u[j] == 0 { j += 1; }
            if u.get(j) == Some(&1) || u.get(j) == Some(&2) { hdr_end = Some(i + 3); break; }
        }
        i += 1;
    }
    if hdr_end.is_none() {
        for i in 0..len.saturating_sub(3).min(4096) {
            if u[i] == 69 && u[i + 1] == 78 && u[i + 2] == 68 { hdr_end = Some(i + 3); break; }
        }
    }
    let Some(mut o) = hdr_end else { return Ok(None) };
    let (mut tri, mut mx, mut nb, mut rs) = (Vec::new(), 0i64, false, 0usize);
    while o < len && u[o] == 0 { o += 1; }
    let nbre = Regex::new(r"(?i)neighbours\s*=\s*yes").unwrap();
    while o < len {
        let t = u[o];
        if t == 1 {
            o += 9;
            while o < len && u[o] == 0 { o += 1; }
            continue;
        }
        if t == 2 {
            let mut j = o + 5;
            while j < len && u[j] != 0 { j += 1; }
            nb = nbre.is_match(&teks(&u[(o + 5).min(len)..j.min(len)]));
            o = j;
            while o < len && u[o] == 0 { o += 1; }
            rs = 0;
            continue;
        }
        if t == 3 {
            if rs == 0 {
                let id0 = be_i32(u, o + 1);
                let cand = [if nb { 33 } else { 21 }, 33, 21, 29, 25, 37, 41];
                for c in cand {
                    let q = o + c;
                    if q >= len || u[q] == 255 || (u[q] == 3 && be_i32(u, q + 1) == id0 + 1) || u[q] == 1 || u[q] == 2 { rs = c; break; }
                }
                if rs == 0 { return Err("struktur record segitiga DTM biner tidak dikenali".into()); }
            }
            let (a, b, c2) = (be_i32(u, o + 5) as i64, be_i32(u, o + 9) as i64, be_i32(u, o + 13) as i64);
            if a < 1 || b < 1 || c2 < 1 { return Err(format!("indeks titik DTM biner tidak valid (record di byte {o})")); }
            tri.extend([a - 1, b - 1, c2 - 1]);
            mx = mx.max(a).max(b).max(c2);
            o += rs;
            continue;
        }
        if t == 255 || t == 0 { break; }
        return Err(format!("record DTM biner tidak dikenali (tipe {t} di byte {o})"));
    }
    Ok(Some((tri, mx)))
}

/// `readDtm`: `strs` = pasangan (nama berkas, isi) untuk titik-titik DTM.
pub fn read_dtm(u: &[u8], nama: &str, strs: &[(String, Vec<u8>)], yx: bool) -> Result<Solid, String> {
    let mut nl = 0;
    while nl < u.len() && u[nl] != 10 && nl < 2000 { nl += 1; }
    let head = teks(&u[..nl]);
    let refn = head.split(',').next().unwrap_or("").trim().to_string();
    let mut tri: Vec<i64> = Vec::new();
    let mut mx = 0i64;
    let bin = (nl + 1..u.len().min(nl + 400)).any(|i| u[i] == 0);
    if bin {
        if let Some((t, m)) = dtm_bin(u)? { tri = t; mx = m; }
    } else {
        let txt = teks(u);
        let ang = Regex::new(r"^\s*\d+\s*$").unwrap();
        for l in txt.split('\n').skip(1) {
            let l = l.strip_suffix('\r').unwrap_or(l);
            let a: Vec<&str> = l.split(',').collect();
            if a.len() < 4 || !ang.is_match(a[0]) { continue; }
            let (p, q, r) = (js_number(a[1]), js_number(a[2]), js_number(a[3]));
            if !(p > 0.0 && q > 0.0 && r > 0.0) { continue; }
            tri.extend([p as i64 - 1, q as i64 - 1, r as i64 - 1]);
            mx = mx.max(p as i64).max(q as i64).max(r as i64);
        }
    }
    if tri.is_empty() { return Err(format!("{nama}: tidak ada segitiga di file DTM")); }
    let low = { let l = refn.to_lowercase(); l.strip_suffix(".str").map(str::to_string).unwrap_or(l) };
    let base = |n: &str| { let l = n.to_lowercase(); let l = l.rsplit(['\\', '/']).next().unwrap_or("").to_string(); l.strip_suffix(".str").map(str::to_string).unwrap_or(l) };
    let cocok = strs.iter().find(|x| {
        let n = base(&x.0);
        !low.is_empty() && (n == low || n.ends_with(&format!("_{low}")) || n.ends_with(&format!("-{low}")) || n.ends_with(&low))
    });
    let s = cocok.or(if low.is_empty() && strs.len() == 1 { strs.first() } else { None });
    let Some(s) = s else {
        return Err(format!("{nama}: titik DTM ini tersimpan di file string \"{}\"{} Pilih file \"{}\" bersama file .dtm ini (nama file jangan diubah).",
            if refn.is_empty() { "*.str" } else { &refn },
            if strs.is_empty() { String::new() } else { format!(" — file yang dipilih ({}) bukan pasangannya.", strs.iter().map(|x| x.0.as_str()).collect::<Vec<_>>().join(", ")) },
            if refn.is_empty() { ".str" } else { &refn }));
    };
    let segs = read_str(&s.1, yx)?;
    let mut p: Vec<Option<[f64; 3]>> = Vec::new();
    let mut ps: Vec<Option<[f64; 3]>> = Vec::new();
    for g in &segs {
        for q in &g.pts { p.push(Some(*q)); ps.push(Some(*q)); }
        ps.push(None);
    }
    let nt0 = tri.len() / 3;
    let lim = (nt0 as f64 * 0.005).floor() as usize;
    let ada = |a: &Vec<Option<[f64; 3]>>, i: i64| i >= 0 && a.get(i as usize).is_some_and(|x| x.is_some());
    let bad = |a: &Vec<Option<[f64; 3]>>| (0..tri.len()).step_by(3).filter(|&t| !ada(a, tri[t]) || !ada(a, tri[t + 1]) || !ada(a, tri[t + 2])).count();
    let (bp, bs) = (bad(&p), bad(&ps));
    let (okp, oks) = (bp <= lim, bs <= lim);
    let med = |a: &Vec<Option<[f64; 3]>>| -> f64 {
        let st = ((tri.len() / 3 / 3000) * 3).max(3);
        let mut l: Vec<f64> = Vec::new();
        let mut t = 0;
        while t < tri.len() {
            if let (Some(Some(pp)), Some(Some(qq))) = (a.get(tri[t] as usize), a.get(tri[t + 1] as usize)) { l.push((pp[0] - qq[0]).hypot(pp[1] - qq[1])); }
            t += st;
        }
        l.sort_by(|a, b| a.partial_cmp(b).unwrap());
        if l.is_empty() { f64::INFINITY } else { l[l.len() >> 1] }
    };
    let use_s = oks && (!okp || (segs.len() > 1 && med(&ps) < med(&p)));
    if !okp && !oks {
        return Err(format!("{nama}: DTM merujuk titik ke-{mx} tetapi {} hanya berisi {} titik ({} record termasuk pemisah string): file string tidak cocok.", s.0, p.len(), ps.len()));
    }
    let aa = if use_s { &ps } else { &p };
    let mut drop = 0;
    if (if use_s { bs } else { bp }) > 0 {
        let mut t2 = Vec::new();
        for k in (0..tri.len()).step_by(3) {
            if ada(aa, tri[k]) && ada(aa, tri[k + 1]) && ada(aa, tri[k + 2]) { t2.extend([tri[k], tri[k + 1], tri[k + 2]]); } else { drop += 1; }
        }
        tri = t2;
    }
    if use_s {
        let mut map = vec![-1i64; ps.len()];
        let mut n = 0;
        for k in 0..ps.len() { if ps[k].is_some() { map[k] = n; n += 1; } }
        for k in 0..tri.len() { tri[k] = map[tri[k] as usize]; }
    }
    let mut v = Vec::with_capacity(p.len() * 3);
    for q in p.iter().flatten() { v.extend_from_slice(q); }
    Ok(Solid { nama: bname(nama), v, t: tri.iter().map(|&x| x as u32).collect(), nv: p.len(), nt: tri.len() / 3, bin, drop })
}
