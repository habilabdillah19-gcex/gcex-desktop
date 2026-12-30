//! Optimasi pit shell (tahap 13) — port `a99b_shellcore.js` Pit Studio HTML 0.1.39 (paket tools/pitshell, logika kajian Z4 / opt3):
//! agregasi blok → voxel kubus, pola lereng multi-level, morfologi 2D, label konektivitas, max-flow Dinic, Pemecah (min-cut:
//! paksa / larang / terlarang transitif, nilai dibulatkan half-even per skala), pencarian lantai per level & komponen, shell
//! bersarang (RF). Larik model C-order `q = (i·NY + j)·NZ + k`; larik Pit Studio `c = (k·ny + j)·nx + i`.
//! Shell = batas ekonomi, BUKAN desain (tanpa bench / berm / jalan).
use crate::jsmath;
use crate::tin::js_hypot;
use std::collections::{HashMap, HashSet};

pub const INF: f64 = 1_073_741_824.0; // 2^30

/// Kisi voxel (`g`): topo / pit / wil per sel [j·nx + i].
#[derive(Clone, Debug)]
pub struct Kisi {
    pub x0: f64,
    pub y0: f64,
    pub zb: f64,
    pub nx: usize,
    pub ny: usize,
    pub nz: usize,
    pub b: f64,
    pub topo: Vec<f64>,
    pub pit: Vec<f64>,
    pub wil: Vec<u8>,
}

/// Blok masukan `agg` (sg / gr opsional per blok: NaN = tidak ada).
pub struct BlokIn<'a> {
    pub x: &'a [f64],
    pub y: &'a [f64],
    pub z: &'a [f64],
    pub vol: &'a [f64],
    /// ukuran blok (None = blok dinilai sebagai titik pusatnya)
    pub uk: Option<&'a [[f32; 3]]>,
    pub sg: Option<&'a [f64]>,
    pub gr: &'a [f64],
}

#[derive(Clone, Debug)]
pub struct Ekon {
    pub cut: f64,
    pub rec: f64,
    pub price: f64,
    pub proc_: f64,
    pub mine: f64,
    pub sgc: f64,
    pub d_ore: f64,
    pub mine_k: Option<Vec<f64>>,
}

/// Voxel hasil `agg` (larik Pit Studio).
#[derive(Clone, Debug)]
pub struct Voxel {
    pub ton: Vec<f64>,
    pub ore: Vec<f64>,
    pub met: Vec<f64>,
    pub wv: Vec<f64>,
    pub st: Vec<u8>,
}

/// `iris`: bagian blok (pusat `c`, ukuran `s`) di tiap voxel satu sumbu → (voxel, bagian).
fn iris(c: f64, s: f64, o: f64, b: f64, m: usize, l: &mut Vec<(usize, f64)>) {
    l.clear();
    let (za, zb) = (c - s / 2.0, c + s / 2.0);
    let (i0, i1) = (((za - o) / b).floor().max(0.0), ((zb - o) / b).floor().min(m as f64 - 1.0));
    if i1 < i0 {
        return;
    }
    for i in i0 as usize..=i1 as usize {
        let f = (zb.min(o + (i as f64 + 1.0) * b) - za.max(o + i as f64 * b)) / s;
        if f > 1e-9 {
            l.push((i, f));
        }
    }
}

/// Blok → voxel. Dengan ukuran blok (0.9.10): volume dibagi menurut irisan dan dipotong topografi kolom, jadi kekal berapa pun ukuran
/// bloknya (dulu satu blok utuh, bisa ratusan meter, masuk ke satu voxel). Tanpa ukuran: titik pusat.
pub fn agg(g: &Kisi, b: &BlokIn, e: &Ekon) -> Voxel {
    let (nx, ny, nz, bb) = (g.nx, g.ny, g.nz, g.b);
    let h = bb;
    let n = nx * ny * nz;
    let (mut ton, mut ore, mut met, mut wv, mut bv) = (vec![0.0; n], vec![0.0; n], vec![0.0; n], vec![0.0; n], vec![0.0; n]);
    let (mut lx, mut ly) = (Vec::new(), Vec::new());
    for q in 0..b.x.len() {
        let (x, y, z) = (b.x[q], b.y[q], b.z[q]);
        let mut sg = b.sg.map_or(f64::NAN, |s| s[q]);
        if !(sg.is_finite() && sg > 0.0) {
            sg = e.sgc;
        }
        let gr = b.gr[q];
        let mut ke = |c: usize, v: f64| {
            let t = v * sg;
            ton[c] += t;
            if gr.is_finite() && gr >= e.cut {
                ore[c] += t;
                met[c] += t * gr;
            } else {
                wv[c] += v;
            }
            bv[c] += v;
        };
        let Some(uk) = b.uk else {
            let i = ((x - g.x0) / bb).floor();
            let j = ((y - g.y0) / bb).floor();
            let k = ((z - g.zb) / h).floor();
            if !(i >= 0.0 && j >= 0.0 && k >= 0.0 && i < nx as f64 && j < ny as f64 && k < nz as f64) {
                continue;
            }
            let (i, j, k) = (i as usize, j as usize, k as usize);
            if z <= g.topo[j * nx + i] || g.topo[j * nx + i].is_nan() {
                ke((k * ny + j) * nx + i, b.vol[q]);
            }
            continue;
        };
        let [sx, sy, sz] = uk[q].map(|v| v as f64);
        iris(x, sx, g.x0, bb, nx, &mut lx);
        iris(y, sy, g.y0, bb, ny, &mut ly);
        let (za, zb) = (z - sz / 2.0, z + sz / 2.0);
        let (ka, kb) = (((za - g.zb) / h).floor().max(0.0), ((zb - g.zb) / h).floor().min(nz as f64 - 1.0));
        if kb < ka {
            continue;
        }
        for &(j, fy) in &ly {
            for &(i, fx) in &lx {
                let zt = zb.min(g.topo[j * nx + i]);
                for k in ka as usize..=kb as usize {
                    let f = (zt.min(g.zb + (k as f64 + 1.0) * h) - za.max(g.zb + k as f64 * h)) / sz;
                    if f > 1e-9 {
                        ke((k * ny + j) * nx + i, b.vol[q] * fx * fy * f);
                    }
                }
            }
        }
    }
    let vv = bb * bb * h;
    let mut st = vec![0u8; n];
    for k in 0..nz {
        let zc = g.zb + (k as f64 + 0.5) * h;
        for c2 in 0..nx * ny {
            let c = k * nx * ny + c2;
            let lim = g.topo[c2].min(g.pit[c2]);
            let lim = if g.topo[c2].is_nan() || g.pit[c2].is_nan() { f64::NAN } else { lim };
            st[c] = (zc <= lim) as u8;
            // ruang voxel di bawah topografi yang tidak terisi blok
            let ruang = if b.uk.is_some() { bb * bb * (g.topo[c2].min(zc + h / 2.0) - (zc - h / 2.0)) } else { vv };
            let mut em = (ruang - bv[c]).max(0.0);
            if b.uk.is_some() && em < 1e-6 * vv {
                em = 0.0;
            }
            if st[c] == 0 {
                em = 0.0;
            }
            ton[c] += em * e.sgc;
            wv[c] += em;
        }
    }
    Voxel { ton, ore, met, wv, st }
}

// ---------------------------------------------------------------- precedence
fn cakram_l(sudut: f64, b: f64, dz: f64) -> Vec<(i32, i32)> {
    let r = dz * b / jsmath::tan(sudut * std::f64::consts::PI / 180.0);
    let rr = (r / b).ceil() as i32 + 1;
    let mut s = Vec::new();
    for dj in -rr..=rr {
        for di in -rr..=rr {
            if js_hypot(di as f64 * b, dj as f64 * b) <= r + 1e-6 {
                s.push((di, dj));
            }
        }
    }
    s
}

