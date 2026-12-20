//! Ekspor hasil: STR/DTM permukaan shell, outline crest/lantai, CSV blok tergali, block model Surpac `.mdl`, wilayah STR.
use crate::model::Grid;
use std::collections::HashMap;

/// `Number.prototype.toFixed` JS (pembulatan setengah-naik pada nilai desimal eksak).
pub fn fmt_fixed(v: f64, d: usize) -> String {
    if v.is_nan() { return "NaN".into(); }
    if v.is_infinite() { return if v < 0.0 { "-Infinity".into() } else { "Infinity".into() }; }
    let neg = v < 0.0;
    let s = format!("{:.*}", d + 40, v.abs());
    let (ent, frac) = s.split_once('.').unwrap();
    let mut digits: Vec<u8> = ent.bytes().chain(frac.bytes().take(d)).collect();
    if frac.as_bytes()[d] >= b'5' {
        let mut i = digits.len();
        loop {
            if i == 0 { digits.insert(0, b'1'); break; }
            i -= 1;
            if digits[i] == b'9' { digits[i] = b'0'; } else { digits[i] += 1; break; }
        }
    }
    let nint = digits.len() - d;
    let mut o = String::new();
    if neg { o.push('-'); }
    o.push_str(std::str::from_utf8(&digits[..nint]).unwrap());
    if d > 0 { o.push('.'); o.push_str(std::str::from_utf8(&digits[nint..]).unwrap()); }
    o
}

/// Satu shell hasil optimasi yang diekspor.
pub struct ShellEks<'a> {
    pub label: &'a str,
    pub rl: Option<f64>,
    pub mask: &'a [u8],
}

const NL: &str = "\r\n";

pub fn permukaan_shell(m: &Grid, mask: &[u8]) -> Vec<f64> {
    let c = m.nx * m.ny;
    (0..c).map(|cc| {
        let dasar = m.pit.as_ref().map_or(m.topo[cc], |p| p[cc]);
        let mut bot = f64::INFINITY;
        for k in 0..m.nz { if mask[cc + c * k] != 0 { bot = m.z0 + k as f64 * m.dz; break; } }
        dasar.min(bot)
    }).collect()
}

fn nama_aman(label: &str) -> String {
    // label.replace(/[^A-Za-z0-9.]+/g,'_')
    let mut o = String::new();
    let mut dalam = false;
    for ch in label.chars() {
        if ch.is_ascii_alphanumeric() || ch == '.' { o.push(ch); dalam = false; } else if !dalam { o.push('_'); dalam = true; }
    }
    o
}

pub struct HasilStr { pub nama: String, pub str_: String, pub dtm: String, pub n_titik: usize, pub n_segitiga: usize }

pub fn ekspor_str(m: &Grid, sh: &ShellEks, tanggal: &str) -> HasilStr {
    let z = permukaan_shell(m, sh.mask);
    let nama = format!("PSO_{}", nama_aman(sh.label));
    let mut idx = vec![-1i64; m.nx * m.ny];
    let mut s = format!("{nama},{tanggal},,Pit shell hasil optimasi bukan desain pit{NL}0, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000{NL}");
    let mut n = 0i64;
    for j in 0..m.ny {
        for i in 0..m.nx {
            let c = i + m.nx * j;
            if !z[c].is_finite() { continue; }
            n += 1;
            idx[c] = n;
            s += &format!("1,{},{},{},{NL}", fmt_fixed(m.y0 + (j as f64 + 0.5) * m.dy, 3), fmt_fixed(m.x0 + (i as f64 + 0.5) * m.dx, 3), fmt_fixed(z[c], 3));
        }
    }
    s += &format!("0, 0.000, 0.000, 0.000,{NL}0, 0.000, 0.000, 0.000, END{NL}");
    let mut d = format!("{nama}.str,{NL}0, 0.000, 0.000, 0.000, END{NL}OBJECT, 1, {NL}TRISOLATION, 1, {NL}");
    let mut t = 0usize;
    for j in 0..m.ny.saturating_sub(1) {
        for i in 0..m.nx.saturating_sub(1) {
            let (a, b, c, e) = (idx[i + m.nx * j], idx[i + 1 + m.nx * j], idx[i + m.nx * (j + 1)], idx[i + 1 + m.nx * (j + 1)]);
            let mut tri: Vec<[i64; 3]> = Vec::new();
            if a > 0 && b > 0 && e > 0 && c > 0 { tri.push([a, b, e]); tri.push([a, e, c]); }
            else {
                let v: Vec<i64> = [a, b, e, c].into_iter().filter(|&x| x > 0).collect();
                if v.len() == 3 { tri.push([v[0], v[1], v[2]]); }
            }
            for [p, q, r] in tri { t += 1; d += &format!("{t}, {p}, {q}, {r}, 0, 0, 0,{NL}"); }
        }
    }
    d += &format!("END{NL}");
    HasilStr { nama, str_: s, dtm: d, n_titik: n as usize, n_segitiga: t }
}

