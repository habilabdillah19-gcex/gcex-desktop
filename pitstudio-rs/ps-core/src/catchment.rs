//! Catchment area (tahap 15) — port `ctCalc` a97 Pit Studio HTML 0.1.39: grid elevasi (Float32), priority-flood dari tepi data
//! (elevasi tumpah + jalan keluar), cekungan (nyata bila lebih dalam dari batas isi), arah aliran D8, akumulasi aliran
//! (urutan topologis), alur air (ambang), catchment per titik keluaran pilihan / cekungan nyata / alur keluar tepi, luas & volume
//! limpasan (C × hujan × luas). Baris raster j dihitung dari ATAS (y = y1 − (j + ½)·sel).

/// Antrean prioritas `ctHeap`: kunci = elevasi lalu urutan masuk (biner, perilaku tukar identik dengan JS).
struct Heap {
    h: Vec<(f32, u64, usize)>,
    n: u64,
}

impl Heap {
    fn new() -> Self {
        Heap { h: Vec::new(), n: 0 }
    }
    fn less(&self, a: usize, b: usize) -> bool {
        let (x, y) = (&self.h[a], &self.h[b]);
        x.0 < y.0 || (x.0 == y.0 && x.1 < y.1)
    }
    fn push(&mut self, i: usize, k: f32) {
        self.h.push((k, self.n, i));
        self.n += 1;
        let mut c = self.h.len() - 1;
        while c > 0 {
            let p = (c - 1) >> 1;
            if self.less(c, p) {
                self.h.swap(c, p);
                c = p;
            } else {
                break;
            }
        }
    }
    fn pop(&mut self) -> usize {
        let r = self.h[0].2;
        let l = self.h.pop().unwrap();
        if !self.h.is_empty() {
            self.h[0] = l;
            let mut c = 0;
            loop {
                let a = c * 2 + 1;
                let b = a + 1;
                let mut m = c;
                if a < self.h.len() && self.less(a, m) {
                    m = a;
                }
                if b < self.h.len() && self.less(b, m) {
                    m = b;
                }
                if m == c {
                    break;
                }
                self.h.swap(c, m);
                c = m;
            }
        }
        r
    }
}

const CTD: [(i64, i64); 8] = [(1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0), (-1, -1), (0, -1), (1, -1)];

#[derive(Clone, Debug)]
pub struct Opsi {
    /// ukuran sel (0 = otomatis)
    pub cell: f64,
    /// kedalaman isi cekungan (m)
    pub fill: f64,
    /// ambang alur (sel; 0 = otomatis)
    pub thr: f64,
    /// hujan (mm)
    pub rain: f64,
    /// koefisien limpasan
    pub c: f64,
    /// titik keluaran pilihan [E, N]
    pub pts: Vec<[f64; 2]>,
}