/// `polaLereng(sudut, B, level)` → [(di, dj, m)].
pub fn pola_lereng(sudut: f64, b: f64, level: f64) -> Vec<(i32, i32, i32)> {
    let l = js_round(level).max(1.0) as i32;
    let mut a: HashMap<i32, Vec<(i32, i32)>> = HashMap::new();
    let mut re: HashMap<i32, HashSet<(i32, i32)>> = HashMap::new();
    let mut out = Vec::new();
    for m in 1..=l {
        let p = cakram_l(sudut, b, m as f64);
        let mut imp = HashSet::new();
        for k in 1..m {
            for &(a1, a2) in &a[&k] {
                for &(b1, b2) in &re[&(m - k)] {
                    imp.insert((a1 + b1, a2 + b2));
                }
            }
        }
        let mut baru: Vec<(i32, i32)> = p.into_iter().filter(|t| !imp.contains(t)).collect();
        baru.sort_by(|p, q| p.1.cmp(&q.1).then(p.0.cmp(&q.0)));
        let mut r2 = imp;
        r2.extend(baru.iter().copied());
        re.insert(m, r2);
        for &(di, dj) in &baru {
            out.push((di, dj, m));
        }
        a.insert(m, baru);
    }
    out
}

/// `Math.round` JS (setengah ke atas).
fn js_round(x: f64) -> f64 {
    (x + 0.5).floor()
}

pub fn cakram_lantai(w: f64, b: f64) -> Vec<(i32, i32)> {
    let r = w / 2.0;
    let rr = (r / b + 1e-9).floor() as i32;
    let mut l = Vec::new();
    for dx in -rr..=rr {
        for dy in -rr..=rr {
            if js_hypot(dx as f64 * b, dy as f64 * b) <= r + 1e-6 {
                l.push((dx, dy));
            }
        }
    }
    l
}

const CR: [(i32, i32); 5] = [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)];

// ---------------------------------------------------------------- morfologi 2D [i][j]
fn dil(m: &[u8], nx: usize, ny: usize, se: &[(i32, i32)]) -> Vec<u8> {
    let mut o = vec![0u8; nx * ny];
    for i in 0..nx {
        for j in 0..ny {
            if m[i * ny + j] == 0 {
                continue;
            }
            for &(a, b) in se {
                let (ii, jj) = (i as i32 + a, j as i32 + b);
                if ii >= 0 && jj >= 0 && (ii as usize) < nx && (jj as usize) < ny {
                    o[ii as usize * ny + jj as usize] = 1;
                }
            }
        }
    }
    o
}
fn ero(m: &[u8], nx: usize, ny: usize, se: &[(i32, i32)]) -> Vec<u8> {
    let mut o = vec![0u8; nx * ny];
    for i in 0..nx {
        for j in 0..ny {
            let mut ok = 1;
            for &(a, b) in se {
                let (ii, jj) = (i as i32 + a, j as i32 + b);
                if ii < 0 || jj < 0 || ii as usize >= nx || jj as usize >= ny || m[ii as usize * ny + jj as usize] == 0 {
                    ok = 0;
                    break;
                }
            }
            o[i * ny + j] = ok;
        }
    }
    o
}
fn opn(m: &[u8], nx: usize, ny: usize, se: &[(i32, i32)]) -> Vec<u8> {
    dil(&ero(m, nx, ny, se), nx, ny, se)
}

/// Label konektivitas silang, nomor menurut kemunculan pertama dalam urutan C (= scipy.ndimage.label).
pub fn label(m: &[u8], dims: &[usize]) -> (Vec<i32>, i32) {
    let n = m.len();
    let mut l = vec![0i32; n];
    let mut st = Vec::new();
    let mut nn = 0;
    let d = dims.len();
    let mut strd = vec![0usize; d];
    let mut s = 1;
    for k in (0..d).rev() {
        strd[k] = s;
        s *= dims[k];
    }
    for p in 0..n {
        if m[p] == 0 || l[p] != 0 {
            continue;
        }
        nn += 1;
        l[p] = nn;
        st.push(p);
        while let Some(q) = st.pop() {
            for k in 0..d {
                let c = (q / strd[k]) % dims[k];
                if c > 0 {
                    let u = q - strd[k];
                    if m[u] != 0 && l[u] == 0 {
                        l[u] = nn;
                        st.push(u);
                    }
                }
                if c + 1 < dims[k] {
                    let u = q + strd[k];
                    if m[u] != 0 && l[u] == 0 {
                        l[u] = nn;
                        st.push(u);
                    }
                }
            }
        }
    }
    (l, nn)
}

/// Max-flow Dinic (busur u→v, kapasitas) → (aliran, terjangkau dari S di graf sisa).
pub fn maxflow(nn: usize, u: &[usize], v: &[usize], c: &[f64], s: usize, t: usize) -> (f64, Vec<u8>) {
    let m = u.len();
    let mut deg = vec![0usize; nn + 1];
    for e in 0..m {
        deg[u[e] + 1] += 1;
        deg[v[e] + 1] += 1;
    }
    for i in 0..nn {
        deg[i + 1] += deg[i];
    }
    let mut pos: Vec<usize> = deg[..nn].to_vec();
    let mut to = vec![0usize; 2 * m];
    let mut cap = vec![0f64; 2 * m];
    let mut rev = vec![0usize; 2 * m];
    for e in 0..m {
        let (a, b) = (u[e], v[e]);
        let i = pos[a];
        pos[a] += 1;
        let j = pos[b];
        pos[b] += 1;
        to[i] = b;
        cap[i] = c[e];
        to[j] = a;
        cap[j] = 0.0;
        rev[i] = j;
        rev[j] = i;
    }
    let mut lv = vec![-1i64; nn];
    let mut it = vec![0usize; nn];
    let mut q = vec![0usize; nn];
    let mut stk = vec![0usize; nn];
    let mut se = vec![0usize; nn];
    let mut flow = 0.0;
    loop {
        // bfs
        lv.iter_mut().for_each(|x| *x = -1);
        let (mut h, mut tl) = (0, 0);
        q[tl] = s;
        tl += 1;
        lv[s] = 0;
        while h < tl {
            let vv = q[h];
            h += 1;
            for i in deg[vv]..deg[vv + 1] {
                if cap[i] > 0.0 && lv[to[i]] < 0 {
                    lv[to[i]] = lv[vv] + 1;
                    q[tl] = to[i];
                    tl += 1;
                }
            }
        }
        if lv[t] < 0 {
            break;
        }
        it[..nn].copy_from_slice(&deg[..nn]);
        loop {
            let mut sp = 0;
            let mut vv = s;
            let mut found = false;
            loop {
                if vv == t {
                    found = true;
                    break;
                }
                let mut adv = false;
                while it[vv] < deg[vv + 1] {
                    let i = it[vv];
                    let w = to[i];
                    if cap[i] > 0.0 && lv[w] == lv[vv] + 1 {
                        se[sp] = i;
                        stk[sp] = vv;
                        sp += 1;
                        vv = w;
                        adv = true;
                        break;
                    }
                    it[vv] += 1;
                }
                if !adv {
                    if vv == s {
                        break;
                    }
                    lv[vv] = -1;
                    sp -= 1;
                    vv = stk[sp];
                    it[vv] += 1;
                }
            }
            if !found {
                break;
            }
            let mut f = f64::INFINITY;
            for k in 0..sp {
                f = f.min(cap[se[k]]);
            }
            for k in 0..sp {
                cap[se[k]] -= f;
                cap[rev[se[k]]] += f;
            }
            flow += f;
        }
    }
    let mut reach = vec![0u8; nn];
    let (mut h, mut tl) = (0, 0);
    q[tl] = s;
    tl += 1;
    reach[s] = 1;
    while h < tl {
        let vv = q[h];
        h += 1;
        for i in deg[vv]..deg[vv + 1] {
            if cap[i] > 0.0 && reach[to[i]] == 0 {
                reach[to[i]] = 1;
                q[tl] = to[i];
                tl += 1;
            }
        }
    }
    (flow, reach)
}

