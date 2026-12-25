//! Catchment → poligon (tahap 15) — port a98 Pit Studio HTML 0.1.39: batas raster catchment menjadi ruas (arc) BERSAMA antar
//! catchment bersebelahan (Douglas-Peucker toleransi 0,9 sel), cincin per catchment, luas poligon, elevasi titik tepi, ekspor
//! DXF R12 dan STR Surpac.
use crate::catchment::Hasil;
use crate::js::to_fixed;
use crate::tin::js_hypot;
use std::collections::{HashMap, HashSet};

#[derive(Clone, Debug)]
pub struct Arc {
    pub v: Vec<usize>,
    /// catchment di kiri / kanan arah arc (−1 = luar)
    pub l: i32,
    pub r: i32,
}

#[derive(Clone, Debug, Default)]
pub struct Poligon {
    pub v: Vec<[f64; 2]>,
    pub a: Vec<Arc>,
}

/// `cpDP`
pub fn dp(p: &[[f64; 2]], tol: f64) -> Vec<[f64; 2]> {
    if p.len() < 3 {
        return p.to_vec();
    }
    let mut keep = vec![false; p.len()];
    keep[0] = true;
    keep[p.len() - 1] = true;
    let mut st = vec![(0usize, p.len() - 1)];
    while let Some((a, b)) = st.pop() {
        let (mut m, mut dm) = (usize::MAX, tol);
        let (ax, ay) = (p[a][0], p[a][1]);
        let (dx, dy) = (p[b][0] - ax, p[b][1] - ay);
        let l2 = dx * dx + dy * dy;
        for k in a + 1..b {
            let mut t = if l2 != 0.0 { ((p[k][0] - ax) * dx + (p[k][1] - ay) * dy) / l2 } else { 0.0 };
            t = if t < 0.0 { 0.0 } else if t > 1.0 { 1.0 } else { t };
            let d = js_hypot(p[k][0] - ax - t * dx, p[k][1] - ay - t * dy);
            if d > dm {
                dm = d;
                m = k;
            }
        }
        if m != usize::MAX {
            keep[m] = true;
            st.push((a, m));
            st.push((m, b));
        }
    }
    p.iter().zip(&keep).filter(|(_, k)| **k).map(|(q, _)| *q).collect()
}

/// `cpBuild`
pub fn bangun(r: &Hasil) -> Poligon {
    let (nx, ny, cell) = (r.nx as i64, r.ny as i64, r.cell);
    let w1 = nx + 1;
    let lab = |i: i64, j: i64| if i < 0 || j < 0 || i >= nx || j >= ny { -1 } else { r.lb[(j * nx + i) as usize] };
    // Map JS: urutan sisip kunci dipertahankan
    let mut kunci: Vec<i64> = Vec::new();
    let mut adj: HashMap<i64, Vec<i64>> = HashMap::new();
    let mut add = |a: i64, b: i64| {
        for (x, y) in [(a, b), (b, a)] {
            adj.entry(x)
                .or_insert_with(|| {
                    kunci.push(x);
                    Vec::new()
                })
                .push(y);
        }
    };
    for j in 0..=ny {
        for i in 0..nx {
            if lab(i, j - 1) != lab(i, j) {
                add(j * w1 + i, j * w1 + i + 1);
            }
        }
    }
    for j in 0..ny {
        for i in 0..=nx {
            if lab(i - 1, j) != lab(i, j) {
                add(j * w1 + i, (j + 1) * w1 + i);
            }
        }
    }
    let ek = |a: i64, b: i64| a.min(b) * 2 + if (a - b).abs() == 1 { 0 } else { 1 };
    let mut used: HashSet<i64> = HashSet::new();
    let mut ch_all: Vec<Vec<i64>> = Vec::new();
    let walk = |a: i64, b: i64, used: &mut HashSet<i64>| {
        let mut ch = vec![a, b];
        used.insert(ek(a, b));
        let (mut p, mut c) = (a, b);
        while c != a && adj[&c].len() == 2 {
            let n = &adj[&c];
            let nn = if n[0] == p { n[1] } else { n[0] };
            if used.contains(&ek(c, nn)) {
                break;
            }
            used.insert(ek(c, nn));
            ch.push(nn);
            p = c;
            c = nn;
        }
        ch
    };
    for dua in [false, true] {
        for &a in &kunci {
            let n = &adj[&a];
            if (n.len() == 2) != dua {
                continue;
            }
            for &b in n {
                if !used.contains(&ek(a, b)) {
                    let w = walk(a, b, &mut used);
                    ch_all.push(w);
                }
            }
        }
    }
    let xy = |c: i64| {
        let i = c % w1;
        let j = (c - i) / w1;
        [r.x0 + i as f64 * cell, r.y1 - j as f64 * cell]
    };
    let mut pg = Poligon::default();
    let mut jn: HashMap<i64, usize> = HashMap::new();
    let tol = cell * 0.9;
    for ch in &ch_all {
        let (a, b) = (ch[0], ch[1]);
        let (ai, aj, bi, bj) = (a % w1, a / w1, b % w1, b / w1);
        let (l, rr) = if bi > ai {
            (lab(ai, aj - 1), lab(ai, aj))
        } else if bi < ai {
            (lab(bi, aj), lab(bi, aj - 1))
        } else if bj > aj {
            (lab(ai, aj), lab(ai - 1, aj))
        } else {
            (lab(ai - 1, bj), lab(ai, bj))
        };
        let mut p: Vec<[f64; 2]> = ch.iter().map(|&c| xy(c)).collect();
        let closed = ch[ch.len() - 1] == ch[0];
        if closed && p.len() > 4 {
            let (mut m, mut dm) = (1, 0.0);
            for k in 1..p.len() - 1 {
                let d = js_hypot(p[k][0] - p[0][0], p[k][1] - p[0][1]);
                if d > dm {
                    dm = d;
                    m = k;
                }
            }
            let mut q = dp(&p[..m + 1], tol);
            q.extend(dp(&p[m..], tol).into_iter().skip(1));
            p = q;
        } else {
            p = dp(&p, tol);
        }
        let mut jv = |c: i64, pg: &mut Poligon| {
            *jn.entry(c).or_insert_with(|| {
                pg.v.push(xy(c));
                pg.v.len() - 1
            })
        };
        let mut v = vec![jv(ch[0], &mut pg)];
        for q in &p[1..p.len() - 1] {
            v.push(pg.v.len());
            pg.v.push(*q);
        }
        v.push(jv(ch[ch.len() - 1], &mut pg));
        pg.a.push(Arc { v, l, r: rr });
    }
    pg
}

