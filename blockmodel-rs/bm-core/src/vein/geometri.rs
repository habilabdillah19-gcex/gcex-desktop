//! Geometri Solid Vein cara Surpac (`svein_bm.js`): gabungan poligon, garis luar titik, loft, ear clipping, dan belah cabang.
//! Urutan operasinya sengaja sama dengan HTML supaya segitiganya identik.
use crate::js::to_fixed;
use crate::jsmath::atan2;
use crate::poligon::{P2, dalam};
use crate::tin::{delaunay, js_hypot as hypot, js_hypot3};
use indexmap::IndexMap;
use std::collections::{BTreeMap, HashMap, HashSet};

pub type P3 = [f64; 3];
pub type Tri = [usize; 3];

/// `clean`: titik kembar berurutan dan titik penutup dibuang
pub fn bersih(p: &[P2]) -> Vec<P2> {
    let mut o: Vec<P2> = vec![];
    for q in p {
        if o.last().is_none_or(|l| hypot(l[0] - q[0], l[1] - q[1]) > 1e-4) {
            o.push(*q);
        }
    }
    if o.len() > 2 && hypot(o[0][0] - o[o.len() - 1][0], o[0][1] - o[o.len() - 1][1]) < 1e-4 {
        o.pop();
    }
    o
}
/// `sArea`: NEGATIF untuk urutan berlawanan jarum jam
pub fn luas_tanda(p: &[P2]) -> f64 {
    let n = p.len();
    (0..n).fold(0.0, |a, i| {
        let j = (i + n - 1) % n;
        a + (p[j][0] + p[i][0]) * (p[j][1] - p[i][1])
    }) / 2.0
}
fn balik(p: &[P2]) -> Vec<P2> {
    p.iter().rev().copied().collect()
}
pub fn ccw(p: Vec<P2>) -> Vec<P2> {
    if luas_tanda(&p) > 0.0 { balik(&p) } else { p }
}
pub fn pusat(p: &[P2]) -> P2 {
    let s = p.iter().fold([0.0, 0.0], |s, q| [s[0] + q[0], s[1] + q[1]]);
    s.map(|v| v / p.len() as f64)
}
fn silang_ruas(a: P2, b: P2, c: P2, d: P2) -> bool {
    let (r, s) = ([b[0] - a[0], b[1] - a[1]], [d[0] - c[0], d[1] - c[1]]);
    let den = r[0] * s[1] - r[1] * s[0];
    if den.abs() < 1e-12 {
        return false;
    }
    let q = [c[0] - a[0], c[1] - a[1]];
    let (t, u) = ((q[0] * s[1] - q[1] * s[0]) / den, (q[0] * r[1] - q[1] * r[0]) / den);
    let di = |v: f64| v > 1e-9 && v < 1.0 - 1e-9;
    di(t) && di(u)
}
/// Poligon tidak memotong dirinya sendiri
pub fn sederhana(p: &[P2]) -> bool {
    let n = p.len();
    !(0..n).any(|i| (i + 2..n).any(|j| !(i == 0 && j == n - 1) && silang_ruas(p[i], p[(i + 1) % n], p[j], p[(j + 1) % n])))
}
pub fn jarak_ruas(p: P2, a: P2, b: P2) -> f64 {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let l = dx * dx + dy * dy;
    let t = if l > 0.0 { (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / l).min(1.0).max(0.0) } else { 0.0 };
    hypot(p[0] - a[0] - t * dx, p[1] - a[1] - t * dy)
}
/// `dPoly`: jarak datar dua poligon, 0 bila bersinggungan atau bertumpuk
pub fn jarak(a: &[P2], b: &[P2]) -> f64 {
    if a.iter().any(|q| dalam(b, q[0], q[1])) || b.iter().any(|q| dalam(a, q[0], q[1])) {
        return 0.0;
    }
    let mut best = 1e18f64;
    for (i, &p) in a.iter().enumerate() {
        let p2 = a[(i + 1) % a.len()];
        for (j, &q) in b.iter().enumerate() {
            let q2 = b[(j + 1) % b.len()];
            if silang_ruas(p, p2, q, q2) {
                return 0.0;
            }
            best = best.min(jarak_ruas(p, q, q2)).min(jarak_ruas(q, p, p2));
        }
    }
    best
}
fn sepatu(p: &[P2]) -> f64 {
    (0..p.len()).fold(0.0, |a, i| {
        let (q, r) = (p[i], p[(i + 1) % p.len()]);
        a + (q[0] * r[1] - r[0] * q[1])
    }) / 2.0
}
/// `polyUnion`: loop terluar gabungan dua poligon; `None` = rangkaiannya tidak menutup
pub fn gabung(a0: &[P2], b0: &[P2]) -> Option<Vec<P2>> {
    let arah = |p: &[P2]| if sepatu(p) < 0.0 { balik(p) } else { p.to_vec() };
    let (a, b) = (arah(a0), arah(b0));
    let potong = |pa: &[P2], pb: &[P2]| {
        let mut out = vec![];
        for (i, &a) in pa.iter().enumerate() {
            let b = pa[(i + 1) % pa.len()];
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let l2 = dx * dx + dy * dy;
            if l2 < 1e-12 {
                continue;
            }
            let mut ts = vec![0.0, 1.0];
            for (j, &c) in pb.iter().enumerate() {
                let d = pb[(j + 1) % pb.len()];
                if jarak_ruas(c, a, b) <= 1e-6 {
                    ts.push(((c[0] - a[0]) * dx + (c[1] - a[1]) * dy) / l2);
                }
                let (ex, ey) = (d[0] - c[0], d[1] - c[1]);
                let den = dx * ey - dy * ex;
                if den.abs() > 1e-12 {
                    let (t, u) = (((c[0] - a[0]) * ey - (c[1] - a[1]) * ex) / den, ((c[0] - a[0]) * dy - (c[1] - a[1]) * dx) / den);
                    if t > 1e-9 && t < 1.0 - 1e-9 && u > -1e-9 && u < 1.0 + 1e-9 {
                        ts.push(t);
                    }
                }
            }
            ts.retain(|t| (0.0..=1.0).contains(t));
            ts.sort_by(f64::total_cmp);
            out.extend(ts.windows(2).filter(|w| w[1] - w[0] >= 1e-9).map(|w| [[a[0] + dx * w[0], a[1] + dy * w[0]], [a[0] + dx * w[1], a[1] + dy * w[1]]]));
        }
        out
    };
    // letak titik tengah potongan terhadap poligon lawan: 1 dalam, 0 luar, 2 di sisi searah, -2 di sisi berlawanan
    let letak = |s: &[P2; 2], p: &[P2]| {
        let m = [(s[0][0] + s[1][0]) / 2.0, (s[0][1] + s[1][1]) / 2.0];
        let (dx, dy) = (s[1][0] - s[0][0], s[1][1] - s[0][1]);
        for (j, &c) in p.iter().enumerate() {
            let d = p[(j + 1) % p.len()];
            if jarak_ruas(m, c, d) <= 1e-5 {
                return if dx * (d[0] - c[0]) + dy * (d[1] - c[1]) >= 0.0 { 2 } else { -2 };
            }
        }
        i32::from(dalam(p, m[0], m[1]))
    };
    let mut s: Vec<[P2; 2]> = potong(&a, &b).into_iter().filter(|s| matches!(letak(s, &b), 0 | 2)).collect();
    s.extend(potong(&b, &a).into_iter().filter(|s| letak(s, &a) == 0));
    if s.len() < 3 {
        return None;
    }
    let kunci = |q: P2| to_fixed(q[0], 4) + "," + &to_fixed(q[1], 4);
    let mut out: HashMap<String, Vec<usize>> = HashMap::new();
    s.iter().enumerate().for_each(|(i, g)| out.entry(kunci(g[0])).or_default().push(i));
    let mut pakai = vec![false; s.len()];
    let mut loops: Vec<Vec<P2>> = vec![];
    for awal in 0..s.len() {
        let (mut lp, k0, mut cur) = (vec![], kunci(s[awal][0]), awal);
        while !pakai[cur] {
            pakai[cur] = true;
            lp.push(s[cur][0]);
            let kn = kunci(s[cur][1]);
            if kn == k0 {
                loops.push(std::mem::take(&mut lp));
                break;
            }
            let o: Vec<usize> = out.get(&kn).into_iter().flatten().copied().filter(|&x| !pakai[x]).collect();
            let g = s[cur];
            let (bx, by) = (g[1][0] - g[0][0], g[1][1] - g[0][1]);
            cur = match o[..] {
                [] => break,
                [x] => x,
                _ => {
                    let (mut best, mut ba) = (o[0], 9.0);
                    for x in o {
                        let (cx, cy) = (s[x][1][0] - s[x][0][0], s[x][1][1] - s[x][0][1]);
                        let an = atan2(bx * cy - by * cx, bx * cx + by * cy);
                        if an < ba {
                            (ba, best) = (an, x);
                        }
                    }
                    best
                }
            };
        }
    }
    loops.sort_by(|x, y| sepatu(y).abs().total_cmp(&sepatu(x).abs()));
    let u = bersih(loops.first()?);
    (u.len() >= 3 && sepatu(&u).abs() + 1e-6 >= sepatu(&a).abs().max(sepatu(&b).abs())).then_some(u)
}
/// `outline`: garis luar gugus titik (alpha shape), segitiga bersisi > `l` dibuang
pub fn garis_luar(q: &[P2], l: f64) -> Vec<Vec<P2>> {
    let mut ada = HashSet::new();
    let p: Vec<P2> = q.iter().copied().filter(|q| ada.insert((to_fixed(q[0], 2), to_fixed(q[1], 2)))).collect();
    if p.len() < 3 {
        return vec![];
    }
    let Some(d) = delaunay(&p.concat()) else { return vec![] };
    let d2 = |a: usize, b: usize| (p[a][0] - p[b][0]).powi(2) + (p[a][1] - p[b][1]).powi(2);
    let l2 = l * l;
    let mut sisi: IndexMap<(usize, usize), ()> = IndexMap::new();
    for t in d.triangles.as_chunks::<3>().0 {
        let [a, mut b, mut c] = t.map(|x| x as usize);
        if d2(a, b) > l2 || d2(b, c) > l2 || d2(c, a) > l2 {
            continue;
        }
        let cr = (p[b][0] - p[a][0]) * (p[c][1] - p[a][1]) - (p[b][1] - p[a][1]) * (p[c][0] - p[a][0]);
        if cr.abs() < 1e-9 {
            continue;
        }
        if cr < 0.0 {
            (b, c) = (c, b);
        }
        for e in [(a, b), (b, c), (c, a)] {
            if sisi.shift_remove(&(e.1, e.0)).is_none() {
                sisi.insert(e, ());
            }
        }
    }
    // sisi batas berarah (segitiga di kiri) dirangkai; di titik jepit dipilih belokan paling kiri
    let mut out: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    sisi.keys().for_each(|e| out.entry(e.0).or_default().push(e.1));
    let mut loops = vec![];
    for st in out.keys().copied().collect::<Vec<_>>() {
        while let Some(mut nx) = out.get_mut(&st).and_then(Vec::pop) {
            let (mut lp, mut prev, mut utuh) = (vec![st], st, true);
            while nx != st {
                lp.push(nx);
                let Some(o) = out.get_mut(&nx).filter(|o| !o.is_empty()) else {
                    utuh = false;
                    break;
                };
                let mut pick = 0;
                if o.len() > 1 {
                    let (bx, by) = (p[nx][0] - p[prev][0], p[nx][1] - p[prev][1]);
                    let mut ba = -9.0;
                    for (ix, &c) in o.iter().enumerate() {
                        let (cx, cy) = (p[c][0] - p[nx][0], p[c][1] - p[nx][1]);
                        let an = atan2(bx * cy - by * cx, bx * cx + by * cy);
                        if an > ba {
                            (ba, pick) = (an, ix);
                        }
                    }
                }
                prev = nx;
                nx = o.remove(pick);
            }
            if utuh && lp.len() >= 3 {
                loops.push(lp.into_iter().map(|i| p[i]).collect::<Vec<_>>());
            }
        }
    }
    // lubang dan serpihan < 1 m² dibuang
    loops.retain(|l| -luas_tanda(l) > 1.0);
    loops
}