/// `np.round` (half-even).
pub fn r_he(x: f64) -> f64 {
    let f = x.floor();
    let d = x - f;
    if d > 0.5 {
        f + 1.0
    } else if d < 0.5 {
        f
    } else if f % 2.0 == 0.0 {
        f
    } else {
        f + 1.0
    }
}

// ---------------------------------------------------------------- model
pub struct Model {
    pub nx: usize,
    pub ny: usize,
    pub nz: usize,
    pub b: f64,
    pub frac: Vec<f64>,
    pub grade: Vec<f64>,
    pub topo: Vec<f64>,
    pub pit: Vec<f64>,
    pub zc: Vec<f64>,
}

pub fn model(v: &Voxel, g: &Kisi, sgc: f64) -> Model {
    let (nx, ny, nz, b) = (g.nx, g.ny, g.nz, g.b);
    let n = nx * ny * nz;
    let tc = b * b * b * sgc;
    let (mut frac, mut grade) = (vec![0.0; n], vec![0.0; n]);
    let (mut topo, mut pit) = (vec![0.0; nx * ny], vec![0.0; nx * ny]);
    for i in 0..nx {
        for j in 0..ny {
            let (c2, q2) = (j * nx + i, i * ny + j);
            let t = g.topo[c2];
            topo[q2] = if t < -1e29 { f64::NAN } else { t };
            let p = g.pit[c2];
            pit[q2] = if p.is_finite() { p } else { f64::NAN };
            for k in 0..nz {
                let c = (k * ny + j) * nx + i;
                let q = q2 * nz + k;
                let o = v.ore[c];
                frac[q] = o / tc;
                grade[q] = if o > 0.0 { v.met[c] / o } else { 0.0 };
            }
        }
    }
    let zc = (0..nz).map(|k| g.zb + (k as f64 + 0.5) * b).collect();
    Model { nx, ny, nz, b, frac, grade, topo, pit, zc }
}

pub struct Masker {
    pub air: Vec<u8>,
    pub inpit: Vec<u8>,
    pub terbuka: Vec<u8>,
}

pub fn masker(m: &Model) -> Masker {
    let n = m.nx * m.ny * m.nz;
    let (mut air, mut inpit, mut terbuka) = (vec![0u8; n], vec![0u8; n], vec![0u8; n]);
    for q2 in 0..m.nx * m.ny {
        let t = m.topo[q2];
        let p = if m.pit[q2].is_nan() { t } else { m.pit[q2] };
        for k in 0..m.nz {
            let q = q2 * m.nz + k;
            let z = m.zc[k];
            let a = z > t || t.is_nan();
            air[q] = a as u8;
            terbuka[q] = (z > p) as u8;
            inpit[q] = (!a && z > p) as u8;
        }
    }
    Masker { air, inpit, terbuka }
}

#[derive(Clone, Debug)]
pub struct EkonM {
    pub harga: f64,
    pub recovery: f64,
    pub cutoff: f64,
    pub proses: f64,
    pub tambang: f64,
    pub sg: f64,
    pub d_ore: f64,
    pub tambang_k: Option<Vec<f64>>,
}

pub struct Nilai {
    pub val: Vec<f64>,
    pub pakai1: Vec<u8>,
}

pub fn nilai(m: &Model, e: &EkonM, inpit: &[u8]) -> Nilai {
    let rev = e.recovery * e.harga / 31.1035;
    let n = m.frac.len();
    let b3 = m.b.powi(3) * e.sg;
    let (mut val, mut pakai1) = (vec![0.0; n], vec![0u8; n]);
    for q in 0..n {
        let (f, g) = (m.frac[q], m.grade[q]);
        let ok = g >= e.cutoff && f.is_finite();
        let v1 = if ok { (if f.is_nan() { 0.0 } else { f }) * ((if g.is_nan() { 0.0 } else { g }) * rev - e.proses - e.d_ore) } else { 0.0 };
        pakai1[q] = (v1 >= 0.0) as u8;
        let tb = e.tambang_k.as_ref().map_or(e.tambang, |t| t[q % m.nz]);
        val[q] = if inpit[q] != 0 { 0.0 } else { b3 * (v1.max(0.0) - tb) };
    }
    Nilai { val, pakai1 }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Statistik {
    pub tot: f64,
    pub ore: f64,
    pub kadar: f64,
    pub logam_g: f64,
    pub limbah: f64,
    pub sr: f64,
    pub nilai: f64,
    pub n: usize,
}

pub fn statistik(add: &[u8], m: &Model, e: &EkonM, nb: &Nilai) -> Statistik {
    let ton = m.b.powi(3) * e.sg;
    let (mut ore, mut gm, mut n, mut nil) = (0.0, 0.0, 0usize, 0.0);
    for q in 0..add.len() {
        if add[q] == 0 {
            continue;
        }
        n += 1;
        nil += nb.val[q];
        if nb.pakai1[q] == 0 {
            continue;
        }
        let g1 = if m.grade[q].is_nan() { 0.0 } else { m.grade[q] };
        let f = if m.frac[q].is_nan() { 0.0 } else { m.frac[q] };
        if g1 >= e.cutoff {
            let o = ton * f;
            ore += o;
            gm += o * g1;
        }
    }
    let tot = n as f64 * ton;
    let limbah = tot - ore;
    Statistik { tot, ore, kadar: gm / ore.max(1.0), logam_g: gm, limbah, sr: limbah / e.sg / ore.max(1.0), nilai: nil, n }
}

// ---------------------------------------------------------------- Pemecah
/// Pola: satu untuk semua level, atau per level k (indeks ke daftar pola).
pub enum Pola {
    Satu(Vec<(i32, i32, i32)>),
    PerLevel { p: Vec<Vec<(i32, i32, i32)>>, k: Vec<usize> },
}

struct Busur {
    a: Vec<usize>,
    b: Vec<usize>,
    tepi: Vec<u8>,
    n: usize,
}

fn busur(m: &Model, keep: &[u8], sumber: &[u8], pola: &Pola, larang_tepi: bool) -> Busur {
    let (nx, ny, nz) = (m.nx, m.ny, m.nz);
    let n = nx * ny * nz;
    let mut node = vec![-1i64; n];
    let mut cnt = 0usize;
    for q in 0..n {
        if keep[q] != 0 {
            node[q] = cnt as i64;
            cnt += 1;
        }
    }
    let mut tepi = vec![0u8; n];
    let (mut a, mut bb) = (Vec::new(), Vec::new());
    let mut satu = |i: usize, j: usize, k: usize, dx: i32, dy: i32, dz: i32, tepi: &mut Vec<u8>| {
        let q = (i * ny + j) * nz + k;
        if !(keep[q] != 0 && sumber[q] != 0) {
            return;
        }
        let (i2, j2, k2) = (i as i32 + dx, j as i32 + dy, k as i32 + dz);
        let dxy = i2 >= 0 && (i2 as usize) < nx && j2 >= 0 && (j2 as usize) < ny;
        if k2 as usize >= nz {
            return;
        }
        if !dxy {
            if larang_tepi {
                tepi[q] = 1;
            }
            return;
        }
        let b = node[(i2 as usize * ny + j2 as usize) * nz + k2 as usize];
        if b >= 0 {
            a.push(node[q] as usize);
            bb.push(b as usize);
        }
    };
    match pola {
        Pola::PerLevel { p, k: kk } => {
            for k in 0..nz {
                for &(dx, dy, dz) in &p[kk[k]] {
                    for i in 0..nx {
                        for j in 0..ny {
                            satu(i, j, k, dx, dy, dz, &mut tepi);
                        }
                    }
                }
            }
        }
        Pola::Satu(p) => {
            for &(dx, dy, dz) in p {
                for i in 0..nx {
                    for j in 0..ny {
                        for k in 0..nz {
                            satu(i, j, k, dx, dy, dz, &mut tepi);
                        }
                    }
                }
            }
        }
    }
    Busur { a, b: bb, tepi, n: cnt }
}

pub struct Pemecah<'a> {
    pub n: usize,
    pub keep: Vec<u8>,
    pub terlarang: Vec<u8>,
    pub layak: bool,
    mk: &'a Masker,
    ids: Vec<usize>,
    v: Vec<f64>,
    r: Busur,
    lt: bool,
}

