//! Potensi terbuka (HTML `opRun`, `opDraw3D`, `opPlan`, CSV `Potensi_terbuka.csv`): ujung lubang masih
//! termineralisasi, intercept PDH di bawah dasar GC, tepi sel long section yang belum dibatasi data bor, lalu
//! digabung menjadi zona berperingkat P1, P2, …
use crate::analisis::{med, ut_stat, Intercept, LubangA, ParamUt};
use crate::struktur::{dir_n, eig3};
use std::collections::HashMap;

/// parameter (`opau`, `oplen`, `opgt`, `opcell`, `opdist`, `opw`, `optop`, `opsz`)
#[derive(Clone, Debug, PartialEq)]
pub struct ParamOp {
    pub au: f64,
    pub len: f64,
    pub gt: f64,
    pub cell: f64,
    pub dist: f64,
    pub w: f64,
    pub top: usize,
    pub sz: f64,
}

impl Default for ParamOp {
    fn default() -> Self {
        ParamOp { au: 0.5, len: 3.0, gt: 0.6, cell: 10.0, dist: 25.0, w: 15.0, top: 15, sz: 1.0 }
    }
}

/// bukti (`F[i]`): t = "eoh" | "pdh" | "edge"
#[derive(Clone, Debug)]
pub struct Bukti {
    pub t: &'static str,
    pub id: String,
    pub src: String,
    pub e: f64,
    pub n: f64,
    pub z: f64,
    pub s: f64,
    pub au: f64,
    pub gt: f64,
    /// panjang mineralisasi di ujung lubang (eoh)
    pub m: f64,
    pub dom: String,
    /// m di bawah dasar GC (pdh)
    pub below: Option<f64>,
    pub dirs: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct ZonaOp {
    pub lab: String,
    pub e: f64,
    pub n: f64,
    pub z: f64,
    pub s: f64,
    /// jenis bukti (urutan kemunculan)
    pub ty: Vec<&'static str>,
    pub gt: f64,
    pub au: f64,
    pub ut: bool,
    pub n_f: usize,
    pub f: Vec<usize>,
    pub doms: Vec<String>,
    pub ids: Vec<String>,
    pub dirs: Vec<String>,
    pub score: f64,
}

#[derive(Clone, Debug, Default)]
pub struct HasilOp {
    pub f: Vec<Bukti>,
    pub zones: Vec<ZonaOp>,
    /// azimut strike (radian), pusat proyeksi
    pub az: f64,
    pub ce: f64,
    pub cn: f64,
}

pub const NAMA: [(&str, &str); 3] = [("eoh", "Lubang berakhir di mineralisasi"), ("pdh", "PDH kena di bawah dasar GC"), ("edge", "Tepi terbuka (long section)")];
pub const WARNA: [(&str, u32); 3] = [("eoh", 0xe53935), ("pdh", 0x8e24aa), ("edge", 0xff6d00)];

pub fn nama(t: &str) -> &'static str {
    NAMA.iter().find(|x| x.0 == t).map(|x| x.1).unwrap_or("")
}
pub fn warna(t: &str) -> u32 {
    WARNA.iter().find(|x| x.0 == t).map(|x| x.1).unwrap_or(0x888888)
}

fn push_u<T: PartialEq + Clone>(v: &mut Vec<T>, x: &T) {
    if !v.contains(x) {
        v.push(x.clone());
    }
}