/// Kontur 0,5 (marching squares) dari nilai 0/1 per kolom → poligon tertutup (konektivitas 4).
pub fn kontur_biner(m: &Grid, v: &[u8]) -> Vec<Vec<[f64; 2]>> {
    let (w, h) = (m.nx as i32 + 2, m.ny as i32 + 2);
    let a = |i: i32, j: i32| -> u8 { if i < 1 || j < 1 || i > m.nx as i32 || j > m.ny as i32 { 0 } else { v[(i - 1) as usize + m.nx * (j - 1) as usize] } };
    type Kunci = (u8, i32, i32);
    let mut idmap: HashMap<Kunci, usize> = HashMap::new();
    let mut urut: Vec<Kunci> = Vec::new();
    let mut adj: Vec<Vec<usize>> = Vec::new();
    let mut id = |k: Kunci, idmap: &mut HashMap<Kunci, usize>, urut: &mut Vec<Kunci>, adj: &mut Vec<Vec<usize>>| -> usize {
        *idmap.entry(k).or_insert_with(|| { urut.push(k); adj.push(vec![]); urut.len() - 1 })
    };
    let mut tambah = |p: Kunci, q: Kunci| {
        let ip = id(p, &mut idmap, &mut urut, &mut adj);
        adj[ip].push(usize::MAX); // ditempatkan sementara; diganti setelah id q diketahui
        let iq = id(q, &mut idmap, &mut urut, &mut adj);
        *adj[ip].last_mut().unwrap() = iq;
        adj[iq].push(ip);
    };
    for j in 0..h - 1 {
        for i in 0..w - 1 {
            let (aa, bb, cc, dd) = (a(i, j), a(i + 1, j), a(i + 1, j + 1), a(i, j + 1));
            let kode = aa | bb << 1 | cc << 2 | dd << 3;
            if kode == 0 || kode == 15 { continue; }
            let (bw, ka, at, ki) = ((b'h', i, j), (b'v', i + 1, j), (b'h', i, j + 1), (b'v', i, j));
            if kode == 5 { tambah(ki, bw); tambah(ka, at); continue; }
            if kode == 10 { tambah(bw, ka); tambah(at, ki); continue; }
            let mut e: Vec<Kunci> = Vec::new();
            if aa != bb { e.push(bw); }
            if bb != cc { e.push(ka); }
            if dd != cc { e.push(at); }
            if aa != dd { e.push(ki); }
            tambah(e[0], e[1]);
        }
    }
    let xy = |k: Kunci| -> [f64; 2] {
        let (gi, gj) = if k.0 == b'h' { (k.1 as f64 + 0.5, k.2 as f64) } else { (k.1 as f64, k.2 as f64 + 0.5) };
        [m.x0 + (gi - 0.5) * m.dx, m.y0 + (gj - 0.5) * m.dy]
    };
    let mut lewat = vec![false; urut.len()];
    let mut poli = Vec::new();
    for s0 in 0..urut.len() {
        if lewat[s0] { continue; }
        let mut p: Vec<[f64; 2]> = Vec::new();
        let (mut pr, mut c) = (usize::MAX, Some(s0));
        while let Some(cu) = c {
            if lewat[cu] { break; }
            lewat[cu] = true;
            p.push(xy(urut[cu]));
            let n = adj[cu].iter().copied().find(|&x| x != pr && !lewat[x]);
            pr = cu;
            c = n;
        }
        poli.push(p);
    }
    poli
}

pub struct HasilOutline { pub nama: String, pub teks: String, pub crest: usize, pub lantai: usize, pub rl: f64 }