#[derive(Debug)]
pub struct GalatSkala;

pub fn pemecah<'a>(m: &Model, mk: &'a Masker, nb: &Nilai, pola: &Pola, larang_tepi: bool, skala: f64) -> Result<Pemecah<'a>, GalatSkala> {
    let n = mk.air.len();
    let keep: Vec<u8> = mk.air.iter().map(|&a| (a == 0) as u8).collect();
    let src: Vec<u8> = (0..n).map(|q| (keep[q] != 0 && mk.inpit[q] == 0) as u8).collect();
    let r = busur(m, &keep, &src, pola, larang_tepi);
    let nn = r.n;
    let ids: Vec<usize> = (0..n).filter(|&q| keep[q] != 0).collect();
    let mut terlarang = vec![0u8; n];
    if larang_tepi {
        let mut bad: Vec<u8> = (0..nn).map(|v| r.tepi[ids[v]]).collect();
        loop {
            let mut baru = bad.clone();
            for e in 0..r.a.len() {
                if bad[r.b[e]] != 0 {
                    baru[r.a[e]] = 1;
                }
            }
            if baru == bad {
                break;
            }
            bad = baru;
        }
        for v in 0..nn {
            if bad[v] != 0 {
                terlarang[ids[v]] = 1;
            }
        }
    }
    let (mut sp, mut sn, mut mx) = (0.0f64, 0.0f64, 0.0f64);
    let mut v = vec![0.0; nn];
    for k in 0..nn {
        v[k] = r_he(nb.val[ids[k]] / skala);
        if v[k] > 0.0 {
            sp += v[k];
        } else {
            sn -= v[k];
        }
        mx = mx.max(v[k].abs());
    }
    if sp.min(sn) >= INF || mx >= INF {
        return Err(GalatSkala);
    }
    Ok(Pemecah { n: nn, keep, terlarang, layak: true, mk, ids, v, r, lt: larang_tepi })
}

impl Pemecah<'_> {
    pub fn selesaikan(&mut self, paksa: Option<&[u8]>, larang: Option<&[u8]>) -> Vec<u8> {
        let n = self.n;
        let (s, t) = (n, n + 1);
        let (mut u, mut w, mut c) = (Vec::new(), Vec::new(), Vec::new());
        for k in 0..n {
            if self.v[k] > 0.0 {
                u.push(s);
                w.push(k);
                c.push(self.v[k]);
            } else if self.v[k] < 0.0 {
                u.push(k);
                w.push(t);
                c.push(-self.v[k]);
            }
        }
        for k in 0..n {
            let q = self.ids[k];
            let f = self.mk.inpit[q] != 0 || paksa.is_some_and(|p| p[q] != 0);
            if f {
                u.push(s);
                w.push(k);
                c.push(INF);
            } else if larang.is_some_and(|l| l[q] != 0) || (self.lt && self.r.tepi[q] != 0) {
                u.push(k);
                w.push(t);
                c.push(INF);
            }
        }
        for e in 0..self.r.a.len() {
            u.push(self.r.a[e]);
            w.push(self.r.b[e]);
            c.push(INF);
        }
        let (flow, reach) = maxflow(n + 2, &u, &w, &c, s, t);
        self.layak = flow >= 0.0 && flow < INF;
        let nq = self.mk.air.len();
        let mut out = vec![0u8; nq];
        for k in 0..n {
            let q = self.ids[k];
            if reach[k] != 0 && self.mk.inpit[q] == 0 && self.mk.air[q] == 0 {
                out[q] = 1;
            }
        }
        if let Some(p) = paksa {
            for q in 0..nq {
                if p[q] != 0 && self.keep[q] != 0 && self.mk.inpit[q] == 0 && out[q] == 0 {
                    self.layak = false;
                    break;
                }
            }
        }
        out
    }
}

// ---------------------------------------------------------------- pencarian lantai
pub struct ParLantai<'a> {
    pub cakram: Vec<(i32, i32)>,
    pub sr_maks: f64,
    pub min_ore: usize,
    pub maks_iter: usize,
    pub simpan_mask: bool,
    pub prog: Option<&'a mut dyn FnMut(f64)>,
}

#[derive(Clone, Debug)]
pub struct Kandidat {
    pub rl: f64,
    pub komp: i32,
    pub sel: usize,
    pub st: Statistik,
    pub mask: Option<Vec<u8>>,
}

pub struct HasilLantai {
    /// indeks kandidat terbaik di `kand` (sesudah diurutkan)
    pub terbaik: Option<usize>,
    pub kand: Vec<Kandidat>,
}

