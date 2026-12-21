//! Trim Topografi (a22, Pit Studio HTML 0.1.39): potong garis topografi dengan poligon (buang di dalam / di luar), TIN baru
//! tanpa segitiga di zona yang dibuang, ekspor .str / .dxf garis / .dxf permukaan. `trSplit` (a20) ikut di sini.
use crate::permukaan_pit::in_foot;
use crate::tin_pit::{self, TinPit};

type P3 = [f64; 3];

/// a20 `trSplit(P,R,keepIn)`: pecah polyline P oleh poligon R; simpan bagian di dalam (`keep_in`) atau di luar.
pub fn tr_split(p: &[P3], r: &[[f64; 2]], keep_in: bool) -> Vec<Vec<P3>> {
    let ring = vec![r.to_vec()];
    let in_p = |x: f64, y: f64| in_foot(&ring, x, y);
    let seg_x = |a: &P3, b: &P3| -> Vec<f64> {
        let mut o = Vec::new();
        for i in 0..r.len() {
            let (c, d) = (r[i], r[(i + 1) % r.len()]);
            let (r0, r1, q0, q1) = (b[0] - a[0], b[1] - a[1], d[0] - c[0], d[1] - c[1]);
            let den = r0 * q1 - r1 * q0;
            if den.abs() < 1e-12 {
                continue;
            }
            let t = ((c[0] - a[0]) * q1 - (c[1] - a[1]) * q0) / den;
            let u = ((c[0] - a[0]) * r1 - (c[1] - a[1]) * r0) / den;
            if t > 1e-9 && t < 1.0 - 1e-9 && (0.0..=1.0).contains(&u) {
                o.push(t);
            }
        }
        o.sort_by(|x, y| x.partial_cmp(y).unwrap_or(std::cmp::Ordering::Equal));
        o
    };
    let mut out = Vec::new();
    let mut cur: Vec<P3> = Vec::new();
    for i in 0..p.len().saturating_sub(1) {
        let (a, b) = (p[i], p[i + 1]);
        let mut ts = vec![0.0];
        ts.extend(seg_x(&a, &b));
        ts.push(1.0);
        for k in 0..ts.len() - 1 {
            let (t0, t1) = (ts[k], ts[k + 1]);
            let m = (t0 + t1) / 2.0;
            let mp = [a[0] + (b[0] - a[0]) * m, a[1] + (b[1] - a[1]) * m];
            let at = |t: f64| [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t];
            if in_p(mp[0], mp[1]) == keep_in {
                if cur.is_empty() {
                    cur.push(at(t0));
                }
                cur.push(at(t1));
            } else if !cur.is_empty() {
                if cur.len() > 1 {
                    out.push(std::mem::take(&mut cur));
                }
                cur.clear();
            }
        }
    }
    if cur.len() > 1 {
        out.push(cur);
    }
    out
}

fn hyp(a: f64, b: f64) -> f64 {
    crate::tin::js_hypot(a, b)
}

/// `ttSplitL(L,ring,keepIn)`: semua garis topografi; cincin tertutup yang terpotong disambung kembali di titik awalnya.
pub fn split_l(l: &[Vec<P3>], ring: &[[f64; 2]], keep_in: bool) -> Vec<Vec<P3>> {
    let rr = vec![ring.to_vec()];
    let mut out = Vec::new();
    for s in l {
        if s.len() < 2 {
            if s.len() == 1 && in_foot(&rr, s[0][0], s[0][1]) == keep_in {
                out.push(s.clone());
            }
            continue;
        }
        let (f, e) = (s[0], s[s.len() - 1]);
        let closed = s.len() > 3 && hyp(f[0] - e[0], f[1] - e[1]) < 1e-6;
        let mut pcs = tr_split(s, ring, keep_in);
        if closed && pcs.len() > 1 {
            let (a0, bl) = (pcs[0][0], *pcs[pcs.len() - 1].last().unwrap());
            if hyp(a0[0] - bl[0], a0[1] - bl[1]) < 1e-6 {
                let b = pcs.pop().unwrap();
                let mut nb = b;
                nb.extend_from_slice(&pcs[0][1..]);
                pcs[0] = nb;
            }
        }
        for p in pcs {
            if p.len() > 1 {
                out.push(p);
            }
        }
    }
    out
}

/// Hasil `ttApply`
pub struct HasilTrim {
    pub l: Vec<Vec<P3>>,
    pub tin: TinPit,
}

