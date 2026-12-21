//! Ekspor pit shell (tahap 13) — port `pshKontur` + `pshEkspor` (a99c_pitshell.js, Pit Studio HTML 0.1.39):
//! permukaan shell sebagai titik STR + DTM (Delaunay, sisi > 1,44 B dibuang) dan outline crest / lantai.
use crate::js::to_fixed;
use crate::pitshell::{permukaan_shell, Kisi};
use std::collections::HashMap;

type P2 = [f64; 2];

/// `pshKontur(M,g)`: kontur 0,5 masker kolom (marching squares; titik di tengah antar-pusat kolom).
pub fn kontur(m: &[bool], g: &Kisi) -> Vec<Vec<P2>> {
    let (nx, ny, b) = (g.nx as i64, g.ny as i64, g.b);
    let x = |i: f64| g.x0 + (i + 0.5) * b;
    let y = |j: f64| g.y0 + (j + 0.5) * b;
    let v = |i: i64, j: i64| -> u8 { (i >= 0 && j >= 0 && i < nx && j < ny && m[(j * nx + i) as usize]) as u8 };
    let mut seg: Vec<[P2; 2]> = Vec::new();
    for j in -1..ny {
        for i in -1..nx {
            let code = v(i, j) | v(i + 1, j) << 1 | v(i + 1, j + 1) << 2 | v(i, j + 1) << 3;
            if code == 0 || code == 15 {
                continue;
            }
            let (fi, fj) = (i as f64, j as f64);
            let s = [x(fi + 0.5), y(fj)];
            let e = [x(fi + 1.0), y(fj + 0.5)];
            let n = [x(fi + 0.5), y(fj + 1.0)];
            let w = [x(fi), y(fj + 0.5)];
            let t: Vec<[P2; 2]> = match code {
                1 => vec![[w, s]],
                2 => vec![[s, e]],
                3 => vec![[w, e]],
                4 => vec![[e, n]],
                5 => vec![[w, s], [e, n]],
                6 => vec![[s, n]],
                7 => vec![[w, n]],
                8 => vec![[n, w]],
                9 => vec![[n, s]],
                10 => vec![[s, e], [n, w]],
                11 => vec![[n, e]],
                12 => vec![[e, w]],
                13 => vec![[e, s]],
                _ => vec![[s, w]],
            };
            seg.extend(t);
        }
    }
    let key = |p: &P2| format!("{},{}", to_fixed(p[0], 3), to_fixed(p[1], 3));
    let mut nxt: HashMap<String, Vec<usize>> = HashMap::new();
    for (k, t) in seg.iter().enumerate() {
        nxt.entry(key(&t[0])).or_default().push(k);
    }
    let mut used = vec![false; seg.len()];
    let mut out = Vec::new();
    for k in 0..seg.len() {
        if used[k] {
            continue;
        }
        used[k] = true;
        let mut l = vec![seg[k][0], seg[k][1]];
        for _ in 0..seg.len() {
            let n = nxt.get(&key(l.last().unwrap())).and_then(|c| c.iter().copied().find(|&x| !used[x]));
            let Some(n) = n else { break };
            used[n] = true;
            l.push(seg[n][1]);
        }
        if l.len() >= 3 {
            out.push(l);
        }
    }
    out
}

pub struct EksporShell {
    pub nm: String,
    pub str_: String,
    pub dtm: String,
    pub outline: String,
    pub n_pt: usize,
    pub n_tri: usize,
    /// selisih volume relatif (permukaan vs blok tergali)
    pub dv: f64,
    pub crest: usize,
    pub lantai: usize,
}