/// `opRun`. `holes` = lubang aktif (p desimeter relatif, v = Au per segmen); `x`, `ce`, `cn` = `OG`;
/// `az_deg` = strike Analisis; `ut` = parameter tab Belum teruji (bin, min, statistik dasar GC).
pub fn op_run(holes: &[LubangA], x: &[Intercept], ce: f64, cn: f64, az_deg: f64, p: &ParamOp, ut: &ParamUt, o: [f64; 3]) -> HasilOp {
    let az = az_deg * std::f64::consts::PI / 180.0;
    let u = [az.sin(), az.cos()];
    let ce = if ce != 0.0 && !ce.is_nan() { ce } else { o[0] };
    let cn = if cn != 0.0 && !cn.is_nan() { cn } else { o[1] };
    let proj = |e: f64, n: f64| (e - ce) * u[0] + (n - cn) * u[1];
    let or = |v: f64, d: f64| if v != 0.0 && !v.is_nan() { v } else { d };
    let (ca, le, cg, cs, xd) = (or(p.au, 0.5), or(p.len, 3.0), or(p.gt, 0.6), or(p.cell, 10.0), or(p.dist, 25.0));
    let abs = |q: [f64; 3]| [q[0] / 10.0 + o[0], q[1] / 10.0 + o[1], q[2] / 10.0 + o[2]];
    let mut f: Vec<Bukti> = Vec::new();
    let v0 = |h: &LubangA, i: usize| h.v.get(i).copied().filter(|v| !v.is_nan() && *v != 0.0).unwrap_or(0.0);
    for h in holes {
        let cum = h.cum();
        if cum.len() < 2 {
            continue;
        }
        let lt = cum[cum.len() - 1];
        let (mut s, mut l) = (0.0, 0.0);
        let mut i = cum.len() as i64 - 2;
        while i >= 0 && cum[i as usize + 1] > lt - le {
            let iu = i as usize;
            let a = cum[iu].max(lt - le);
            let b = cum[iu + 1];
            s += v0(h, iu) * (b - a);
            l += b - a;
            i -= 1;
        }
        let au = if l != 0.0 { s / l } else { 0.0 };
        if au >= ca && h.src != "CH" {
            let mut mm = 0.0;
            for i in (0..cum.len() - 1).rev() {
                if v0(h, i) >= ca {
                    mm += cum[i + 1] - cum[i];
                } else {
                    break;
                }
            }
            let q = abs(h.p[h.p.len() - 1]);
            f.push(Bukti { t: "eoh", id: h.id.clone(), src: h.src.clone(), e: q[0], n: q[1], z: q[2], s: f64::NAN, au, gt: au * mm, m: mm, dom: String::new(), below: None, dirs: Vec::new() });
        }
    }
    let bw = or(ut.bw, 25.0);
    let mn = if ut.mn > 0 { ut.mn } else { 3 };
    let mut bins: HashMap<i64, Vec<f64>> = HashMap::new();
    for h in holes {
        if h.src != "GC" || h.p.is_empty() {
            continue;
        }
        let q = abs(h.p[h.p.len() - 1]);
        bins.entry((proj(q[0], q[1]) / bw).floor() as i64).or_default().push(q[2]);
    }
    let base = |s: f64| match bins.get(&((s / bw).floor() as i64)) {
        Some(z) if z.len() >= mn => ut_stat(z, &ut.stat),
        _ => f64::NAN,
    };
    for q in x {
        if q.src == "GC" || q.src == "CH" || q.gt < cg {
            continue;
        }
        let b = base(q.s);
        if !b.is_finite() || q.z < b {
            f.push(Bukti { t: "pdh", id: q.id.clone(), src: q.src.clone(), e: q.e, n: q.n, z: q.z, s: f64::NAN, au: q.au, gt: q.gt, m: 0.0, dom: q.d.clone(), below: if b.is_finite() { Some(b - q.z) } else { None }, dirs: Vec::new() });
        }
    }
    let mut by_d: Vec<(String, Vec<&Intercept>)> = Vec::new();
    for q in x {
        match by_d.iter_mut().find(|b| b.0 == q.d) {
            Some(b) => b.1.push(q),
            None => by_d.push((q.d.clone(), vec![q])),
        }
    }
    let sp = dir_n(az_deg).to_string();
    let sm = dir_n(az_deg + 180.0).to_string();
    let mut segs = Vec::new();
    for h in holes {
        for w in h.p.windows(2) {
            segs.push([0, 1, 2].map(|j| (w[0][j] + w[1][j]) / 20.0 + o[j]));
        }
    }
    let wd = or(p.w, 15.0);
    for (d, ii) in &by_d {
        let mut dd: Vec<(f64, f64)> = ii.iter().map(|q| (q.s, q.z)).collect();
        if ii.len() >= 4 {
            let nf = ii.len() as f64;
            let mut c = [0.0; 3];
            for q in ii {
                c[0] += q.e;
                c[1] += q.n;
                c[2] += q.z;
            }
            c = c.map(|v| v / nf);
            let mut m = [[0.0; 3]; 3];
            for q in ii {
                let v = [q.e - c[0], q.n - c[1], q.z - c[2]];
                for a in 0..3 {
                    for b in 0..3 {
                        m[a][b] += v[a] * v[b];
                    }
                }
            }
            let (val, vec) = eig3(m);
            let mi = val.iter().copied().fold(f64::INFINITY, f64::min);
            let k = val.iter().position(|v| *v == mi).unwrap_or(0);
            let nn = vec[k];
            dd = segs.iter().filter(|q| ((q[0] - c[0]) * nn[0] + (q[1] - c[1]) * nn[1] + (q[2] - c[2]) * nn[2]).abs() <= wd).map(|q| (proj(q[0], q[1]), q[2])).collect();
        }
        let mut cells: Vec<((i64, i64), Vec<&Intercept>)> = Vec::new();
        let mut ix: HashMap<(i64, i64), usize> = HashMap::new();
        for q in ii {
            let k = ((q.s / cs).floor() as i64, (q.z / cs).floor() as i64);
            match ix.get(&k) {
                Some(&i) => cells[i].1.push(q),
                None => {
                    ix.insert(k, cells.len());
                    cells.push((k, vec![q]));
                }
            }
        }
        for (_, c2) in &cells {
            let mf = |g: &dyn Fn(&Intercept) -> f64| med(&c2.iter().map(|q| g(q)).collect::<Vec<_>>());
            let gm = mf(&|q| q.gt);
            if gm < cg {
                continue;
            }
            let (s0, z0) = (mf(&|q| q.s), mf(&|q| q.z));
            let has = |g: &dyn Fn(&(f64, f64)) -> bool| dd.iter().any(g);
            let mut dirs = Vec::new();
            if !has(&|q| q.0 > s0 + cs / 2.0 && q.0 <= s0 + xd && (q.1 - z0).abs() <= cs) {
                dirs.push(sp.clone());
            }
            if !has(&|q| q.0 < s0 - cs / 2.0 && q.0 >= s0 - xd && (q.1 - z0).abs() <= cs) {
                dirs.push(sm.clone());
            }
            if !has(&|q| q.1 > z0 + cs / 2.0 && q.1 <= z0 + xd && (q.0 - s0).abs() <= cs) {
                dirs.push("atas".into());
            }
            if !has(&|q| q.1 < z0 - cs / 2.0 && q.1 >= z0 - xd && (q.0 - s0).abs() <= cs) {
                dirs.push("bawah".into());
            }
            if !dirs.is_empty() {
                let mut ids: Vec<String> = Vec::new();
                for q in c2 {
                    push_u(&mut ids, &q.id);
                }
                ids.truncate(4);
                f.push(Bukti { t: "edge", id: ids.join(", "), src: String::new(), dom: d.clone(), e: mf(&|q| q.e), n: mf(&|q| q.n), z: z0, s: s0, au: mf(&|q| q.au), gt: gm, m: 0.0, below: None, dirs });
            }
        }
    }
    for b in f.iter_mut() {
        if b.s.is_nan() && b.t != "edge" {
            b.s = proj(b.e, b.n);
        }
    }
    // zona 20 m
    let zs = 20.0;
    let mut zm: Vec<Vec<usize>> = Vec::new();
    let mut zi: HashMap<(i64, i64, i64), usize> = HashMap::new();
    for (i, b) in f.iter().enumerate() {
        let k = ((b.e / zs).floor() as i64, (b.n / zs).floor() as i64, (b.z / zs).floor() as i64);
        match zi.get(&k) {
            Some(&j) => zm[j].push(i),
            None => {
                zi.insert(k, zm.len());
                zm.push(vec![i]);
            }
        }
    }
    let mut zones: Vec<ZonaOp> = zm
        .into_iter()
        .map(|l2| {
            let nf = l2.len() as f64;
            let mut ty: Vec<&'static str> = Vec::new();
            for &i in &l2 {
                if !ty.contains(&f[i].t) {
                    ty.push(f[i].t);
                }
            }
            let e = l2.iter().map(|&i| f[i].e).sum::<f64>() / nf;
            let n = l2.iter().map(|&i| f[i].n).sum::<f64>() / nf;
            let z = l2.iter().map(|&i| f[i].z).sum::<f64>() / nf;
            let s = proj(e, n);
            let b = base(s);
            let gt = l2.iter().map(|&i| if f[i].gt.is_nan() { 0.0 } else { f[i].gt }).fold(f64::NEG_INFINITY, f64::max);
            let au = l2.iter().map(|&i| if f[i].au.is_nan() { 0.0 } else { f[i].au }).fold(f64::NEG_INFINITY, f64::max);
            let ut = !b.is_finite() || z < b;
            let mut dirs: Vec<String> = Vec::new();
            for &i in &l2 {
                for d in &f[i].dirs {
                    push_u(&mut dirs, d);
                }
            }
            if ty.contains(&"eoh") || ty.contains(&"pdh") {
                push_u(&mut dirs, &"bawah".to_string());
            }
            let mut doms = Vec::new();
            let mut ids = Vec::new();
            for &i in &l2 {
                if !f[i].dom.is_empty() {
                    push_u(&mut doms, &f[i].dom);
                }
                for id in f[i].id.split(", ") {
                    push_u(&mut ids, &id.to_string());
                }
            }
            let score = 2.0 * ty.len() as f64 + (gt / 2.0).min(3.0) + if ut { 1.0 } else { 0.0 } + (nf / 5.0).min(1.0);
            ZonaOp { lab: String::new(), e, n, z, s, ty, gt, au, ut, n_f: l2.len(), f: l2, doms, ids, dirs, score }
        })
        .collect();
    zones.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap_or(std::cmp::Ordering::Equal));
    for (i, z) in zones.iter_mut().enumerate() {
        z.lab = format!("P{}", i + 1);
    }
    HasilOp { f, zones, az, ce, cn }
}