pub fn teks_outline(m: &Grid, sh: &ShellEks, tanggal: &str) -> HasilOutline {
    let c = m.nx * m.ny;
    let z = permukaan_shell(m, sh.mask);
    let dasar: &Vec<f64> = m.pit.as_ref().unwrap_or(&m.topo);
    let gali: Vec<u8> = (0..c).map(|k| (z[k] < dasar[k] - 1e-9) as u8).collect();
    let rl = sh.rl.unwrap_or_else(|| (0..c).filter(|&k| gali[k] != 0).fold(f64::INFINITY, |a, k| a.min(z[k])));
    let lantai: Vec<u8> = (0..c).map(|k| (gali[k] != 0 && (z[k] - rl).abs() < 0.1) as u8).collect();
    let zdi = |x: f64, y: f64| -> f64 {
        let fi = ((x - m.x0) / m.dx - 0.5).max(0.0).min(m.nx as f64 - 1.0);
        let fj = ((y - m.y0) / m.dy - 0.5).max(0.0).min(m.ny as f64 - 1.0);
        let i = (fi.floor()).min(m.nx as f64 - 2.0);
        let j = (fj.floor()).min(m.ny as f64 - 2.0);
        let (u, w) = (fi - i, fj - j);
        let g = |a: f64, b: f64| dasar[a as usize + m.nx * b as usize];
        if m.nx < 2 || m.ny < 2 { dasar[0] } else { (1.0 - u) * (1.0 - w) * g(i, j) + u * (1.0 - w) * g(i + 1.0, j) + u * w * g(i + 1.0, j + 1.0) + (1.0 - u) * w * g(i, j + 1.0) }
    };
    let nama = format!("PSO_outline_{}", nama_aman(sh.label));
    let mut s = format!("{nama},{tanggal},,Outline crest dan lantai hasil optimasi bukan desain pit{NL}0, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000{NL}");
    let mut np = [0usize; 2];
    let mut tulis = |no: i32, p: &Vec<[f64; 2]>, zf: &dyn Fn(f64, f64) -> f64, ket: &str| {
        for q in p.iter().chain(std::iter::once(&p[0])) {
            s += &format!("{no},{},{},{},{ket}{NL}", fmt_fixed(q[1], 3), fmt_fixed(q[0], 3), fmt_fixed(zf(q[0], q[1]), 3));
        }
        s += &format!("0, 0.000, 0.000, 0.000,{NL}");
    };
    for p in kontur_biner(m, &gali) { tulis(1, &p, &zdi, "crest"); np[0] += 1; }
    let ket_l = format!("lantai RL {}", fmt_fixed(rl, 1));
    for p in kontur_biner(m, &lantai) { tulis(2, &p, &|_, _| rl, &ket_l); np[1] += 1; }
    s += &format!("0, 0.000, 0.000, 0.000, END{NL}");
    HasilOutline { nama, teks: s, crest: np[0], lantai: np[1], rl }
}

/// CSV blok tergali: blok pada shell mana pun, diberi label shell pertama yang memuatnya.
pub fn ekspor_blok(m: &Grid, labels: &[&str], masks: &[&[u8]]) -> String {
    let c = m.nx * m.ny;
    let mut s = String::from("x,y,z,i,j,k,kadar,shell\n");
    for q in 0..m.grade.len() {
        let Some(first) = masks.iter().position(|mk| mk[q] != 0) else { continue };
        let (k, cc) = (q / c, q % c);
        let (i, j) = (cc % m.nx, cc / m.nx);
        s += &format!("{},{},{},{i},{j},{k},{},{}\n", fmt_fixed(m.x0 + (i as f64 + 0.5) * m.dx, 2), fmt_fixed(m.y0 + (j as f64 + 0.5) * m.dy, 2), fmt_fixed(m.z0 + (k as f64 + 0.5) * m.dz, 2), fmt_fixed(m.grade[q] as f64, 3), labels[first]);
    }
    s
}