// ---------------------------------------------------------------- segitiga
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Cara {
    /// luas permukaan minimum
    Min,
    /// equi-angular
    Equi,
    /// proporsional keliling
    Prop,
}
fn keliling(v: &[P3], r: &[usize]) -> (Vec<f64>, f64) {
    let (mut s, mut l) = (vec![0.0], 0.0);
    for i in 0..r.len() {
        let (a, b) = (v[r[i]], v[r[(i + 1) % r.len()]]);
        l += hypot(b[0] - a[0], b[1] - a[1]);
        s.push(l);
    }
    (s, if l == 0.0 { 1.0 } else { l })
}
/// `loft`: dua ring disambung tanpa resample (dynamic programming), normal ke luar
pub fn loft(v: &[P3], a: &[usize], b: &[usize], cara: Cara) -> Vec<Tri> {
    let (m, n) = (a.len(), b.len());
    let ((sa, la), (sb, lb)) = (keliling(v, a), keliling(v, b));
    let biaya = |p: usize, q: usize, r: usize, ia: usize, jb: usize| {
        let (p, q, r) = (v[p], v[q], v[r]);
        let (ux, uy, uz) = (q[0] - p[0], q[1] - p[1], q[2] - p[2]);
        let (vx, vy, vz) = (r[0] - p[0], r[1] - p[1], r[2] - p[2]);
        let (cx, cy, cz) = (uy * vz - uz * vy, uz * vx - ux * vz, ux * vy - uy * vx);
        let ar = (cx * cx + cy * cy + cz * cz).sqrt() / 2.0;
        match cara {
            Cara::Min => ar,
            Cara::Equi => {
                let d = [q[0] - r[0], q[1] - r[1], q[2] - r[2]];
                ar + (d[0] * d[0] + d[1] * d[1] + d[2] * d[2])
            }
            Cara::Prop => {
                let dp = (sa[ia] / la - sb[jb] / lb).abs();
                let dp = dp.min(1.0 - dp);
                ar + dp * dp * (la + lb) * (la + lb) * 0.25
            }
        }
    };
    let w = n + 1;
    let jalan = |j0: usize, c: &mut Vec<f64>, f: &mut Vec<u8>| {
        for i in 0..=m {
            for j in 0..=n {
                if i == 0 && j == 0 {
                    c[0] = 0.0;
                    continue;
                }
                let (p, q) = (a[i % m], b[(j0 + j) % n]);
                let (mut best, mut fr) = (f64::INFINITY, 0);
                if i > 0 {
                    let c1 = c[(i - 1) * w + j] + biaya(a[(i - 1) % m], q, p, (i - 1) % m, (j0 + j) % n);
                    if c1 < best {
                        (best, fr) = (c1, 1);
                    }
                }
                if j > 0 {
                    let c2 = c[i * w + j - 1] + biaya(p, b[(j0 + j - 1) % n], q, i % m, (j0 + j - 1) % n);
                    if c2 < best {
                        (best, fr) = (c2, 2);
                    }
                }
                c[i * w + j] = best;
                f[i * w + j] = fr;
            }
        }
        c[m * w + n]
    };
    let (mut c, mut f) = (vec![0.0; (m + 1) * w], vec![0u8; (m + 1) * w]);
    // titik awal: semua dicoba (12 terdekat bila besar), yang biayanya terkecil dipakai
    let mut calon: Vec<(usize, f64)> = (0..n).map(|j| (j, hypot(v[a[0]][0] - v[b[j]][0], v[a[0]][1] - v[b[j]][1]))).collect();
    calon.sort_by(|x, y| x.1.total_cmp(&y.1));
    if m as f64 * n as f64 * n as f64 > 3e7 {
        calon.truncate(12);
    }
    let (mut bj, mut bc) = (calon[0].0, f64::INFINITY);
    for (j, _) in calon {
        let q = jalan(j, &mut c, &mut f);
        if q < bc {
            (bc, bj) = (q, j);
        }
    }
    jalan(bj, &mut c, &mut f);
    let (mut t, mut i, mut j) = (vec![], m, n);
    while i > 0 || j > 0 {
        if f[i * w + j] == 1 {
            t.push([a[(i - 1) % m], b[(bj + j) % n], a[i % m]]);
            i -= 1;
        } else {
            // biaya tak hingga (koordinat rusak) tidak mencatat arah
            if j == 0 {
                break;
            }
            t.push([a[i % m], b[(bj + j - 1) % n], b[(bj + j) % n]]);
            j -= 1;
        }
    }
    t
}
fn silang(v: &[P3], a: usize, b: usize, c: usize) -> f64 {
    (v[b][0] - v[a][0]) * (v[c][1] - v[a][1]) - (v[b][1] - v[a][1]) * (v[c][0] - v[a][0])
}
/// `ears`: tutup poligon datar; titik segaris disisipkan belakangan supaya tidak menjadi segitiga nol
pub fn telinga(v: &[P3], r: &[usize]) -> Vec<Tri> {
    let n = r.len();
    let atau1 = |l: f64| if l == 0.0 { 1.0 } else { l };
    let (mut simpan, mut lepas) = (vec![], vec![]);
    for i in 0..n {
        let (a, b, c) = (r[(i + n - 1) % n], r[i], r[(i + 1) % n]);
        let l = atau1(hypot(v[c][0] - v[a][0], v[c][1] - v[a][1]));
        let segaris = silang(v, a, b, c).abs() / l < 1e-7 && (v[b][0] - v[a][0]) * (v[c][0] - v[b][0]) + (v[b][1] - v[a][1]) * (v[c][1] - v[b][1]) > 0.0;
        if segaris { lepas.push(b) } else { simpan.push(b) }
    }
    if simpan.len() < 3 || lepas.is_empty() {
        return telinga0(v, r);
    }
    let mut t = telinga0(v, &simpan);
    'lepas: for q in lepas {
        for k in 0..t.len() {
            for e in 0..3 {
                let (p, s, w) = (t[k][e], t[k][(e + 1) % 3], t[k][(e + 2) % 3]);
                let l = atau1(hypot(v[s][0] - v[p][0], v[s][1] - v[p][1]));
                if silang(v, p, s, q).abs() / l < 1e-6 && (v[q][0] - v[p][0]) * (v[s][0] - v[q][0]) + (v[q][1] - v[p][1]) * (v[s][1] - v[q][1]) > 0.0 {
                    t[k] = [p, q, w];
                    t.push([q, s, w]);
                    continue 'lepas;
                }
            }
        }
    }
    t
}
fn telinga0(v: &[P3], r: &[usize]) -> Vec<Tri> {
    let (mut idx, mut t) = (r.to_vec(), vec![]);
    let di = |p: usize, a: usize, b: usize, c: usize| {
        let d = [silang(v, a, b, p), silang(v, b, c, p), silang(v, c, a, p)];
        !(d.iter().any(|x| *x < 0.0) && d.iter().any(|x| *x > 0.0))
    };
    let mut jaga = 0;
    while idx.len() > 3 && jaga < 20000 {
        jaga += 1;
        let k = idx.len();
        let potong = (0..k).find(|&i| {
            let (a, b, c) = (idx[(i + k - 1) % k], idx[i], idx[(i + 1) % k]);
            silang(v, a, b, c) > 1e-9 && !idx.iter().any(|&p| p != a && p != b && p != c && di(p, a, b, c))
        });
        match potong {
            Some(i) => {
                t.push([idx[(i + k - 1) % k], idx[i], idx[(i + 1) % k]]);
                idx.remove(i);
            }
            None => {
                // poligon rusak: sisanya ditutup kipas supaya tetap tertutup
                t.extend((1..k - 1).map(|q| [idx[0], idx[q], idx[q + 1]]));
                idx.clear();
            }
        }
    }
    if let [a, b, c] = idx[..] {
        t.push([a, b, c]);
    }
    t
}
fn sisi(a: usize, b: usize) -> (usize, usize) {
    (a.min(b), a.max(b))
}
/// `refine`: titik pick-up disisipkan ke tutup lalu Lawson flip; sisi poligon tidak pernah dibalik
pub fn perhalus(v: &mut Vec<P3>, mut t: Vec<Tri>, r: &[usize], q: &[P3]) -> Vec<Tri> {
    if q.is_empty() || t.is_empty() {
        return t;
    }
    let batas: HashSet<(usize, usize)> = (0..r.len()).map(|i| sisi(r[i], r[(i + 1) % r.len()])).collect();
    let lingkar = |v: &[P3], a: usize, b: usize, c: usize, p: usize| {
        let [a, b, c] = [a, b, c].map(|i| [v[i][0] - v[p][0], v[i][1] - v[p][1]]);
        (a[0] * a[0] + a[1] * a[1]) * (b[0] * c[1] - c[0] * b[1]) - (b[0] * b[0] + b[1] * b[1]) * (a[0] * c[1] - c[0] * a[1]) + (c[0] * c[0] + c[1] * c[1]) * (a[0] * b[1] - b[0] * a[1]) > 1e-9
    };
    let flip = |v: &[P3], t: &mut Vec<Tri>| {
        for _ in 0..50 {
            let mut em: IndexMap<(usize, usize), Vec<usize>> = IndexMap::new();
            for (k, r) in t.iter().enumerate() {
                for e in 0..3 {
                    em.entry(sisi(r[e], r[(e + 1) % 3])).or_default().push(k);
                }
            }
            let tegak = |n: &Tri| silang(v, n[0], n[1], n[2]) > 1e-9;
            let ganti = em.iter().find_map(|(k, l)| {
                let &[t1, t2] = &l[..] else { return None };
                if batas.contains(k) {
                    return None;
                }
                let (a, b) = *k;
                let lawan = |r: &Tri| r.iter().copied().find(|&x| x != a && x != b);
                let (c, d) = (lawan(&t[t1])?, lawan(&t[t2])?);
                if !lingkar(v, t[t1][0], t[t1][1], t[t1][2], d) {
                    return None;
                }
                [([c, d, a], [d, c, b]), ([d, c, a], [c, d, b])].into_iter().find(|n| tegak(&n.0) && tegak(&n.1)).map(|n| (t1, t2, n))
            });
            let Some((t1, t2, n)) = ganti else { break };
            (t[t1], t[t2]) = n;
        }
    };
    let mut n = 0;
    for q in q {
        if n >= 2500 {
            break;
        }
        let kiri = |v: &[P3], a: usize, b: usize| (v[b][0] - v[a][0]) * (q[1] - v[a][1]) - (v[b][1] - v[a][1]) * (q[0] - v[a][0]) > 1e-7;
        let Some(k) = t.iter().position(|r| kiri(v, r[0], r[1]) && kiri(v, r[1], r[2]) && kiri(v, r[2], r[0])) else { continue };
        let (r, i) = (t[k], v.len());
        v.push(*q);
        t[k] = [r[0], r[1], i];
        t.extend([[r[1], r[2], i], [r[2], r[0], i]]);
        n += 1;
        if n % 8 == 0 {
            flip(v, &mut t);
        }
    }
    flip(v, &mut t);
    t
}
/// `splitRing`: ring `i` dibelah garis (titik `m`, arah `d`); titik potongnya disisipkan ke semua ring di `ikut`
pub fn belah(v: &mut Vec<P3>, rings: &mut [Vec<usize>], i: usize, m: P2, d: P2, ikut: &[usize]) -> [Option<Vec<usize>>; 2] {
    let ring = rings[i].clone();
    let n = ring.len();
    let sd: Vec<f64> = ring.iter().map(|&k| (v[k][0] - m[0]) * d[0] + (v[k][1] - m[1]) * d[1]).map(|s| if s.abs() < 1e-6 { 0.0 } else { s }).collect();
    let (mut neg, mut pos) = (vec![], vec![]);
    for i in 0..n {
        let (a, b, sa, sb) = (ring[i], ring[(i + 1) % n], sd[i], sd[(i + 1) % n]);
        if sa <= 0.0 {
            neg.push(a);
        }
        if sa >= 0.0 {
            pos.push(a);
        }
        if (sa < 0.0 && sb > 0.0) || (sa > 0.0 && sb < 0.0) {
            let t = sa / (sa - sb);
            let (p, q) = (v[a], v[b]);
            let k = v.len();
            v.push([0, 1, 2].map(|e| p[e] + t * (q[e] - p[e])));
            neg.push(k);
            pos.push(k);
            for &r in ikut {
                let r = &mut rings[r];
                let l = r.len();
                if let Some(e) = (0..l).find(|&e| sisi(r[e], r[(e + 1) % l]) == sisi(a, b)) {
                    r.insert(e + 1, k);
                }
            }
        }
    }
    [neg, pos].map(|r| (r.len() > 2).then_some(r))
}