/// `cpRings`
pub fn cincin(g: &Poligon, l: i32) -> Vec<Vec<usize>> {
    let mut s: Vec<Vec<usize>> = Vec::new();
    for a in &g.a {
        if a.l == l {
            s.push(a.v.clone());
        } else if a.r == l {
            s.push(a.v.iter().rev().copied().collect());
        }
    }
    let mut by: HashMap<usize, Vec<usize>> = HashMap::new();
    for (k, v) in s.iter().enumerate() {
        by.entry(v[0]).or_default().push(k);
    }
    let mut done = vec![false; s.len()];
    let mut out = Vec::new();
    for k in 0..s.len() {
        if done[k] {
            continue;
        }
        let mut ring = Vec::new();
        let mut c = k;
        loop {
            done[c] = true;
            let v = &s[c];
            ring.extend_from_slice(&v[..v.len() - 1]);
            let e = v[v.len() - 1];
            if e == s[k][0] {
                break;
            }
            match by.get(&e).and_then(|x| x.iter().copied().find(|&q| !done[q])) {
                Some(n) => c = n,
                None => break,
            }
        }
        if ring.len() > 2 {
            out.push(ring);
        }
    }
    out
}

/// `cpArea`
pub fn luas(g: &Poligon, l: i32) -> f64 {
    let mut s = 0.0;
    for a in &g.a {
        let sg = if a.l == l { 1.0 } else if a.r == l { -1.0 } else { 0.0 };
        if sg == 0.0 {
            continue;
        }
        let mut t = 0.0;
        for k in 0..a.v.len() - 1 {
            let (p, q) = (g.v[a.v[k]], g.v[a.v[k + 1]]);
            t += p[0] * q[1] - q[0] * p[1];
        }
        s += sg * t / 2.0;
    }
    s
}

/// `cpApply` (bagian hitung): luas & volume tabel dari poligon.
pub fn terapkan(r: &mut Hasil, g: &Poligon, rain: f64, c: f64) {
    for l in 0..r.c.len() {
        let a = luas(g, l as i32).max(0.0);
        r.c[l].area = a;
        r.c[l].vol = a * rain / 1000.0 * c;
    }
}