pub fn cari_lantai(m: &Model, e: &EkonM, nb: &Nilai, pm: &mut Pemecah, mk: &Masker, wil: &[u8], par: &mut ParLantai) -> HasilLantai {
    let (nx, ny, nz, b) = (m.nx, m.ny, m.nz, m.b);
    let a2 = nx * ny;
    let n = a2 * nz;
    let se = par.cakram.clone();
    let lay = |mm: &[u8], k: usize| -> Vec<u8> { (0..a2).map(|q2| mm[q2 * nz + k]).collect() };
    let mut terbaik: Option<usize> = None;
    let mut kand: Vec<Kandidat> = Vec::new();
    for k in 0..nz {
        if let Some(p) = par.prog.as_mut() {
            p(k as f64 / nz as f64);
        }
        let l = m.zc[k] - b / 2.0;
        let ter = lay(&mk.terbuka, k);
        let ai = lay(&mk.air, k);
        let tl = lay(&pm.terlarang, k);
        let mut ore_l = vec![0u8; a2];
        let mut no = 0;
        for q2 in 0..a2 {
            ore_l[q2] = (nb.val[q2 * nz + k] > 0.0 && wil[q2] != 0 && ter[q2] == 0 && ai[q2] == 0) as u8;
            no += ore_l[q2] as usize;
        }
        if no < par.min_ore {
            continue;
        }
        let mut cand = dil(&ore_l, nx, ny, &se);
        for q2 in 0..a2 {
            cand[q2] = (cand[q2] != 0 && wil[q2] != 0 && ai[q2] == 0 && ter[q2] == 0 && tl[q2] == 0) as u8;
        }
        let u: Vec<u8> = (0..a2).map(|q2| (cand[q2] != 0 || ter[q2] != 0) as u8).collect();
        let op = opn(&u, nx, ny, &se);
        for q2 in 0..a2 {
            cand[q2] = (op[q2] != 0 && cand[q2] != 0) as u8;
        }
        let (lbl, lbn) = label(&cand, &[nx, ny]);
        for cc in 1..=lbn {
            let mut lantai = vec![0u8; a2];
            let (mut nl, mut no2) = (0, 0);
            for q2 in 0..a2 {
                if lbl[q2] == cc {
                    lantai[q2] = 1;
                    nl += 1;
                    if ore_l[q2] != 0 {
                        no2 += 1;
                    }
                }
            }
            if no2 < par.min_ore {
                continue;
            }
            let mut paksa = vec![0u8; n];
            let mut kerucut = vec![0u8; n];
            for q2 in 0..a2 {
                if lantai[q2] != 0 {
                    paksa[q2 * nz + k] = 1;
                }
            }
            let mut cur = lantai.clone();
            for kk in k..nz {
                for q2 in 0..a2 {
                    if cur[q2] != 0 {
                        kerucut[q2 * nz + kk] = 1;
                    }
                }
                cur = dil(&cur, nx, ny, &CR);
            }
            let mut larang = vec![0u8; n];
            for q2 in 0..a2 {
                for kk in 0..nz {
                    let q = q2 * nz + kk;
                    let mut x = (!(wil[q2] != 0 || mk.inpit[q] != 0) && kerucut[q] == 0) || m.zc[kk] < l;
                    if kk == k && lantai[q2] == 0 && mk.inpit[q] == 0 {
                        x = true;
                    }
                    larang[q] = x as u8;
                }
            }
            let mut layak = true;
            let mut add = Vec::new();
            for _ in 0..par.maks_iter {
                add = pm.selesaikan(Some(&paksa), Some(&larang));
                if !pm.layak {
                    layak = false;
                    break;
                }
                let (l3, n3) = label(&add, &[nx, ny, nz]);
                let mut buruk = vec![0u8; n];
                let mut kmin = vec![1_000_000_000usize; n3 as usize + 1];
                let mut kena_p = vec![false; n3 as usize + 1];
                for q in 0..n {
                    let c = l3[q] as usize;
                    if c == 0 {
                        continue;
                    }
                    let kq = q % nz;
                    if kq < kmin[c] {
                        kmin[c] = kq;
                    }
                    if paksa[q] != 0 {
                        kena_p[c] = true;
                    }
                }
                let mut op_cache: HashMap<usize, Vec<u8>> = HashMap::new();
                let mut ada = false;
                for c in 1..=n3 as usize {
                    let kk = kmin[c];
                    if kena_p[c] && kk == k {
                        continue;
                    }
                    let op2 = op_cache.entry(kk).or_insert_with(|| {
                        let reg: Vec<u8> = (0..a2).map(|q2| (mk.terbuka[q2 * nz + kk] != 0 || add[q2 * nz + kk] != 0) as u8).collect();
                        opn(&reg, nx, ny, &se)
                    });
                    for q2 in 0..a2 {
                        let q = q2 * nz + kk;
                        if l3[q] as usize == c && op2[q2] == 0 {
                            buruk[q] = 1;
                            ada = true;
                        }
                    }
                }
                if !ada {
                    break;
                }
                for q in 0..n {
                    if buruk[q] != 0 && paksa[q] == 0 && kerucut[q] == 0 {
                        larang[q] = 1;
                    }
                }
            }
            if !layak {
                continue;
            }
            let st = statistik(&add, m, e, nb);
            let idx = kand.len();
            let lebih = st.sr < par.sr_maks && st.ore > 0.0 && terbaik.is_none_or(|t| st.nilai > kand[t].st.nilai);
            kand.push(Kandidat { rl: l, komp: cc, sel: nl, st, mask: if par.simpan_mask || lebih { Some(add) } else { None } });
            if lebih {
                if let Some(t) = terbaik
                    && !par.simpan_mask
                {
                    kand[t].mask = None;
                }
                terbaik = Some(idx);
            }
        }
    }
    // urut nilai turun (stabil, seperti Array.sort V8); lacak indeks terbaik
    let mut ix: Vec<usize> = (0..kand.len()).collect();
    ix.sort_by(|&p, &q| kand[q].st.nilai.partial_cmp(&kand[p].st.nilai).unwrap_or(std::cmp::Ordering::Equal));
    let terbaik = terbaik.map(|t| ix.iter().position(|&x| x == t).unwrap());
    let mut kk: Vec<Option<Kandidat>> = kand.into_iter().map(Some).collect();
    let kand = ix.iter().map(|&i| kk[i].take().unwrap()).collect();
    HasilLantai { terbaik, kand }
}