/// `ttApply`: `keep_in` = buang bagian di LUAR batas (simpan yang di dalam). `o` = titik asal project.
pub fn terapkan(l: &[Vec<P3>], ring: &[[f64; 2]], keep_in: bool, o: [f64; 3]) -> Result<HasilTrim, String> {
    if ring.len() < 3 {
        return Err("Tentukan batas trim dulu (langkah 2).".into());
    }
    let ls = split_l(l, ring, keep_in);
    if ls.is_empty() {
        return Err("Tidak ada garis topografi yang tersisa — periksa batas / pilihan dalam-luar.".into());
    }
    let mut tin = tin_pit::tin_from(&ls, 0.0, false, o)?;
    let rr = vec![ring.to_vec()];
    let mut t = Vec::new();
    for c in tin.t.chunks(3) {
        let (a, b, d) = (c[0] as usize, c[1] as usize, c[2] as usize);
        let cx = (tin.x[a] + tin.x[b] + tin.x[d]) / 3.0;
        let cy = (tin.y[a] + tin.y[b] + tin.y[d]) / 3.0;
        if in_foot(&rr, cx, cy) == keep_in {
            t.extend_from_slice(c);
        }
    }
    if t.is_empty() {
        return Err("Permukaan hasil trim kosong.".into());
    }
    let (mut z0, mut z1) = (1e18f64, -1e18f64);
    for &k in &t {
        z0 = z0.min(tin.z[k as usize]);
        z1 = z1.max(tin.z[k as usize]);
    }
    tin.t = t;
    tin.z0 = z0;
    tin.z1 = z1;
    Ok(HasilTrim { l: ls, tin })
}

fn f3(v: f64) -> String {
    crate::js::to_fixed(v, 3)
}

/// `ttExport('str')`: `tgl` = toLocaleDateString('en-GB')
pub fn teks_str(nama: &str, tgl: &str, l: &[Vec<P3>]) -> String {
    let mut o = vec![format!("{},{},,ssi_styles:survey.ssi", nama, tgl), "0, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000".to_string()];
    for s in l {
        for p in s {
            o.push(format!("1, {}, {}, {}, TOPO", f3(p[1]), f3(p[0]), f3(p[2])));
        }
        o.push("0, 0.000, 0.000, 0.000,".into());
    }
    o.push("0, 0.000, 0.000, 0.000, END".into());
    o.join("\r\n") + "\r\n"
}

/// `ttExport('dxf')`: polyline 3D per garis (layer TOPO_TRIM); `kepala` = dxfHead()
pub fn teks_dxf(kepala: &str, l: &[Vec<P3>]) -> String {
    let mut d = String::from(kepala);
    for s in l {
        d += "0\nPOLYLINE\n8\nTOPO_TRIM\n66\n1\n70\n8\n10\n0\n20\n0\n30\n0\n";
        for p in s {
            d += &format!("0\nVERTEX\n8\nTOPO_TRIM\n10\n{}\n20\n{}\n30\n{}\n70\n32\n", f3(p[0]), f3(p[1]), f3(p[2]));
        }
        d += "0\nSEQEND\n8\nTOPO_TRIM\n";
    }
    d + "0\nENDSEC\n0\nEOF\n"
}

/// `ttExport('face')`: 3DFACE per segitiga (layer TOPO_TRIM_PERMUKAAN)
pub fn teks_dxf_permukaan(kepala: &str, tin: &TinPit) -> String {
    let mut d = String::from(kepala);
    for c in tin.t.chunks(3) {
        let (a, b, e) = (c[0] as usize, c[1] as usize, c[2] as usize);
        let v = |k: usize| (f3(tin.x[k]), f3(tin.y[k]), f3(tin.z[k]));
        let (xa, ya, za) = v(a);
        let (xb, yb, zb) = v(b);
        let (xc, yc, zc) = v(e);
        d += &format!("0\n3DFACE\n8\nTOPO_TRIM_PERMUKAAN\n10\n{xa}\n20\n{ya}\n30\n{za}\n11\n{xb}\n21\n{yb}\n31\n{zb}\n12\n{xc}\n22\n{yc}\n32\n{zc}\n13\n{xc}\n23\n{yc}\n33\n{zc}\n");
    }
    d + "0\nENDSEC\n0\nEOF\n"
}