/// `cpDel` (dengan penyatuan arc): titik tengah arc dibuang; titik sambungan dua arc dibuang dengan menyatukan keduanya.
/// `false` = titik simpul tiga catchment atau poligon akan runtuh.
pub fn hapus_titik(g: &mut Poligon, vi: usize) -> bool {
    for a in g.a.iter_mut() {
        let n = a.v.len();
        let Some(k) = a.v.iter().position(|&v| v == vi).filter(|&k| k > 0 && k + 1 < n) else { continue };
        if n <= if a.v[0] == a.v[n - 1] { 4 } else { 2 } {
            return false;
        }
        a.v.remove(k);
        return true;
    }
    let mut e: Vec<(usize, bool)> = Vec::new();
    for (i, a) in g.a.iter().enumerate() {
        if a.v[0] == vi {
            e.push((i, false));
        }
        if a.v[a.v.len() - 1] == vi {
            e.push((i, true));
        }
    }
    let &[(i, ujung_i), (j, ujung_j)] = &e[..] else { return false };
    if i == j {
        let a = &mut g.a[i];
        if a.v.len() < 5 {
            return false;
        }
        // cincin diputar satu langkah: titik itu menjadi titik tengah
        a.v.remove(0);
        a.v.push(a.v[0]);
        return hapus_titik(g, vi);
    }
    let balik = |a: &mut Arc| {
        a.v.reverse();
        std::mem::swap(&mut a.l, &mut a.r);
    };
    if !ujung_i {
        balik(&mut g.a[i]);
    }
    if ujung_j {
        balik(&mut g.a[j]);
    }
    if g.a[i].l != g.a[j].l || g.a[i].r != g.a[j].r {
        return false;
    }
    let b = g.a[j].v.split_off(1);
    g.a[i].v.extend(b);
    g.a.remove(j);
    // titik sambungan kini titik tengah arc gabungan (HTML berhenti di sini: titiknya baru hilang pada hapus kedua)
    hapus_titik(g, vi)
}

/// `cpIns`: titik baru pada ruas `k` arc `a` di posisi `t` (0,05–0,95)
pub fn sisip_titik(g: &mut Poligon, a: usize, k: usize, t: f64) {
    let t = t.clamp(0.05, 0.95);
    let (p, q) = (g.v[g.a[a].v[k]], g.v[g.a[a].v[k + 1]]);
    g.v.push([p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t]);
    let n = g.v.len() - 1;
    g.a[a].v.insert(k + 1, n);
}

/// titik yang dipakai batas catchment (bukan batas luar–luar)
pub fn titik_batas(g: &Poligon) -> Vec<usize> {
    let mut u = vec![false; g.v.len()];
    g.a.iter().filter(|a| a.l >= 0 || a.r >= 0).flat_map(|a| &a.v).for_each(|&v| u[v] = true);
    (0..u.len()).filter(|&i| u[i]).collect()
}

/// label sel (−1 = luar) menurut poligon: warna 3D mengikuti poligon yang diedit (`cpRaster`)
pub fn label_sel(r: &Hasil, g: &Poligon) -> Vec<i32> {
    let mut lb = vec![-1; r.nx * r.ny];
    for l in 0..r.c.len() as i32 {
        let ring = cincin(g, l);
        for j in 0..r.ny {
            let y = r.y1 - (j as f64 + 0.5) * r.cell;
            let mut x: Vec<f64> = Vec::new();
            for q in &ring {
                for k in 0..q.len() {
                    let (a, b) = (g.v[q[k]], g.v[q[(k + 1) % q.len()]]);
                    if (a[1] > y) != (b[1] > y) {
                        x.push((b[0] - a[0]) * (y - a[1]) / (b[1] - a[1]) + a[0]);
                    }
                }
            }
            x.sort_by(f64::total_cmp);
            for w in x.chunks_exact(2) {
                let i = |v: f64| ((v - r.x0) / r.cell - 0.5).ceil().clamp(0.0, r.nx as f64) as usize;
                for c in i(w[0])..i(w[1]) {
                    lb[j * r.nx + c] = l;
                }
            }
        }
    }
    lb
}

/// `cpZ`: titik di tepi data tanpa elevasi mengambil sel terdekat di dalam.
pub fn z_titik(r: &Hasil, fz: &dyn Fn(f64, f64) -> f64, p: [f64; 2]) -> f64 {
    let z = fz(p[0], p[1]);
    if !z.is_nan() {
        return z;
    }
    const CTD: [(f64, f64); 8] = [(1., 0.), (1., 1.), (0., 1.), (-1., 1.), (-1., 0.), (-1., -1.), (0., -1.), (1., -1.)];
    for m in [0.6, 1.2, 2.5, 5.0] {
        for d in CTD {
            let z = fz(p[0] + d.0 * r.cell * m, p[1] + d.1 * r.cell * m);
            if !z.is_nan() {
                return z;
            }
        }
    }
    r.c.first().map(|c| c.zlo).unwrap_or(0.0)
}

/// `cpLayer`
pub fn layer(nm: &str) -> String {
    let base = match nm.find('(') {
        Some(k) => &nm[..k],
        None => nm,
    };
    let s = format!("CATCH_{}", base.trim()).to_uppercase();
    let mut o = String::new();
    let mut gap = false;
    for ch in s.chars() {
        if ch.is_ascii_uppercase() || ch.is_ascii_digit() {
            if gap {
                o.push('_');
            }
            gap = false;
            o.push(ch);
        } else {
            gap = true;
        }
    }
    if gap && o.is_empty() {
        o.push('_');
    }
    o
}