/// Block model Surpac `.mdl` (Version 4.0, octree seragam, atribut float64). `shells` kosong = hanya kadar + dens.
pub fn bangun_mdl(m: &Grid, shells: &[&[u8]], pil: i64, nama_proyek: &str, densitas: f64) -> (String, Vec<u8>, usize) {
    let c = m.nx * m.ny;
    let nn = [m.nx, m.ny, m.nz];
    let bs = [m.dx, m.dy, m.dz];
    let o3 = [m.x0, m.y0, m.z0];
    let l = ((*nn.iter().max().unwrap() as f64).log2().ceil() as i32).max(1);
    let rt: Vec<f64> = bs.iter().map(|b| b * 2f64.powi(l)).collect();
    let adash = !shells.is_empty();
    let sel: Option<&[u8]> = if adash && pil >= 0 { shells.get(pil as usize).copied() } else { None };
    let mut atr = vec!["kadar", "dens"];
    if adash { atr.extend(["shell", "pilih"]); }
    let (na, rs) = (atr.len(), 8 + 8 * atr.len());
    let nama = {
        let t = nama_proyek.trim();
        let t = if t.is_empty() { "PSO" } else { t };
        let mut o = String::new();
        let mut dalam = false;
        for ch in t.chars() {
            if ch.is_alphanumeric() && ch.is_ascii() || ch == '_' || ch == '.' || ch == '-' { o.push(ch); dalam = false; } else if !dalam { o.push('_'); dalam = true; }
        }
        o
    };
    let mut p: Vec<u8> = Vec::new();
    p.extend_from_slice(b"### Block Model ###\nVersion 4.0\n");
    p.push(0);
    p.extend_from_slice(format!("{nama}.mdl").as_bytes());
    p.push(0);
    p.push(0);
    p.extend_from_slice(&[0u8; 12]);
    for v in o3.iter().chain(rt.iter()).chain(rt.iter()) { p.extend_from_slice(&v.to_be_bytes()); }
    p.extend_from_slice(&0i32.to_be_bytes());
    p.extend_from_slice(&(na as i32).to_be_bytes());
    for a in &atr {
        p.extend_from_slice(a.as_bytes());
        p.push(0);
        p.extend_from_slice(&0i32.to_be_bytes());
        p.extend_from_slice(&2i32.to_be_bytes());
        p.extend_from_slice(&2i32.to_be_bytes());
        p.extend_from_slice(&0f64.to_be_bytes());
        p.push(0);
    }
    p.extend_from_slice(&0i32.to_be_bytes());
    let mut n = 0usize;
    for cc in 0..c {
        for k in 0..m.nz {
            if m.z0 + (k as f64 + 0.5) * m.dz <= m.topo[cc] { n += 1; } else { break; }
        }
    }
    let mut b = vec![0u8; n * rs + 8];
    let mut q0 = 0usize;
    for k in 0..m.nz {
        for j in 0..m.ny {
            for i in 0..m.nx {
                let cc = i + m.nx * j;
                if !(m.z0 + (k as f64 + 0.5) * m.dz <= m.topo[cc]) { continue; }
                let q = cc + c * k;
                let (mut dg, mut ib, mut lo) = (0u32, 0u32, 0u32);
                for lv in 1..=l {
                    let bb = l - lv;
                    let d = ((((i >> bb) & 1) << 2) | (((j >> bb) & 1) << 1) | ((k >> bb) & 1)) as u32;
                    if lv <= 3 { dg |= d << (3 * (lv - 1)); } else if lv <= 9 { ib |= d << (3 * (lv - 4)); } else { lo |= d.wrapping_shl(3 * (lv as u32 - 10)); }
                }
                b[q0..q0 + 4].copy_from_slice(&((ib << 14) | (dg << 5) | l as u32).to_be_bytes());
                b[q0 + 4..q0 + 8].copy_from_slice(&lo.to_be_bytes());
                let mut o = q0 + 8;
                let mut put = |v: f64, o: &mut usize| { b[*o..*o + 8].copy_from_slice(&v.to_be_bytes()); *o += 8; };
                put(m.grade[q] as f64, &mut o);
                put(m.dens.as_ref().map_or(densitas, |d| d[q] as f64), &mut o);
                if adash {
                    let f = shells.iter().position(|mk| mk[q] != 0).map_or(0.0, |x| (x + 1) as f64);
                    put(f, &mut o);
                    put(if sel.is_some_and(|s| s[q] != 0) { 1.0 } else { 0.0 }, &mut o);
                }
                q0 += rs;
            }
        }
    }
    for x in &mut b[q0..q0 + 8] { *x = 255; }
    p.extend_from_slice(&b);
    (nama, p, n)
}

/// Poligon wilayah ke STR (atau kotak bila hanya x1..y2).
pub fn ekspor_wilayah(poligon: &[[f64; 2]], z: f64, tanggal: &str) -> String {
    let mut t = format!("PSO_wilayah,{tanggal},,Poligon wilayah Pit Shell Optimization{NL}0, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000{NL}");
    for q in poligon.iter().chain(std::iter::once(&poligon[0])) {
        t += &format!("1, {}, {}, {}, wilayah{NL}", fmt_fixed(q[1], 3), fmt_fixed(q[0], 3), fmt_fixed(z, 3));
    }
    t += &format!("0, 0.000, 0.000, 0.000,{NL}0, 0.000, 0.000, 0.000, END{NL}");
    t
}