// ---------------------------------------------------------------- run
pub struct OpsiRun {
    pub ang: f64,
    pub ang_k: Option<Vec<f64>>,
    pub level: f64,
    pub w: f64,
    pub sr: f64,
    pub top: usize,
    pub rf: Vec<f64>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ShellOut {
    pub rf: f64,
    pub kosong: bool,
    pub rl: f64,
    pub komp: i32,
    pub sel: usize,
    pub ton: f64,
    pub ore: f64,
    pub g: f64,
    pub wv: f64,
    pub sr: f64,
    pub val: f64,
    /// sel voxel dalam indeks Pit Studio c = (k·ny + j)·nx + i, urut naik
    pub cells: Vec<usize>,
}

pub struct HasilRun {
    pub kand: Vec<ShellOut>,
    pub best: i64,
    pub n_kand: usize,
    pub nodes: usize,
    pub skala: f64,
    pub shell: Vec<ShellOut>,
}

pub fn run(v: &Voxel, g: &Kisi, ec: &Ekon, o: &OpsiRun, mut prog: Option<&mut dyn FnMut(f64, &str)>) -> HasilRun {
    let e = EkonM {
        harga: ec.price,
        recovery: ec.rec,
        cutoff: ec.cut,
        proses: ec.proc_,
        tambang: ec.mine,
        sg: ec.sgc,
        d_ore: ec.d_ore,
        tambang_k: ec.mine_k.clone(),
    };
    let m = model(v, g, ec.sgc);
    let mk = masker(&m);
    let nb = nilai(&m, &e, &mk.inpit);
    let lvl = if o.level > 0.0 { o.level } else { 1.0 };
    let pola = match &o.ang_k {
        Some(ak) => {
            let mut key: Vec<f64> = Vec::new();
            let mut p = Vec::new();
            let mut kk = vec![0usize; m.nz];
            for k in 0..m.nz {
                let a = js_round(ak[k] * 10.0) / 10.0;
                let x = match key.iter().position(|&y| y == a) {
                    Some(x) => x,
                    None => {
                        key.push(a);
                        p.push(pola_lereng(a, m.b, lvl));
                        key.len() - 1
                    }
                };
                kk[k] = x;
            }
            Pola::PerLevel { p, k: kk }
        }
        None => Pola::Satu(pola_lereng(o.ang, m.b, lvl)),
    };
    let pem = |nb2: &Nilai| -> (f64, usize) {
        // cari skala terkecil yang muat (10, 100, …)
        let mut sk = 10.0;
        loop {
            match pemecah(&m, &mk, nb2, &pola, true, sk) {
                Ok(p) => return (sk, p.n),
                Err(_) => {
                    if sk > 1e9 {
                        panic!("skala");
                    }
                    sk *= 10.0;
                }
            }
        }
    };
    let mut rfs = o.rf.clone();
    rfs.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let np = 1 + rfs.iter().filter(|r| (*r - 1.0).abs() > 1e-9).count();
    let mut pas = 0usize;
    let (skala, _) = pem(&nb);
    let mut pm = pemecah(&m, &mk, &nb, &pola, true, skala).unwrap();
    let (nx, ny, nz) = (m.nx, m.ny, m.nz);
    let mut wil = vec![0u8; nx * ny];
    for i in 0..nx {
        for j in 0..ny {
            wil[i * ny + j] = g.wil[j * nx + i];
        }
    }
    let r = {
        let mut cb = |f: f64| {
            if let Some(p) = prog.as_mut() {
                p((pas as f64 + f) / np as f64, "harga dasar");
            }
        };
        let mut par = ParLantai { cakram: cakram_lantai(o.w, m.b), sr_maks: o.sr, min_ore: 2, maks_iter: 10, simpan_mask: true, prog: Some(&mut cb) };
        cari_lantai(&m, &e, &nb, &mut pm, &mk, &wil, &mut par)
    };
    pas += 1;
    let flat = |mm: &[u8]| -> Vec<usize> {
        let mut c = Vec::new();
        for k in 0..nz {
            for j in 0..ny {
                for i in 0..nx {
                    if mm[(i * ny + j) * nz + k] != 0 {
                        c.push((k * ny + j) * nx + i);
                    }
                }
            }
        }
        c
    };
    let top = if o.top > 0 { o.top } else { 10 };
    let t = &r.kand[..r.kand.len().min(top)];
    let out: Vec<ShellOut> = t
        .iter()
        .map(|kd| ShellOut {
            rf: 1.0,
            kosong: false,
            rl: kd.rl,
            komp: kd.komp,
            sel: kd.sel,
            ton: kd.st.tot,
            ore: kd.st.ore,
            g: kd.st.kadar,
            wv: kd.st.limbah / e.sg,
            sr: kd.st.sr,
            val: kd.st.nilai,
            cells: flat(kd.mask.as_ref().unwrap()),
        })
        .collect();
    let best = r.terbaik.filter(|&b| b < t.len()).map_or(-1, |b| b as i64);
    let mut shell = Vec::new();
    let mut uni: Option<Vec<u8>> = None;
    for &rf in &rfs {
        let ter_mask: Option<(Vec<u8>, usize)> = if (rf - 1.0).abs() < 1e-9 {
            r.terbaik.and_then(|b| r.kand[b].mask.clone().map(|mm| (mm, r.kand[b].sel)))
        } else {
            let mut e2 = e.clone();
            e2.harga = e.harga * rf;
            let nb2 = nilai(&m, &e2, &mk.inpit);
            let (sk2, _) = pem(&nb2);
            let mut pm2 = pemecah(&m, &mk, &nb2, &pola, true, sk2).unwrap();
            let lab = format!("RF {}", crate::js::to_fixed(rf, 2));
            let mut cb = |f: f64| {
                if let Some(p) = prog.as_mut() {
                    p((pas as f64 + f) / np as f64, &lab);
                }
            };
            let mut par = ParLantai { cakram: cakram_lantai(o.w, m.b), sr_maks: o.sr, min_ore: 2, maks_iter: 10, simpan_mask: false, prog: Some(&mut cb) };
            let h = cari_lantai(&m, &e2, &nb2, &mut pm2, &mk, &wil, &mut par);
            pas += 1;
            h.terbaik.and_then(|b| h.kand[b].mask.clone().map(|mm| (mm, h.kand[b].sel)))
        };
        let Some((mask, sel)) = ter_mask else {
            shell.push(ShellOut { rf, kosong: true, rl: f64::NAN, komp: 0, sel: 0, ton: 0.0, ore: 0.0, g: 0.0, wv: 0.0, sr: 0.0, val: 0.0, cells: Vec::new() });
            continue;
        };
        match uni.as_mut() {
            None => uni = Some(mask),
            Some(u) => {
                for q in 0..u.len() {
                    if mask[q] != 0 {
                        u[q] = 1;
                    }
                }
            }
        }
        let u = uni.as_ref().unwrap();
        let st = statistik(u, &m, &e, &nb);
        let mut kb = nz;
        for q in 0..u.len() {
            if u[q] != 0 && q % nz < kb {
                kb = q % nz;
            }
        }
        shell.push(ShellOut {
            rf,
            kosong: false,
            rl: m.zc[kb] - m.b / 2.0,
            komp: 0,
            sel,
            ton: st.tot,
            ore: st.ore,
            g: st.kadar,
            wv: st.limbah / e.sg,
            sr: st.sr,
            val: st.nilai,
            cells: flat(u),
        });
    }
    if let Some(p) = prog.as_mut() {
        p(1.0, "selesai");
    }
    HasilRun { kand: out, best, n_kand: r.kand.len(), nodes: pm.n, skala, shell }
}

// ---------------------------------------------------------------- penyiapan dari project (a99c pshGrid, a100 pshPRf / pshMineK / pshEc)
/// Isian jendela Optimasi pit shell (`pshP`).
#[derive(Clone, Debug)]
pub struct Isian {
    pub price: f64,
    /// recovery 0–1
    pub rec: f64,
    pub cut: f64,
    pub proc_: f64,
    pub mine: f64,
    pub sgc: f64,
    pub ang: f64,
    pub w: f64,
    pub sr: f64,
    /// ukuran voxel
    pub b: f64,
    /// kedalaman tambahan di bawah lantai pit eksisting
    pub d: f64,
    pub level: f64,
    /// kaji ulang (pit final boleh mengecil: kolom pit = topografi)
    pub ulang: bool,
    /// tambahan biaya USD/t ore
    pub mo: f64,
    /// kenaikan biaya tambang USD/t per 10 m di bawah RL acuan
    pub mz: f64,
    /// RL acuan (NaN = puncak topografi)
    pub mr: f64,
    pub rf: Option<(f64, f64, f64)>,
}

/// isian bawaan = formulir Pit Studio HTML
impl Default for Isian {
    fn default() -> Self {
        Isian {
            price: 3000.0,
            rec: 0.8,
            cut: 0.5,
            proc_: 25.0,
            mine: 3.0,
            sgc: 2.7,
            ang: 45.0,
            w: 25.0,
            sr: 4.0,
            b: 5.0,
            d: 60.0,
            level: 1.0,
            ulang: false,
            mo: 0.0,
            mz: 0.0,
            mr: f64::NAN,
            rf: None,
        }
    }
}

impl Isian {
    /// Validasi seperti `pshP`.
    pub fn cek(&self) -> Result<(), String> {
        for (k, v, lo) in [("harga", self.price, 0.01), ("recovery", self.rec, 0.01), ("SG", self.sgc, 0.1), ("sudut", self.ang, 10.0), ("ukuran blok", self.b, 1.0), ("lebar lantai", self.w, 0.0), ("kedalaman", self.d, 0.0), ("level", self.level, 1.0)] {
            if !(v >= lo) {
                return Err(format!("Isian tidak sah: {k}."));
            }
        }
        if !(self.ang <= 80.0) {
            return Err("Sudut lereng 10–80°.".into());
        }
        if self.level > 6.0 {
            return Err("Level pola lereng 1–6.".into());
        }
        for (k, v) in [("cut-off", self.cut), ("biaya proses", self.proc_), ("biaya tambang", self.mine), ("SR", self.sr), ("biaya ore", self.mo), ("biaya kedalaman", self.mz)] {
            if !v.is_finite() || v < 0.0 {
                return Err(format!("Isian tidak sah: {k}."));
            }
        }
        Ok(())
    }