// ---------------------------------------------------------------- pemeriksaan
/// Volume bertanda (jumlah tetrahedron)
pub fn volume(v: &[P3], t: &[Tri]) -> f64 {
    t.iter().fold(0.0, |s, &[a, b, c]| {
        let (a, b, c) = (v[a], v[b], v[c]);
        s + (a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0]) + a[2] * (b[0] * c[1] - b[1] * c[0]))
    }) / 6.0
}
pub fn luas_segitiga(v: &[P3], [a, b, c]: Tri) -> f64 {
    let (u, w) = ([0, 1, 2].map(|k| v[b][k] - v[a][k]), [0, 1, 2].map(|k| v[c][k] - v[a][k]));
    js_hypot3(u[1] * w[2] - u[2] * w[1], u[2] * w[0] - u[0] * w[2], u[0] * w[1] - u[1] * w[0])
}
pub fn luas_muka(v: &[P3], t: &[Tri]) -> f64 {
    t.iter().fold(0.0, |s, t| s + luas_segitiga(v, *t) / 2.0)
}
/// `edges`: banyak sisi terbuka dan sisi yang dipakai lebih dari sekali searah
pub fn sisi_cacat(t: &[Tri]) -> [usize; 2] {
    let mut m: HashMap<(usize, usize), usize> = HashMap::new();
    for t in t {
        for e in 0..3 {
            *m.entry((t[e], t[(e + 1) % 3])).or_default() += 1;
        }
    }
    [m.keys().filter(|k| !m.contains_key(&(k.1, k.0))).count(), m.values().filter(|n| **n > 1).count()]
}