/// `pshEkspor()`: `nama_pj` = pjName(), `tgl` = "dd-Mon-yy", `rl` / `cells` = kandidat terpilih.
pub fn ekspor(g: &Kisi, rl: f64, cells: &[usize], nama_pj: &str, tgl: &str) -> Result<EksporShell, String> {
    let (nx, ny, b) = (g.nx, g.ny, g.b);
    let (z, tg) = permukaan_shell(g, cells);
    let mut p: Vec<[f64; 3]> = Vec::new();
    for j in 0..ny {
        for i in 0..nx {
            let c = j * nx + i;
            if z[c].is_finite() {
                p.push([g.x0 + (i as f64 + 0.5) * b, g.y0 + (j as f64 + 0.5) * b, z[c]]);
            }
        }
    }
    let co: Vec<f64> = p.iter().flat_map(|q| [q[0], q[1]]).collect();
    let mut t: Vec<[usize; 3]> = Vec::new();
    if let Some(dl) = crate::tin::delaunay(&co) {
        let mx = 1.44 * b;
        let e = |u: usize, w: usize| crate::tin::js_hypot(p[u][0] - p[w][0], p[u][1] - p[w][1]);
        for k in (0..dl.triangles.len()).step_by(3) {
            let (a, bb, c) = (dl.triangles[k] as usize, dl.triangles[k + 1] as usize, dl.triangles[k + 2] as usize);
            if e(a, bb).max(e(bb, c)).max(e(c, a)) < mx {
                t.push([a, bb, c]);
            }
        }
    }
    let mut vs = 0.0;
    for c in 0..nx * ny {
        if tg[c] {
            let q = if g.pit[c].is_finite() { g.pit[c] } else { g.topo[c] };
            vs += (q - z[c]) * b * b;
        }
    }
    let vb = cells.len() as f64 * b * b * b;
    let dv = (vs - vb).abs() / vb.max(1e-9);
    let nm = format!("{}_shell_RL{}", nama_pj, (rl + 0.5).floor());
    let f3 = |v: f64| to_fixed(v, 3);
    let hd = |n: &str, k: &str| vec![format!("{},{},,{}", n, tgl, k), "0, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000".to_string()];
    let mut s = hd(&nm, "hasil optimasi pit shell - bukan desain pit");
    for q in &p {
        s.push(format!("1, {}, {}, {},", f3(q[1]), f3(q[0]), f3(q[2])));
    }
    s.push("0, 0.000, 0.000, 0.000,".into());
    s.push("0, 0.000, 0.000, 0.000, END".into());
    let mut d = vec![format!("{}.str,", nm), "0, 0.000, 0.000, 0.000, END".into(), "OBJECT, 1, ".into(), "TRISOLATION, 1, ".into()];
    for (k, q) in t.iter().enumerate() {
        d.push(format!("{}, {}, {}, {}, 0, 0, 0,", k + 1, q[0] + 1, q[1] + 1, q[2] + 1));
    }
    d.push("END".into());
    let (mut za, mut zn) = (0.0, 0usize);
    for v in &z {
        if v.is_finite() {
            za += v;
            zn += 1;
        }
    }
    let zm = if zn > 0 { za / zn as f64 } else { 0.0 };
    let zi = |xx: f64, yy: f64| {
        let fi = (xx - g.x0) / b - 0.5;
        let fj = (yy - g.y0) / b - 0.5;
        let i = (fi.floor()).min(nx as f64 - 2.0).max(0.0);
        let j = (fj.floor()).min(ny as f64 - 2.0).max(0.0);
        let (u, w) = (fi - i, fj - j);
        let (i, j) = (i as usize, j as usize);
        let zz = |a: usize, bb: usize| {
            let v = z[bb * nx + a];
            if v.is_finite() {
                v
            } else {
                zm
            }
        };
        zz(i, j) * (1.0 - u) * (1.0 - w) + zz(i + 1, j) * u * (1.0 - w) + zz(i, j + 1) * (1.0 - u) * w + zz(i + 1, j + 1) * u * w
    };
    let mut o = hd(&format!("{}_outline", nm), "crest = string 1, lantai = string 2");
    let (mut nc, mut nf) = (0, 0);
    for l in kontur(&tg, g) {
        for q in &l {
            o.push(format!("1, {}, {}, {}, crest pushback,", f3(q[1]), f3(q[0]), f3(zi(q[0], q[1]))));
        }
        o.push("0, 0.000, 0.000, 0.000,".into());
        nc += 1;
    }
    let fm: Vec<bool> = (0..nx * ny).map(|c| tg[c] && (z[c] - rl).abs() < 0.1).collect();
    for l in kontur(&fm, g) {
        for q in &l {
            o.push(format!("2, {}, {}, {}, lantai RL {},", f3(q[1]), f3(q[0]), f3(rl), to_fixed(rl, 1)));
        }
        o.push("0, 0.000, 0.000, 0.000,".into());
        nf += 1;
    }
    o.push("0, 0.000, 0.000, 0.000, END".into());
    let j = |v: Vec<String>| v.join("\r\n") + "\r\n";
    Ok(EksporShell { nm, str_: j(s), dtm: j(d), outline: j(o), n_pt: p.len(), n_tri: t.len(), dv, crest: nc, lantai: nf })
}