    /// `pshPRf`: daftar revenue factor (maks 15).
    pub fn rf_list(&self) -> Result<Vec<f64>, String> {
        let Some((r0, r1, rs)) = self.rf else { return Ok(Vec::new()) };
        if !(r0 > 0.0 && r1 >= r0 && rs > 0.0) {
            return Err("Revenue factor: \"dari\" > 0, \"sampai\" ≥ \"dari\", langkah > 0.".into());
        }
        let mut l = Vec::new();
        for i in 0.. {
            let r = js_round((r0 + i as f64 * rs) * 1000.0) / 1000.0;
            if r > r1 + 1e-9 {
                break;
            }
            l.push(r);
            if l.len() > 15 {
                return Err("Maksimum 15 shell bersarang — perbesar langkah RF atau persempit rentangnya.".into());
            }
        }
        Ok(l)
    }
}

/// `pshMineK`: biaya tambang per level k (None = rata).
pub fn mine_k(p: &Isian, g: &Kisi, zref: f64) -> Option<Vec<f64>> {
    if !(p.mz > 0.0) || !zref.is_finite() {
        return None;
    }
    Some((0..g.nz).map(|k| p.mine + p.mz * ((zref - (g.zb + (k as f64 + 0.5) * g.b)) / 10.0).max(0.0)).collect())
}

/// `pshEc`.
pub fn ekon(p: &Isian, g: &Kisi, zref: f64) -> Ekon {
    Ekon { cut: p.cut, rec: p.rec, price: p.price, proc_: p.proc_, mine: p.mine, sgc: p.sgc, d_ore: if p.mo > 0.0 { p.mo } else { 0.0 }, mine_k: mine_k(p, g, zref) }
}

/// `pshGrid`: kisi voxel dari poligon area (cincin dunia), topografi, permukaan pit eksisting dan lantai pit.
/// Kembali (kisi, RL acuan). `sudut_rl` = sudut geoteknik per RL (mode "geo"; None = sudut isian).
pub fn kisi_dari(
    p: &mut Isian,
    rings: &[Vec<[f64; 2]>],
    topo_z: &dyn Fn(f64, f64) -> f64,
    pit_z: &dyn Fn(f64, f64) -> f64,
    zf: f64,
    sudut_rl: Option<&dyn Fn(f64) -> f64>,
) -> Result<(Kisi, Option<Vec<f64>>, f64), String> {
    let (mut x0, mut x1, mut y0, mut y1) = (1e18f64, -1e18f64, 1e18f64, -1e18f64);
    for r in rings {
        for q in r {
            x0 = x0.min(q[0]);
            x1 = x1.max(q[0]);
            y0 = y0.min(q[1]);
            y1 = y1.max(q[1]);
        }
    }
    let b = p.b;
    if !zf.is_finite() {
        return Err("Lantai pit eksisting tidak ditemukan.".into());
    }
    let mut ztop = -1e18f64;
    for r in rings {
        for q in r {
            let t = topo_z(q[0], q[1]);
            if t.is_finite() {
                ztop = ztop.max(t);
            }
        }
    }
    let t = topo_z((x0 + x1) / 2.0, (y0 + y1) / 2.0);
    if t.is_finite() {
        ztop = ztop.max(t);
    }
    if !(ztop > -1e17) {
        return Err("Poligon area tidak menutup topografi.".into());
    }
    let zb = zf - (p.d / b).ceil() * b;
    let mut ang_max = p.ang;
    if let Some(sr) = sudut_rl {
        // pshAngGeo
        let (mut mn, mut mx) = (90f64, 0f64);
        let st = ((ztop - zb) / 400.0).max(0.5);
        let mut z = zb;
        while z <= ztop + 1e-9 {
            let a = sr(z);
            mn = mn.min(a);
            mx = mx.max(a);
            z += st;
        }
        if mn > mx {
            mn = sr(zb);
            mx = mn;
        }
        p.ang = mn;
        ang_max = mx;
    }
    let _ = ang_max;
    let buf = (((ztop - zb) / jsmath::tan(p.ang * std::f64::consts::PI / 180.0) / b) + 1.0).ceil() * b;
    x0 = ((x0 - buf) / b).floor() * b;
    y0 = ((y0 - buf) / b).floor() * b;
    x1 += buf;
    y1 += buf;
    let nx = ((x1 - x0) / b).ceil() as usize;
    let ny = ((y1 - y0) / b).ceil() as usize;
    if nx * ny > 2_500_000 {
        return Err(format!("Area terlalu luas untuk ukuran blok {b} m ({} kolom) — perbesar ukuran blok hitung.", nx * ny));
    }
    let a = nx * ny;
    let (mut topo, mut pit, mut wil) = (vec![0.0; a], vec![0.0; a], vec![0u8; a]);
    for j in 0..ny {
        for i in 0..nx {
            let c = j * nx + i;
            let (x, y) = (x0 + (i as f64 + 0.5) * b, y0 + (j as f64 + 0.5) * b);
            let t = topo_z(x, y);
            topo[c] = if t.is_finite() { t } else { -1e30 };
            pit[c] = if t.is_finite() {
                let s = pit_z(x, y);
                // Math.min(t, NaN) = NaN di JS
                if s.is_nan() { f64::NAN } else { t.min(s) }
            } else {
                f64::NAN
            };
            wil[c] = rings.iter().any(|r| crate::laporan_bm::in_poly([x, y], r)) as u8;
            if t.is_finite() {
                ztop = ztop.max(t);
            }
        }
    }
    let nz = ((ztop - zb) / b).ceil() as usize + 1;
    if a * nz > 40_000_000 {
        return Err(format!("Grid voxel terlalu besar ({}) — perbesar ukuran blok atau kurangi kedalaman.", a * nz));
    }
    let ang_k = sudut_rl.map(|sr| (0..nz).map(|k| sr(zb + (k as f64 + 0.5) * b)).collect());
    let zref = if p.mr.is_finite() { p.mr } else { ztop };
    if p.ulang {
        pit = topo.iter().map(|&t| if t > -1e29 { t } else { f64::NAN }).collect();
    }
    Ok((Kisi { x0, y0, zb, nx, ny, nz, b, topo, pit, wil }, ang_k, zref))
}

/// `pshSudutRL` dari parameter geoteknik (tinggi H, muka a = H/tan, berm B, jumlah bench antar-jalan N).
pub fn sudut_rl(h: f64, a: f64, berm: f64, n: f64) -> f64 {
    let n = n.max(1.0);
    (jsmath::atan2(n * h, n * a + berm) * 180.0 / std::f64::consts::PI).clamp(10.0, 80.0)
}

/// Ringkasan shell pada tonase blok sebenarnya (`pshNilaiA`).
#[derive(Clone, Copy, Debug, Default)]
pub struct NilaiA {
    pub ton: f64,
    pub ore: f64,
    pub g: f64,
    pub sr: f64,
    pub val: f64,
}

pub fn nilai_a(v: &Voxel, g: &Kisi, p: &Isian, mk: Option<&[f64]>, cells: &[usize]) -> NilaiA {
    let rv = p.rec * p.price / 31.1035;
    let po = p.proc_ + p.mo;
    let a = g.nx * g.ny;
    let (mut ton, mut ore, mut met, mut wv, mut val) = (0.0, 0.0, 0.0, 0.0, 0.0);
    for &q in cells {
        ton += v.ton[q];
        ore += v.ore[q];
        met += v.met[q];
        wv += v.wv[q];
        let kq = mk.map_or(p.mine, |k| k[q / a]);
        val += v.met[q] * rv - v.ore[q] * po - v.ton[q] * kq;
    }
    NilaiA { ton, ore, g: if ore > 0.0 { met / ore } else { 0.0 }, sr: if ore > 0.0 { wv / ore } else { f64::INFINITY }, val }
}

/// Lantai shell per kolom (RL dasar sel terendah; NaN = kolom tidak tersentuh) — dasar gambar 3D.
pub fn lantai_kolom(g: &Kisi, cells: &[usize]) -> Vec<f64> {
    let a = g.nx * g.ny;
    let mut z = vec![f64::NAN; a];
    for &q in cells {
        let (k, c2) = (q / a, q % a);
        let zz = g.zb + k as f64 * g.b;
        if !(z[c2] <= zz) {
            z[c2] = zz;
        }
    }
    z
}

/// `pshPermukaan(R,s)` a99c: permukaan pit shell per kolom = min(pit eksisting / topo, alas sel shell teratas-terdalam) dan
/// tanda kolom yang disentuh shell
pub fn permukaan_shell(g: &Kisi, cells: &[usize]) -> (Vec<f64>, Vec<bool>) {
    let a = g.nx * g.ny;
    let mut tg = vec![false; a];
    let mut kmin = vec![1_000_000_000usize; a];
    for &c in cells {
        let (k, c2) = (c / a, c % a);
        tg[c2] = true;
        if k < kmin[c2] {
            kmin[c2] = k;
        }
    }
    let z = (0..a)
        .map(|c2| {
            let p = if g.pit[c2].is_finite() { g.pit[c2] } else if g.topo[c2] > -1e29 { g.topo[c2] } else { f64::NAN };
            let q = g.zb + kmin[c2] as f64 * g.b;
            // Math.min: NaN menular
            if !tg[c2] { p } else if p.is_nan() { f64::NAN } else { p.min(q) }
        })
        .collect();
    (z, tg)
}

/// Permukaan pit shell berwarna nilai kolom (a100 `pshSurf`): titik di pusat kolom (dunia, sudah + 0,3 m), warna per titik,
/// segitiga, dan skala warna `sk` = persentil 95 |nilai kolom| (USD/m²).
pub struct PermukaanNilai {
    pub sk: f64,
    pub pos: Vec<[f64; 3]>,
    pub col: Vec<[f64; 3]>,
    pub idx: Vec<u32>,
}

pub fn permukaan_nilai(v: &Voxel, g: &Kisi, p: &Isian, mk: Option<&[f64]>, cells: &[usize]) -> PermukaanNilai {
    let (nx, ny, b) = (g.nx, g.ny, g.b);
    let a = nx * ny;
    let (z, tg) = permukaan_shell(g, cells);
    let (rv, po) = (p.rec * p.price / 31.1035, p.proc_ + p.mo);
    let mut vc = vec![0.0; a];
    for &q in cells.iter().filter(|_| !v.ton.is_empty()) {
        vc[q % a] += v.met[q] * rv - v.ore[q] * po - v.ton[q] * mk.map_or(p.mine, |k| k[q / a]);
    }
    let mut ab: Vec<f64> = (0..a).filter(|&c| tg[c]).map(|c| (vc[c] / (b * b)).abs()).collect();
    ab.sort_by(f64::total_cmp);
    let sk = if ab.is_empty() { 1.0 } else { ab[(ab.len() - 1).min((ab.len() as f64 * 0.95).floor() as usize)].max(1e-9) };
    // kolom shell + kolom yang sudah tergali (pit eksisting)
    let ex: Vec<bool> = (0..a).map(|c| tg[c] || (z[c].is_finite() && g.topo[c] > -1e29 && z[c] < g.topo[c] - 0.1)).collect();
    const C0: [f64; 3] = [239.0, 239.0, 239.0];
    const CP: [f64; 3] = [37.0, 125.0, 224.0];
    const CN: [f64; 3] = [236.0, 70.0, 71.0];
    let mut vid = vec![u32::MAX; a];
    let mut o = PermukaanNilai { sk, pos: Vec::new(), col: Vec::new(), idx: Vec::new() };
    for j in 0..ny.saturating_sub(1) {
        for i in 0..nx.saturating_sub(1) {
            let k = [j * nx + i, j * nx + i + 1, (j + 1) * nx + i, (j + 1) * nx + i + 1];
            if !k.iter().any(|&c| ex[c]) || !k.iter().all(|&c| z[c].is_finite()) {
                continue;
            }
            let id = k.map(|c| {
                if vid[c] == u32::MAX {
                    vid[c] = o.pos.len() as u32;
                    let (ci, cj) = (c % nx, c / nx);
                    o.pos.push([g.x0 + (ci as f64 + 0.5) * b, g.y0 + (cj as f64 + 0.5) * b, z[c] + 0.3]);
                    let t = if tg[c] { (vc[c] / (b * b) / sk).clamp(-1.0, 1.0) } else { 0.0 };
                    let (e, u) = (if t >= 0.0 { CP } else { CN }, t.abs());
                    o.col.push([0, 1, 2].map(|d| (C0[d] + (e[d] - C0[d]) * u) / 255.0));
                }
                vid[c]
            });
            o.idx.extend_from_slice(&[id[0], id[1], id[3], id[0], id[3], id[2]]);
        }
    }
    o
}

/// Warna garis crest shell bersarang (`pshRamp`): oranye muda (RF terkecil) → tua.
pub fn warna_rf(t: f64) -> [u8; 3] {
    let (a, b) = ([248.0, 185.0, 143.0], [166.0, 64.0, 12.0]);
    [0, 1, 2].map(|d| (a[d] + (b[d] - a[d]) * t + 0.5f64).floor() as u8)
}

/// `pshCellsPoly(list,g,grow)`: gabungan bujur sangkar kolom (i, j), diperbesar `grow`
pub fn sel_poligon(kl: &crate::desain::klip::Kl, g: &Kisi, list: &[(usize, usize)], grow: f64) -> crate::clipper::Paths {
    if list.is_empty() {
        return Vec::new();
    }
    let b = g.b;
    let p: crate::clipper::Paths = list
        .iter()
        .map(|&(i, j)| {
            let (x, y) = (g.x0 + i as f64 * b, g.y0 + j as f64 * b);
            kl.to_c(&[[x, y], [x + b, y], [x + b, y + b], [x, y + b]])
        })
        .collect();
    let u = kl.c_bool(&p, &Vec::new(), crate::clipper::ClipType::Union);
    if grow != 0.0 { kl.c_off(&u, grow) } else { u }
}

/// hasil `pshLantaiShell`: poligon lantai (cincin dunia, luas) terurut luas menurun, RL lantai, jumlah kolom
pub struct LantaiShell {
    pub p: Vec<(Vec<[f64; 2]>, f64)>,
    pub zf: f64,
    pub n: usize,
}

/// `pshLantaiShell(R,s)` a100: lantai = kolom terdalam permukaan pit shell (di tempat yang digali), poligon dihaluskan
/// (closing B/2, Lighten 0,3 B) — dasar "Pit final dari lantai shell"
pub fn lantai_shell(kl: &crate::desain::klip::Kl, g: &Kisi, cells: &[usize]) -> LantaiShell {
    let (nx, a, b) = (g.nx, g.nx * g.ny, g.b);
    let (z, tg) = permukaan_shell(g, cells);
    let mut zm = f64::INFINITY;
    for c in 0..a {
        if !z[c].is_finite() {
            continue;
        }
        let ex = tg[c] || (g.topo[c] > -1e29 && z[c] < g.topo[c] - 0.1);
        if ex && z[c] < zm {
            zm = z[c];
        }
    }
    if !zm.is_finite() {
        return LantaiShell { p: Vec::new(), zf: f64::NAN, n: 0 };
    }
    let foot: Vec<(usize, usize)> = (0..a).filter(|&c| z[c].is_finite() && z[c] <= zm + 0.01).map(|c| (c % nx, c / nx)).collect();
    let u = sel_poligon(kl, g, &foot, 0.01);
    let u = kl.c_off(&kl.c_off(&u, b * 0.5), -b * 0.5);
    let u = crate::clipper::js_lighten_paths(&u, b * 0.3 * crate::desain::klip::CS);
    let mut p: Vec<(Vec<[f64; 2]>, f64)> = u
        .iter()
        .filter(|r| crate::desain::klip::c_area(r).abs() > b * b)
        .map(|r| (kl.ring_of(r), crate::desain::klip::c_area(r).abs()))
        .collect();
    p.sort_by(|x, y| y.1.partial_cmp(&x.1).unwrap());
    LantaiShell { p, zf: zm, n: foot.len() }
}