impl Default for Opsi {
    fn default() -> Self {
        Opsi { cell: 0.0, fill: 2.0, thr: 0.0, rain: 100.0, c: 0.8, pts: Vec::new() }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Jenis {
    Titik,
    Cekung,
    Keluar,
}

#[derive(Clone, Debug)]
pub struct Catch {
    pub k: Jenis,
    pub nm: String,
    pub q: usize,
    pub dep: f64,
    pub n: usize,
    pub zlo: f64,
    pub xy: [f64; 3],
    pub area: f64,
    pub vol: f64,
    /// indeks warna (urutan luas)
    pub warna: usize,
}

#[derive(Clone, Debug)]
pub struct Alur {
    pub p: Vec<[f64; 3]>,
    pub a: f64,
}

#[derive(Clone, Debug)]
pub struct Hasil {
    /// label catchment per sel (indeks ke `c`, −1 = tidak ada)
    pub lb: Vec<i32>,
    pub x0: f64,
    pub y0: f64,
    pub x1: f64,
    pub y1: f64,
    pub cell: f64,
    pub nx: usize,
    pub ny: usize,
    pub nv: usize,
    pub thr: f64,
    pub fill: f64,
    pub c: Vec<Catch>,
    pub lines: Vec<Alur>,
    pub area: f64,
    pub un: f64,
    pub ndep: usize,
    pub nshal: usize,
    /// sel yang tidak terurut topologis (putaran aliran)
    pub putaran: usize,
}

pub const PAL: [u32; 12] = [0x2f7ed8, 0xe8590c, 0x2f9e44, 0xae3ec9, 0xf08c00, 0x0c8599, 0xd6336c, 0x5f3dc4, 0x74b816, 0xc92a2a, 0x1098ad, 0xe67700];

/// `toFixed(1)` tanpa bergantung pada modul lain.
fn f1(v: f64) -> String {
    crate::js::to_fixed(v, 1)
}

/// `ctCalc`: `kotak` = [x0, y0, x1, y1] gabungan grid topografi aktif; `z` = permukaan (topografi atau min(topo, desain)).
pub fn hitung(kotak: [f64; 4], z: &dyn Fn(f64, f64) -> f64, o: &Opsi) -> Result<Hasil, String> {
    let [x0, _y0, x1, y1] = kotak;
    let y0k = kotak[1];
    if !(x1 > x0) {
        return Err("Tidak ada topografi yang dicentang.".into());
    }
    let cell = if o.cell > 0.0 { o.cell } else { 2f64.max(((x1 - x0).max(y1 - y0k) / 360.0).ceil()) };
    let nx = 3usize.max(((x1 - x0) / cell).floor() as usize);
    let ny = 3usize.max(((y1 - y0k) / cell).floor() as usize);
    let n = nx * ny;
    if n > 700_000 {
        return Err(format!("Grid terlalu besar ({nx} × {ny}): besarkan ukuran sel."));
    }
    let mut zz = vec![0f32; n];
    let mut nv = 0usize;
    for j in 0..ny {
        let y = y1 - (j as f64 + 0.5) * cell;
        for i in 0..nx {
            let v = z(x0 + (i as f64 + 0.5) * cell, y) as f32;
            zz[j * nx + i] = v;
            if !v.is_nan() {
                nv += 1;
            }
        }
    }
    if nv < 9 {
        return Err("Permukaan kosong di area ini.".into());
    }
    let ok = |q: usize| !zz[q].is_nan();
    let tet = |q: usize, d: (i64, i64)| -> Option<usize> {
        let (i, j) = ((q % nx) as i64, (q / nx) as i64);
        let (a, b) = (i + d.0, j + d.1);
        (a >= 0 && b >= 0 && (a as usize) < nx && (b as usize) < ny).then(|| b as usize * nx + a as usize)
    };
    // 2. priority-flood
    let mut f = vec![f32::NAN; n];
    let mut pa = vec![-1i64; n];
    let mut st = vec![0u8; n];
    let mut or = vec![0usize; n];
    let mut awal = Vec::new();
    for j in 0..ny {
        for i in 0..nx {
            let q = j * nx + i;
            if !ok(q) {
                continue;
            }
            let mut edge = i == 0 || j == 0 || i == nx - 1 || j == ny - 1;
            if !edge {
                for d in CTD {
                    let p = ((j as i64 + d.1) as usize) * nx + (i as i64 + d.0) as usize;
                    if zz[p].is_nan() {
                        edge = true;
                        break;
                    }
                }
            }
            if edge {
                f[q] = zz[q];
                st[q] = 1;
                awal.push(q);
            }
        }
    }
    {
        let mut h = Heap::new();
        for q in awal {
            h.push(q, f[q]);
        }
        let mut on = 0;
        while !h.h.is_empty() {
            let q = h.pop();
            or[q] = on;
            on += 1;
            for d in CTD {
                let Some(p) = tet(q, d) else { continue };
                if st[p] != 0 || zz[p].is_nan() {
                    continue;
                }
                st[p] = 1;
                f[p] = zz[p].max(f[q]);
                pa[p] = q as i64;
                h.push(p, f[p]);
            }
        }
    }
    let _ = or;
    // cekungan
    let fill = o.fill.max(0.0);
    let mut dp = vec![-1i64; n];
    struct Dep {
        id: usize,
        cells: Vec<usize>,
        dmax: f64,
        lo: usize,
        real: bool,
    }
    let mut deps: Vec<Dep> = Vec::new();
    let tergenang = |q: usize| f[q] as f64 - zz[q] as f64 > 1e-4;
    for s in 0..n {
        if !tergenang(s) || dp[s] >= 0 {
            continue;
        }
        let id = deps.len();
        let mut stk = vec![s];
        let mut cells = Vec::new();
        let (mut dmax, mut lo) = (0f64, s);
        dp[s] = id as i64;
        while let Some(q) = stk.pop() {
            cells.push(q);
            let dd = f[q] as f64 - zz[q] as f64;
            if dd > dmax {
                dmax = dd;
            }
            if zz[q] < zz[lo] {
                lo = q;
            }
            for d in CTD {
                let Some(p) = tet(q, d) else { continue };
                if dp[p] < 0 && tergenang(p) {
                    dp[p] = id as i64;
                    stk.push(p);
                }
            }
        }
        deps.push(Dep { id, cells, dmax, lo, real: dmax > fill });
    }
    // 3. arah aliran D8 pada F
    let mut to = vec![-1i64; n];
    let mut sink = vec![-1i64; n];
    for q in 0..n {
        if !ok(q) {
            continue;
        }
        let (mut best, mut bs) = (-1i64, 0f64);
        for d in CTD {
            let Some(p) = tet(q, d) else { continue };
            if f[p].is_nan() {
                continue;
            }
            let sl = (f[q] as f64 - f[p] as f64) / if d.0 != 0 && d.1 != 0 { 1.41421356 } else { 1.0 };
            if sl > bs {
                bs = sl;
                best = p as i64;
            }
        }
        to[q] = if best >= 0 { best } else { pa[q] };
    }
    for dd in &deps {
        if !dd.real {
            continue;
        }
        let mut h = Heap::new();
        let mark: std::collections::HashMap<usize, usize> = dd.cells.iter().enumerate().map(|(k, &c)| (c, k)).collect();
        let mut done = vec![false; dd.cells.len()];
        h.push(dd.lo, zz[dd.lo]);
        done[mark[&dd.lo]] = true;
        to[dd.lo] = -1;
        sink[dd.lo] = dd.id as i64;
        while !h.h.is_empty() {
            let q = h.pop();
            for d in CTD {
                let Some(p) = tet(q, d) else { continue };
                let Some(&k) = mark.get(&p) else { continue };
                if done[k] {
                    continue;
                }
                done[k] = true;
                to[p] = q as i64;
                h.push(p, zz[p]);
            }
        }
    }
    let _ = sink;
    // 4. akumulasi
    let mut inn = vec![0i64; n];
    let mut ac = vec![0f32; n];
    for q in 0..n {
        if ok(q) {
            ac[q] = 1.0;
            if to[q] >= 0 {
                inn[to[q] as usize] += 1;
            }
        }
    }
    let mut qq: Vec<usize> = (0..n).filter(|&q| ok(q) && inn[q] == 0).collect();
    let mut topo = Vec::new();
    let mut k = 0;
    while k < qq.len() {
        let q = qq[k];
        k += 1;
        topo.push(q);
        let t = to[q];
        if t >= 0 {
            let t = t as usize;
            ac[t] += ac[q];
            inn[t] -= 1;
            if inn[t] == 0 {
                qq.push(t);
            }
        }
    }
    let putaran = nv - topo.len();
    // 5. alur air
    let thr = if o.thr > 0.0 { (o.thr + 0.5).floor() } else { 30f64.max(((nv as f64) / 400.0 + 0.5).floor()) };
    let xy = |q: usize| [x0 + ((q % nx) as f64 + 0.5) * cell, y1 - ((q / nx) as f64 + 0.5) * cell, zz[q] as f64];
    let mut up = vec![0i64; n];
    for q in 0..n {
        if ac[q] as f64 >= thr && to[q] >= 0 && ac[to[q] as usize] as f64 >= thr {
            up[to[q] as usize] += 1;
        }
    }
    let mut lines = Vec::new();
    for q in 0..n {
        if !(ac[q] as f64 >= thr) || up[q] == 1 {
            continue;
        }
        let mut c = q;
        let mut l = vec![xy(c)];
        let mut a = ac[c] as f64;
        while to[c] >= 0 && ac[to[c] as usize] as f64 >= thr {
            c = to[c] as usize;
            l.push(xy(c));
            a = ac[c] as f64;
            if up[c] != 1 {
                break;
            }
        }
        if l.len() > 1 {
            lines.push(Alur { p: l, a });
        }
    }
    // 6. catchment
    let mut lb = vec![-1i64; n];
    let mut cs: Vec<Catch> = Vec::new();
    let snap = 1i64.max((20.0 / cell + 0.5).floor() as i64);
    let baru = |k: Jenis, nm: String, q: usize, dep: f64| Catch { k, nm, q, dep, n: 0, zlo: 0.0, xy: [0.0; 3], area: 0.0, vol: 0.0, warna: 0 };
    for p in &o.pts {
        let i = ((p[0] - x0) / cell).floor();
        let j = ((y1 - p[1]) / cell).floor();
        if i < 0.0 || j < 0.0 || i >= nx as f64 || j >= ny as f64 {
            continue;
        }
        let (i, j) = (i as i64, j as i64);
        let mut best = j as usize * nx + i as usize;
        for b in -snap..=snap {
            for a in -snap..=snap {
                let (ii, jj) = (i + a, j + b);
                if ii < 0 || jj < 0 || ii as usize >= nx || jj as usize >= ny {
                    continue;
                }
                let q = jj as usize * nx + ii as usize;
                if ac[q] > ac[best] {
                    best = q;
                }
            }
        }
        if zz[best].is_nan() || lb[best] >= 0 {
            continue;
        }
        lb[best] = cs.len() as i64;
        let nt = cs.iter().filter(|c| c.k == Jenis::Titik).count() + 1;
        cs.push(baru(Jenis::Titik, format!("Titik keluaran {nt}"), best, 0.0));
    }
    for d in &deps {
        if d.real && lb[d.lo] < 0 {
            lb[d.lo] = cs.len() as i64;
            let nc = cs.iter().filter(|c| c.k == Jenis::Cekung).count() + 1;
            cs.push(baru(Jenis::Cekung, format!("Cekungan {nc} (dalam {} m)", f1(d.dmax)), d.lo, d.dmax));
        }
    }
    for q in 0..n {
        if ok(q) && to[q] < 0 && lb[q] < 0 && ac[q] as f64 >= thr {
            lb[q] = cs.len() as i64;
            let nk = cs.iter().filter(|c| c.k == Jenis::Keluar).count() + 1;
            cs.push(baru(Jenis::Keluar, format!("Alur keluar {nk}"), q, 0.0));
        }
    }
    for k in (0..topo.len()).rev() {
        let q = topo[k];
        if lb[q] < 0 && to[q] >= 0 {
            lb[q] = lb[to[q] as usize];
        }
    }
    let a2 = cell * cell;
    for c in cs.iter_mut() {
        c.zlo = zz[c.q] as f64;
        c.xy = xy(c.q);
    }
    for q in 0..n {
        if lb[q] >= 0 {
            cs[lb[q] as usize].n += 1;
        }
    }
    let mut keep: Vec<usize> = (0..cs.len()).filter(|&i| cs[i].n > 0).collect();
    keep.sort_by(|&a, &b| cs[b].n.cmp(&cs[a].n));
    for (r, &i) in keep.iter().enumerate() {
        let c = &mut cs[i];
        c.area = c.n as f64 * a2;
        c.warna = r % PAL.len();
        c.vol = c.area * o.rain / 1000.0 * o.c;
    }
    let mut mp = vec![-1i32; cs.len()];
    for (r, &i) in keep.iter().enumerate() {
        mp[i] = r as i32;
    }
    let lk: Vec<i32> = lb.iter().map(|&l| if l >= 0 { mp[l as usize] } else { -1 }).collect();
    let tot_keep: usize = keep.iter().map(|&i| cs[i].n).sum();
    let ndep = deps.iter().filter(|d| d.real).count();
    let nshal = deps.len() - ndep;
    Ok(Hasil {
        lb: lk,
        x0,
        y0: y1 - ny as f64 * cell,
        x1: x0 + nx as f64 * cell,
        y1,
        cell,
        nx,
        ny,
        nv,
        thr,
        fill,
        c: keep.iter().map(|&i| cs[i].clone()).collect(),
        lines,
        area: nv as f64 * a2,
        un: (nv - tot_keep) as f64 * a2,
        ndep,
        nshal,
        putaran,
    })
}