/// `cpDxf`
pub fn dxf(r: &Hasil, g: &Poligon, fz: &dyn Fn(f64, f64) -> f64) -> String {
    let mut d = crate::ekspor_pit::dxf_head();
    let pl = |d: &mut String, ly: &str, p: &[[f64; 3]], cl: bool| {
        d.push_str(&format!("0\nPOLYLINE\n8\n{ly}\n66\n1\n70\n{}\n10\n0\n20\n0\n30\n0\n", if cl { 9 } else { 8 }));
        for q in p {
            d.push_str(&format!("0\nVERTEX\n8\n{ly}\n10\n{}\n20\n{}\n30\n{}\n70\n32\n", to_fixed(q[0], 3), to_fixed(q[1], 3), to_fixed(q[2], 3)));
        }
        d.push_str(&format!("0\nSEQEND\n8\n{ly}\n"));
    };
    for (l, c) in r.c.iter().enumerate() {
        for ring in cincin(g, l as i32) {
            let p: Vec<[f64; 3]> = ring.iter().map(|&vi| [g.v[vi][0], g.v[vi][1], z_titik(r, fz, g.v[vi])]).collect();
            pl(&mut d, &layer(&c.nm), &p, true);
        }
    }
    for ln in &r.lines {
        pl(&mut d, "ALUR_AIR", &ln.p, false);
    }
    for c in &r.c {
        d.push_str(&format!("0\nPOINT\n8\nTITIK_KELUARAN\n10\n{}\n20\n{}\n30\n{}\n", to_fixed(c.xy[0], 3), to_fixed(c.xy[1], 3), to_fixed(c.xy[2], 3)));
    }
    d + "0\nENDSEC\n0\nEOF\n"
}

/// `cpStr`: `kepala` = baris pertama (nama proyek, tanggal en-GB, …).
pub fn str_surpac(r: &Hasil, g: &Poligon, fz: &dyn Fn(f64, f64) -> f64, nama: &str, tanggal: &str) -> String {
    let mut l = vec![format!("{nama},{tanggal},catchment area,ssi_styles:survey.ssi"), "0, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000".to_string()];
    for (k, c) in r.c.iter().enumerate() {
        for ring in cincin(g, k as i32) {
            for &vi in ring.iter().chain(std::iter::once(&ring[0])) {
                let p = g.v[vi];
                l.push(format!(
                    "{}, {}, {}, {}, {}, {} ha",
                    k + 1,
                    to_fixed(p[1], 3),
                    to_fixed(p[0], 3),
                    to_fixed(z_titik(r, fz, p), 3),
                    c.nm.replace(',', " "),
                    to_fixed(c.area / 1e4, 2)
                ));
            }
            l.push("0, 0.000, 0.000, 0.000,".into());
        }
    }
    for ln in &r.lines {
        for p in &ln.p {
            l.push(format!("900, {}, {}, {}, alur air", to_fixed(p[1], 3), to_fixed(p[0], 3), to_fixed(p[2], 3)));
        }
        l.push("0, 0.000, 0.000, 0.000,".into());
    }
    l.push("0, 0.000, 0.000, 0.000, END".into());
    l.join("\r\n") + "\r\n"
}

/// titik di dalam cincin catchment `l` (`cpIn`, genap-ganjil)
fn di_dalam(g: &Poligon, r: &[Vec<usize>], p: [f64; 2]) -> bool {
    let mut c = false;
    for ring in r {
        let mut j = ring.len().wrapping_sub(1);
        for k in 0..ring.len() {
            let (a, b) = (g.v[ring[k]], g.v[ring[j]]);
            if (a[1] > p[1]) != (b[1] > p[1]) && p[0] < (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1]) + a[0] {
                c = !c;
            }
            j = k;
        }
    }
    c
}
/// letak label catchment `l` (`cpLabPos`): titik berat poligon bila di dalam, selain itu titik keluarannya
pub fn titik_label(g: &Poligon, l: usize, xy: [f64; 3]) -> [f64; 2] {
    let r = cincin(g, l as i32);
    let (mut a, mut cx, mut cy) = (0.0, 0.0, 0.0);
    for ring in &r {
        let (mut s, mut x, mut y) = (0.0, 0.0, 0.0);
        for k in 0..ring.len() {
            let (p, q) = (g.v[ring[k]], g.v[ring[(k + 1) % ring.len()]]);
            let f = p[0] * q[1] - q[0] * p[1];
            s += f;
            x += (p[0] + q[0]) * f;
            y += (p[1] + q[1]) * f;
        }
        if f64::abs(s) >= 1e-9 {
            a += s / 2.0;
            cx += x / 6.0;
            cy += y / 6.0;
        }
    }
    let p = [cx / a, cy / a];
    if a.abs() >= 1e-9 && di_dalam(g, &r, p) { p } else { [xy[0], xy[1]] }
}