/// `Potensi_terbuka.csv` (tanpa BOM, CRLF, tanpa baris akhir)
pub fn csv(r: &HasilOp) -> String {
    let fx = crate::komposit::to_fixed_s;
    let mut l = vec!["Zona,Skor,Bukti,Terbuka_ke,Domain,Easting,Northing,RL,GT_maks,Au_maks,Belum_teruji_GC,Lubang".to_string()];
    for z in &r.zones {
        l.push(
            [
                z.lab.clone(),
                fx(z.score, 2),
                z.ty.join("+"),
                z.dirs.join("+"),
                format!("\"{}\"", z.doms.join("; ")),
                fx(z.e, 2),
                fx(z.n, 2),
                fx(z.z, 1),
                fx(z.gt, 3),
                fx(z.au, 3),
                (if z.ut { "ya" } else { "tidak" }).into(),
                format!("\"{}\"", z.ids.join("; ")),
            ]
            .join(","),
        );
    }
    l.join("\r\n")
}

/// `opPlan`: collar lubang usulan (E, N, RL collar, panjang) menembus zona dengan az/dip plan;
/// `zf(E,N)` = elevasi collar (`plZf`)
pub fn collar_usulan(z: &ZonaOp, az_deg: f64, dip_deg: f64, zf: &dyn Fn(f64, f64) -> f64) -> (f64, f64, f64) {
    let az = az_deg.to_radians();
    let dp = dip_deg.max(10.0).to_radians();
    let dir = [dp.cos() * az.sin(), dp.cos() * az.cos(), -dp.sin()];
    let mut l2 = 30.0;
    for _ in 0..4 {
        let (e, n) = (z.e - dir[0] * l2, z.n - dir[1] * l2);
        l2 = 5f64.max((zf(e, n) - z.z) / dp.sin());
    }
    (z.e - dir[0] * l2, z.n - dir[1] * l2, crate::komposit::to_fixed(l2 + 10.0, 1))
}

/// lapisan 3D (`opDraw3D`): kerucut ujung lubang, oktahedron PDH, panah tepi, bola zona teratas.
/// `plan(lab)` = zona sudah punya lubang usulan (label hijau).
pub fn mesh(r: &HasilOp, p: &ParamOp, origin: [f64; 3]) -> Vec<crate::scene::MeshCpu> {
    use crate::scene::{MeshCpu, Topologi, Vertex};
    let sz = p.sz.max(0.3);
    let rel = |q: [f64; 3]| [(q[0] - origin[0]) as f32, (q[1] - origin[1]) as f32, (q[2] - origin[2]) as f32];
    let rgb = |c: u32, a: f32| [(c >> 16) as f32 / 255.0, ((c >> 8) & 255) as f32 / 255.0, (c & 255) as f32 / 255.0, a];
    let mut m = MeshCpu::baru(Topologi::Segitiga, true);
    // kerucut: ujung di `ujung`, alas berjari-jari r sejauh h ke arah -d
    let kerucut = |m: &mut MeshCpu, ujung: [f64; 3], d: [f64; 3], r: f64, h: f64, k: usize, col: [f32; 4]| {
        let a = if d[2].abs() < 0.9 { [0.0, 0.0, 1.0] } else { [1.0, 0.0, 0.0] };
        let e1 = norm(cross(d, a));
        let e2 = cross(d, e1);
        let b = [ujung[0] - d[0] * h, ujung[1] - d[1] * h, ujung[2] - d[2] * h];
        let i0 = m.v.len() as u32;
        m.v.push(Vertex { pos: rel(ujung), col });
        m.v.push(Vertex { pos: rel(b), col });
        for j in 0..k {
            let t = j as f64 / k as f64 * std::f64::consts::TAU;
            let (c, s) = (t.cos() * r, t.sin() * r);
            m.v.push(Vertex { pos: rel([b[0] + e1[0] * c + e2[0] * s, b[1] + e1[1] * c + e2[1] * s, b[2] + e1[2] * c + e2[2] * s]), col });
        }
        for j in 0..k as u32 {
            let (a1, a2) = (i0 + 2 + j, i0 + 2 + (j + 1) % k as u32);
            m.i.extend([i0, a1, a2, i0 + 1, a2, a1]);
        }
    };
    let pos = |b: &Bukti| [b.e, b.n, b.z];
    let u = [r.az.sin(), r.az.cos()];
    let sp = dir_n(r.az.to_degrees()).to_string();
    for b in &r.f {
        let c = rgb(warna(b.t), 1.0);
        let q = pos(b);
        match b.t {
            "eoh" => kerucut(&mut m, q, [0.0, 0.0, -1.0], 1.4 * sz, 4.0 * sz, 12, c),
            "pdh" => {
                let rr = 1.8 * sz;
                kerucut(&mut m, [q[0], q[1], q[2] + rr], [0.0, 0.0, 1.0], rr, rr, 4, c);
                kerucut(&mut m, [q[0], q[1], q[2] - rr], [0.0, 0.0, -1.0], rr, rr, 4, c);
            }
            _ => {
                for d in &b.dirs {
                    let v = match d.as_str() {
                        "atas" => [0.0, 0.0, 1.0],
                        "bawah" => [0.0, 0.0, -1.0],
                        x if x == sp => [u[0], u[1], 0.0],
                        _ => [-u[0], -u[1], 0.0],
                    };
                    let at = |t: f64| [q[0] + v[0] * t * sz, q[1] + v[1] * t * sz, q[2] + v[2] * t * sz];
                    kerucut(&mut m, at(8.0), v, 1.2 * sz, 3.5 * sz, 10, c);
                    // batang
                    kerucut(&mut m, at(4.5), v, 0.35 * sz, 2.5 * sz, 6, c);
                }
            }
        }
    }
    let mut out = Vec::new();
    if !m.v.is_empty() {
        m.hitung_batas();
        out.push(m);
    }
    let zt: Vec<&ZonaOp> = r.zones.iter().take(if p.top > 0 { p.top } else { 15 }).collect();
    if !zt.is_empty() {
        let mut s = MeshCpu::baru(Topologi::Segitiga, true);
        let c = rgb(0xff1744, 0.22);
        let (nl, nm) = (10usize, 16usize);
        let rr = 8.0 * sz;
        for z in &zt {
            let i0 = s.v.len() as u32;
            for a in 0..=nl {
                let th = a as f64 / nl as f64 * std::f64::consts::PI;
                for b in 0..nm {
                    let ph = b as f64 / nm as f64 * std::f64::consts::TAU;
                    s.v.push(Vertex { pos: rel([z.e + rr * th.sin() * ph.cos(), z.n + rr * th.sin() * ph.sin(), z.z + rr * th.cos()]), col: c });
                }
            }
            for a in 0..nl as u32 {
                for b in 0..nm as u32 {
                    let (p0, p1) = (i0 + a * nm as u32 + b, i0 + a * nm as u32 + (b + 1) % nm as u32);
                    let (q0, q1) = (p0 + nm as u32, p1 + nm as u32);
                    s.i.extend([p0, q0, p1, p1, q0, q1]);
                }
            }
        }
        s.hitung_batas();
        out.push(s);
    }
    out
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn norm(a: [f64; 3]) -> [f64; 3] {
    let l = (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt();
    if l > 0.0 { a.map(|x| x / l) } else { a }
}
