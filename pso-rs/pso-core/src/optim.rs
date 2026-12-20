//! `jalankan()` dari mesin HTML: nilai blok, graf precedence, max-closure (Dinic), shell bersarang / ultimate / pushback.
use crate::lereng::{cakram, parse_sektor, pola_precedence};
use crate::model::{Domain, Grid};
use crate::param::Param;

const EPS: f64 = 1e-9;
const INF: f64 = 1e13;

#[derive(Debug, Clone, Default)]
pub struct Statistik {
    pub tot: f64,
    pub ore: f64,
    pub logam_gram: f64,
    pub kadar: f64,
    pub limbah: f64,
    pub limbah_bcm: f64,
    pub sr: f64,
    pub nilai: f64,
    pub nilai_dasar: f64,
}

#[derive(Debug, Clone, Default)]
pub struct Bangku {
    pub tot: Vec<f64>,
    pub ore: Vec<f64>,
    pub rv: Vec<f64>,
    pub pc: Vec<f64>,
    pub tb: Vec<f64>,
}

#[derive(Debug, Clone)]
pub struct Shell {
    pub label: String,
    pub rf: f64,
    pub harga: f64,
    pub cutoff: f64,
    pub rl: Option<f64>,
    pub mask: Vec<u8>,
    pub st: Statistik,
    pub bangku: Bangku,
}

#[derive(Debug, Clone)]
pub struct Kandidat {
    pub rl: f64,
    pub komp: usize,
    pub sel: usize,
    pub st: Statistik,
    pub tak_layak: bool,
}

#[derive(Debug, Clone, Default)]
pub struct Keluaran {
    pub shell: Vec<Shell>,
    pub kandidat: Vec<Kandidat>,
    pub cutoff: f64,
    pub busur: Vec<(i32, i32, i32)>,
    pub simpul: usize,
    pub val: Vec<f64>,
    pub jml_solve: usize,
}

struct Ekon {
    val: Vec<f64>,
    ore: Vec<f64>,
    logam: Vec<f64>,
    rv: Vec<f64>,
    pc: Vec<f64>,
    co: f64,
}

/// Graf aliran + Dinic (struktur identik dengan HTML supaya hasil bit-sama).
struct Graf {
    head: Vec<i32>,
    nxt: Vec<i32>,
    to: Vec<i32>,
    cap: Vec<f64>,
    dasar: Vec<f64>,
    level: Vec<i32>,
    antre: Vec<i32>,
    it: Vec<i32>,
    st_v: Vec<i32>,
    st_e: Vec<i32>,
    s: usize,
    t: usize,
}

impl Graf {
    fn tambah(&mut self, u: usize, w: usize, c: f64) {
        let ne = self.to.len() as i32;
        self.to.push(w as i32);
        self.dasar.push(c);
        self.nxt.push(self.head[u]);
        self.head[u] = ne;
        self.to.push(u as i32);
        self.dasar.push(0.0);
        self.nxt.push(self.head[w]);
        self.head[w] = ne + 1;
    }
    fn bfs(&mut self) -> bool {
        self.level.fill(-1);
        let (mut h, mut t) = (0usize, 0usize);
        self.antre[t] = self.s as i32;
        t += 1;
        self.level[self.s] = 0;
        while h < t {
            let u = self.antre[h] as usize;
            h += 1;
            let mut e = self.head[u];
            while e != -1 {
                let w = self.to[e as usize] as usize;
                if self.level[w] < 0 && self.cap[e as usize] > EPS {
                    self.level[w] = self.level[u] + 1;
                    self.antre[t] = w as i32;
                    t += 1;
                }
                e = self.nxt[e as usize];
            }
        }
        self.level[self.t] >= 0
    }
    fn aliran(&mut self) -> f64 {
        let mut tot = 0.0;
        while self.bfs() {
            self.it.copy_from_slice(&self.head);
            let mut top: i64 = 0;
            self.st_v[0] = self.s as i32;
            while top >= 0 {
                let u = self.st_v[top as usize] as usize;
                if u == self.t {
                    let mut f = f64::INFINITY;
                    for x in 0..top as usize {
                        let c = self.cap[self.st_e[x] as usize];
                        if c < f {
                            f = c;
                        }
                    }
                    for x in 0..top as usize {
                        let e = self.st_e[x] as usize;
                        self.cap[e] -= f;
                        self.cap[e ^ 1] += f;
                    }
                    tot += f;
                    let mut r = 0usize;
                    while (r as i64) < top && self.cap[self.st_e[r] as usize] > EPS {
                        r += 1;
                    }
                    top = r as i64;
                    continue;
                }
                let mut e = self.it[u];
                let mut maju = false;
                while e != -1 {
                    let w = self.to[e as usize] as usize;
                    if self.cap[e as usize] > EPS && self.level[w] == self.level[u] + 1 {
                        self.st_e[top as usize] = e;
                        top += 1;
                        self.st_v[top as usize] = w as i32;
                        maju = true;
                        break;
                    }
                    e = self.nxt[e as usize];
                }
                self.it[u] = e;
                if !maju {
                    self.level[u] = -1;
                    top -= 1;
                    if top >= 0 {
                        let pu = self.st_v[top as usize] as usize;
                        self.it[pu] = self.nxt[self.it[pu] as usize];
                    }
                }
            }
        }
        tot
    }
}

fn dil2(m: &[u8], off: &[(i32, i32)], nx: usize, ny: usize) -> Vec<u8> {
    let mut o = vec![0u8; nx * ny];
    for j in 0..ny {
        for i in 0..nx {
            if m[i + nx * j] == 0 {
                continue;
            }
            for &(a, b) in off {
                let (u, v) = (i as i32 + a, j as i32 + b);
                if u >= 0 && v >= 0 && (u as usize) < nx && (v as usize) < ny {
                    o[u as usize + nx * v as usize] = 1;
                }
            }
        }
    }
    o
}

fn ero2(m: &[u8], off: &[(i32, i32)], nx: usize, ny: usize) -> Vec<u8> {
    let mut o = vec![0u8; nx * ny];
    for j in 0..ny {
        for i in 0..nx {
            let mut ok = 1u8;
            for &(a, b) in off {
                let (u, v) = (i as i32 + a, j as i32 + b);
                if u < 0 || v < 0 || u as usize >= nx || v as usize >= ny || m[u as usize + nx * v as usize] == 0 {
                    ok = 0;
                    break;
                }
            }
            o[i + nx * j] = ok;
        }
    }
    o
}

fn label2(m: &[u8], nx: usize, ny: usize) -> (Vec<i32>, i32) {
    let c = nx * ny;
    let mut lab = vec![0i32; c];
    let mut nl = 0;
    let mut q: Vec<usize> = Vec::new();
    for s in 0..c {
        if m[s] == 0 || lab[s] != 0 {
            continue;
        }
        nl += 1;
        lab[s] = nl;
        q.clear();
        q.push(s);
        let mut h = 0;
        while h < q.len() {
            let u = q[h];
            h += 1;
            let (i, j) = ((u % nx) as i32, (u / nx) as i32);
            for (a, b) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let (x, y) = (i + a, j + b);
                if x < 0 || y < 0 || x as usize >= nx || y as usize >= ny {
                    continue;
                }
                let w = x as usize + nx * y as usize;
                if m[w] != 0 && lab[w] == 0 {
                    lab[w] = nl;
                    q.push(w);
                }
            }
        }
    }
    (lab, nl)
}

fn label3(m: &[u8], nx: usize, ny: usize, nz: usize) -> (Vec<i32>, i32, Vec<usize>) {
    let c = nx * ny;
    let n = c * nz;
    let mut lab = vec![0i32; n];
    let mut nl = 0;
    let mut q: Vec<usize> = Vec::new();
    let mut kmin = vec![0usize];
    for s in 0..n {
        if m[s] == 0 || lab[s] != 0 {
            continue;
        }
        nl += 1;
        lab[s] = nl;
        q.clear();
        q.push(s);
        let mut km = s / c;
        let mut h = 0;
        while h < q.len() {
            let u = q[h];
            h += 1;
            let (k, cc) = (u / c, u % c);
            let (i, j) = (cc % nx, cc / nx);
            km = km.min(k);
            let mut nb = [usize::MAX; 6];
            if i > 0 { nb[0] = u - 1; }
            if i + 1 < nx { nb[1] = u + 1; }
            if j > 0 { nb[2] = u - nx; }
            if j + 1 < ny { nb[3] = u + nx; }
            if k > 0 { nb[4] = u - c; }
            if k + 1 < nz { nb[5] = u + c; }
            for w in nb {
                if w != usize::MAX && m[w] != 0 && lab[w] == 0 {
                    lab[w] = nl;
                    q.push(w);
                }
            }
        }
        kmin.push(km);
    }
    (lab, nl, kmin)
}

/// Jalankan optimasi. `wil` = masker wilayah per kolom (None = semua). `progres(teks, fraksi)`.
pub fn jalankan(
    g: &Grid,
    p: &Param,
    wil: Option<&[u8]>,
    progres: &dyn Fn(&str, f64),
) -> Result<Keluaran, String> {
    let (nx, ny, nz, dx, dy, dz) = (g.nx, g.ny, g.nz, g.dx, g.dy, g.dz);
    let c = nx * ny;
    let n_all = c * nz;
    let sek = parse_sektor(p)?;
    let zc = |k: usize| g.z0 + (k as f64 + 0.5) * dz;
    let mut air = vec![0u8; n_all];
    let mut in_pit = vec![0u8; n_all];
    let mut terbuka = vec![0u8; n_all];
    for k in 0..nz {
        for cc in 0..c {
            let q = cc + c * k;
            let z = zc(k);
            if !(z <= g.topo[cc]) {
                air[q] = 1;
            }
            if let Some(pit) = &g.pit {
                if z > pit[cc] {
                    terbuka[q] = 1;
                    if air[q] == 0 {
                        in_pit[q] = 1;
                    }
                }
            }
        }
    }
    let reg: Vec<u8> = match wil {
        Some(w) => w.to_vec(),
        None => vec![1u8; c],
    };
    let gf = match p.sat_kadar.as_str() { "gt" | "ppm" => 1.0, "pct" => 1e4, o => return Err(format!("satuan kadar tidak dikenal: {o}")) };
    let per_gram = match p.sat_harga.as_str() { "oz" => 31.1035, "g" => 1.0, "lb" => 453.59237, "t" => 1e6, o => return Err(format!("satuan harga tidak dikenal: {o}")) };
    let (rec, roy, mr, dil) = (p.recovery / 100.0, p.royalti / 100.0, p.rec_tambang / 100.0, p.dilusi / 100.0);
    let vol_b = dx * dy * dz;
    let dens = |q: usize| -> f64 { g.dens.as_ref().map_or(p.densitas, |d| d[q] as f64) };
    let mut ton = vec![0.0f64; n_all];
    for q in 0..n_all {
        ton[q] = if air[q] != 0 { 0.0 } else { vol_b * dens(q) };
    }
    let dom_tunggal;
    let doms: &[Domain] = if g.dom.is_empty() {
        dom_tunggal = [Domain { nama: String::new(), frac: g.frac.clone(), grade: g.grade.clone() }];
        &dom_tunggal
    } else {
        &g.dom
    };
    let prioritas = p.gabung_domain == "prioritas";

    let nilai_blok = |rf: f64| -> Ekon {
        let rev = p.harga * rf / per_gram * rec * (1.0 - roy);
        let co = if p.mode_cutoff == "manual" { p.cutoff } else if rev > 0.0 { p.biaya_proses / (rev * gf) } else { f64::INFINITY };
        let mut e = Ekon { val: vec![0.0; n_all], ore: vec![0.0; n_all], logam: vec![0.0; n_all], rv: vec![0.0; n_all], pc: vec![0.0; n_all], co };
        for q in 0..n_all {
            if air[q] != 0 {
                continue;
            }
            let k = q / c;
            let t = ton[q];
            let tambahan = p.biaya_kedalaman * f64::max(0.0, (p.rl_acuan - zc(k)) / dz);
            let mut v = -t * (p.biaya_tambang_waste + tambahan);
            for d in doms {
                let f = d.frac.as_ref().map_or(1.0, |fr| fr[q] as f64);
                let gr = d.grade[q] as f64;
                if !(gr > 0.0 && f > 0.0) {
                    continue;
                }
                let ore_t = t * f64::min(1.0, f) * mr;
                let plant = f64::min(t, ore_t * (1.0 + dil));
                let gd = gr * ore_t / plant;
                let vp = plant * (gd * gf * rev - p.biaya_proses);
                if gd >= co && vp > 0.0 {
                    let vd = vp - plant * (p.biaya_tambang_ore + tambahan) - (t - plant) * (p.biaya_tambang_waste + tambahan);
                    if prioritas || vd > v {
                        v = vd;
                        e.ore[q] = plant;
                        e.logam[q] = plant * gd * gf;
                        e.rv[q] = plant * gd * gf * rev;
                        e.pc[q] = plant * p.biaya_proses;
                    }
                }
                if prioritas {
                    break;
                }
            }
            if in_pit[q] != 0 {
                e.val[q] = 0.0;
                e.ore[q] = 0.0;
                e.logam[q] = 0.0;
                e.rv[q] = 0.0;
                e.pc[q] = 0.0;
            } else {
                e.val[q] = v;
            }
        }
        e
    };
    let per_bangku = |mask: &[u8], ed: &Ekon| -> Bangku {
        let mut b = Bangku { tot: vec![0.0; nz], ore: vec![0.0; nz], rv: vec![0.0; nz], pc: vec![0.0; nz], tb: vec![0.0; nz] };
        for q in 0..n_all {
            if mask[q] != 0 {
                let k = q / c;
                b.tot[k] += ton[q];
                b.ore[k] += ed.ore[q];
                b.rv[k] += ed.rv[q];
                b.pc[k] += ed.pc[q];
                b.tb[k] += ed.rv[q] - ed.pc[q] - ed.val[q];
            }
        }
        b
    };
    let statistik = |mask: &[u8], e: &Ekon, e_dasar: &Ekon| -> Statistik {
        let (mut tot, mut ore, mut lg, mut vw, mut v, mut vd) = (0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
        for q in 0..n_all {
            if mask[q] != 0 {
                tot += ton[q];
                ore += e.ore[q];
                lg += e.logam[q];
                vw += (ton[q] - e.ore[q]) / dens(q);
                v += e.val[q];
                vd += e_dasar.val[q];
            }
        }
        let wt = tot - ore;
        Statistik {
            tot, ore, logam_gram: lg,
            kadar: if ore > 0.0 { lg / ore / gf } else { 0.0 },
            limbah: wt, limbah_bcm: vw,
            sr: if ore > 0.0 { if p.sr_satuan == "bcmt" { vw / ore } else { wt / ore } } else { f64::INFINITY },
            nilai: v, nilai_dasar: vd,
        }
    };

    // ---- graf ----
    progres("Menyusun pola lereng dan graf", 0.02);
    let busur = pola_precedence(g, p, &sek);
    let mut simpul = vec![-1i32; n_all];
    let mut n = 0usize;
    for q in 0..n_all {
        if air[q] == 0 {
            simpul[q] = n as i32;
            n += 1;
        }
    }
    let mut q_dari = vec![0usize; n];
    for q in 0..n_all {
        if simpul[q] >= 0 {
            q_dari[simpul[q] as usize] = q;
        }
    }
    let (s_, t_, vtot) = (n, n + 1, n + 2);
    let mut nb = 0usize;
    let mut tepi = vec![0u8; n];
    for v in 0..n {
        let q = q_dari[v];
        if in_pit[q] != 0 {
            continue;
        }
        let (i, j, k) = ((q % nx) as i32, ((q / nx) % ny) as i32, q / c);
        for &(di, dj, m) in &busur {
            let (a, b, kk) = (i + di, j + dj, k + m as usize);
            if kk >= nz {
                continue;
            }
            if a < 0 || b < 0 || a as usize >= nx || b as usize >= ny {
                tepi[v] = 1;
                continue;
            }
            if simpul[a as usize + nx * (b as usize + ny * kk)] >= 0 {
                nb += 1;
            }
        }
    }
    let e_kap = 2 * (2 * n + nb);
    let mut gr = Graf {
        head: vec![-1; vtot], nxt: Vec::with_capacity(e_kap), to: Vec::with_capacity(e_kap), cap: Vec::new(), dasar: Vec::with_capacity(e_kap),
        level: vec![0; vtot], antre: vec![0; vtot], it: vec![0; vtot], st_v: vec![0; vtot + 1], st_e: vec![0; vtot + 1], s: s_, t: t_,
    };
    for v in 0..n {
        let q = q_dari[v];
        if in_pit[q] != 0 {
            continue;
        }
        let (i, j, k) = ((q % nx) as i32, ((q / nx) % ny) as i32, q / c);
        for &(di, dj, m) in &busur {
            let (a, b, kk) = (i + di, j + dj, k + m as usize);
            if a < 0 || b < 0 || a as usize >= nx || b as usize >= ny || kk >= nz {
                continue;
            }
            let w = simpul[a as usize + nx * (b as usize + ny * kk)];
            if w >= 0 {
                gr.tambah(v, w as usize, INF);
            }
        }
    }
    let mut e_s = vec![0usize; n];
    let mut e_t = vec![0usize; n];
    for v in 0..n {
        e_s[v] = gr.to.len();
        gr.tambah(s_, v, 0.0);
        e_t[v] = gr.to.len();
        gr.tambah(v, t_, 0.0);
    }
    gr.cap = vec![0.0; gr.dasar.len()];
    let mut jml_solve = 0usize;
    let mut selesaikan = |val: &[f64], paksa: Option<&[u8]>, larang: Option<&[u8]>| -> (Vec<u8>, bool) {
        jml_solve += 1;
        gr.cap.copy_from_slice(&gr.dasar);
        for v in 0..n {
            let q = q_dari[v];
            let fp = in_pit[q] != 0 || paksa.is_some_and(|x| x[q] != 0);
            let mut a = if val[q] > 0.0 { val[q] } else { 0.0 };
            let mut b = if val[q] < 0.0 { -val[q] } else { 0.0 };
            if fp {
                a += INF;
            } else if larang.is_some_and(|x| x[q] != 0) || tepi[v] != 0 {
                b += INF;
            }
            gr.cap[e_s[v]] = a;
            gr.cap[e_t[v]] = b;
        }
        let f = gr.aliran();
        let mut tg = vec![0u8; vtot];
        let (mut h, mut t) = (0usize, 0usize);
        gr.antre[t] = s_ as i32;
        t += 1;
        tg[s_] = 1;
        while h < t {
            let u = gr.antre[h] as usize;
            h += 1;
            let mut e = gr.head[u];
            while e != -1 {
                let w = gr.to[e as usize] as usize;
                if tg[w] == 0 && gr.cap[e as usize] > EPS {
                    tg[w] = 1;
                    gr.antre[t] = w as i32;
                    t += 1;
                }
                e = gr.nxt[e as usize];
            }
        }
        let mut mask = vec![0u8; n_all];
        for v in 0..n {
            if tg[v] != 0 && in_pit[q_dari[v]] == 0 {
                mask[q_dari[v]] = 1;
            }
        }
        (mask, f >= INF / 2.0)
    };
    let larang_wilayah: Option<Vec<u8>> = wil.map(|_| {
        let mut l = vec![0u8; n_all];
        for q in 0..n_all {
            if reg[q % c] == 0 && in_pit[q] == 0 {
                l[q] = 1;
            }
        }
        l
    });
    let ed = nilai_blok(1.0);
    let mut kel = Keluaran { cutoff: ed.co, busur: busur.clone(), simpul: n, ..Default::default() };

    if p.mode == "ultimate" || p.mode == "bersarang" {
        let rfs: Vec<f64> = if p.mode == "ultimate" {
            vec![1.0]
        } else {
            let mut v: Vec<f64> = p.rf_teks().split(',').map(|t| t.trim().parse::<f64>().unwrap_or(f64::NAN)).filter(|v| v.is_finite() && *v > 0.0).collect();
            v.sort_by(|a, b| a.partial_cmp(b).unwrap());
            v
        };
        if rfs.is_empty() {
            return Err("Isi revenue factor, misalnya \"0.6, 0.8, 1.0\".".into());
        }
        let mut sebelum: Option<Vec<u8>> = None;
        for (x, &rf) in rfs.iter().enumerate() {
            progres(&format!("Shell RF {rf}"), 0.05 + 0.9 * x as f64 / rfs.len() as f64);
            let ev_baru;
            let ev = if rf == 1.0 { &ed } else { ev_baru = nilai_blok(rf); &ev_baru };
            let (mask, _) = selesaikan(&ev.val, sebelum.as_deref(), larang_wilayah.as_deref());
            let st = statistik(&mask, ev, &ed);
            let bangku = per_bangku(&mask, &ed);
            kel.shell.push(Shell { label: format!("RF {rf}"), rf, harga: p.harga * rf, cutoff: ev.co, rl: None, st, bangku, mask: mask.clone() });
            sebelum = Some(mask);
        }
        kel.val = ed.val;
        kel.jml_solve = jml_solve;
        return Ok(kel);
    }

    // ---- pushback dengan lantai minimum ----
    let hr = p.lebar_lantai / 2.0;
    let rr = (hr / dx.min(dy)).ceil() as i32;
    let mut se: Vec<(i32, i32)> = Vec::new();
    for dj in -rr..=rr {
        for di in -rr..=rr {
            if (di as f64 * dx).hypot(dj as f64 * dy) <= hr + 1e-6 {
                se.push((di, dj));
            }
        }
    }
    let buka2 = |m: &[u8]| dil2(&ero2(m, &se, nx, ny), &se, nx, ny);
    let cakram_m: Vec<Vec<(i32, i32)>> = (0..nz).map(|m| if m == 0 { vec![(0, 0)] } else { cakram(g, p, &sek, m as i32) }).collect();
    let mut terbaik: Option<(Kandidat, Vec<u8>)> = None;
    let min_ore = f64::max(1.0, p.min_ore_lantai.round()) as usize;
    for k in 0..nz {
        progres(&format!("Lantai RL {}", fmt1(zc(k) - dz / 2.0)), 0.03 + 0.95 * k as f64 / nz as f64);
        let mut ore_l = vec![0u8; c];
        let mut bk = vec![0u8; c];
        let mut no = 0usize;
        for cc in 0..c {
            let q = cc + c * k;
            bk[cc] = terbuka[q];
            if ed.val[q] > 0.0 && reg[cc] != 0 && terbuka[q] == 0 && air[q] == 0 {
                ore_l[cc] = 1;
                no += 1;
            }
        }
        if no < min_ore {
            continue;
        }
        let mut cand = dil2(&ore_l, &se, nx, ny);
        for cc in 0..c {
            let q = cc + c * k;
            cand[cc] = if cand[cc] != 0 && reg[cc] != 0 && air[q] == 0 && terbuka[q] == 0 { 1 } else { 0 };
        }
        let gab: Vec<u8> = (0..c).map(|cc| if cand[cc] != 0 || bk[cc] != 0 { 1 } else { 0 }).collect();
        let op = buka2(&gab);
        for cc in 0..c {
            cand[cc] = if cand[cc] != 0 && op[cc] != 0 { 1 } else { 0 };
        }
        let (lab, nl) = label2(&cand, nx, ny);
        for ck in 1..=nl {
            let mut lantai = vec![0u8; c];
            let (mut nore, mut luas) = (0usize, 0usize);
            for cc in 0..c {
                if lab[cc] == ck {
                    lantai[cc] = 1;
                    luas += 1;
                    if ore_l[cc] != 0 {
                        nore += 1;
                    }
                }
            }
            if nore < min_ore {
                continue;
            }
            let mut paksa = vec![0u8; n_all];
            for cc in 0..c {
                if lantai[cc] != 0 {
                    paksa[cc + c * k] = 1;
                }
            }
            let mut kerucut = vec![0u8; n_all];
            for kk in k..nz {
                let d = dil2(&lantai, &cakram_m[kk - k], nx, ny);
                kerucut[c * kk..c * kk + c].copy_from_slice(&d);
            }
            let mut larang = vec![0u8; n_all];
            for kk in 0..nz {
                for cc in 0..c {
                    let q = cc + c * kk;
                    if (!(reg[cc] != 0 || in_pit[q] != 0) && kerucut[q] == 0) || kk < k || (kk == k && lantai[cc] == 0 && in_pit[q] == 0) {
                        larang[q] = 1;
                    }
                }
            }
            let mut r = (Vec::new(), false);
            for _ in 0..p.maks_iter.round() as i64 {
                r = selesaikan(&ed.val, Some(&paksa), Some(&larang));
                let (lab3, n3, kmin) = label3(&r.0, nx, ny, nz);
                let mut sentuh = vec![0u8; n3 as usize + 1];
                for q in 0..n_all {
                    if lab3[q] != 0 && paksa[q] != 0 {
                        sentuh[lab3[q] as usize] = 1;
                    }
                }
                let mut op_lv: std::collections::HashMap<usize, Vec<u8>> = std::collections::HashMap::new();
                let mut ada = false;
                for q in 0..n_all {
                    let l = lab3[q];
                    if l == 0 {
                        continue;
                    }
                    let kk = kmin[l as usize];
                    if q / c != kk {
                        continue;
                    }
                    if sentuh[l as usize] != 0 && kk == k {
                        continue;
                    }
                    let om = op_lv.entry(kk).or_insert_with(|| {
                        let rg: Vec<u8> = (0..c).map(|cc| if terbuka[cc + c * kk] != 0 || r.0[cc + c * kk] != 0 { 1 } else { 0 }).collect();
                        buka2(&rg)
                    });
                    if om[q % c] == 0 && paksa[q] == 0 && kerucut[q] == 0 {
                        larang[q] = 1;
                        ada = true;
                    }
                }
                if !ada {
                    break;
                }
            }
            let st = statistik(&r.0, &ed, &ed);
            let ent = Kandidat { rl: zc(k) - dz / 2.0, komp: ck as usize, sel: luas, st: st.clone(), tak_layak: r.1 };
            if !r.1 && st.sr < p.sr_maks && st.ore > 0.0 && terbaik.as_ref().is_none_or(|t| st.nilai > t.0.st.nilai) {
                terbaik = Some((ent.clone(), r.0.clone()));
            }
            kel.kandidat.push(ent);
        }
    }
    kel.kandidat.sort_by(|a, b| b.st.nilai.partial_cmp(&a.st.nilai).unwrap_or(std::cmp::Ordering::Equal));
    if let Some((t, mask)) = terbaik {
        let bangku = per_bangku(&mask, &ed);
        kel.shell.push(Shell { label: format!("Lantai RL {}", fmt1(t.rl)), rf: 1.0, harga: p.harga, cutoff: ed.co, rl: Some(t.rl), st: t.st, bangku, mask });
    }
    kel.val = ed.val;
    kel.jml_solve = jml_solve;
    Ok(kel)
}

/// `toFixed(1)` JS (pembulatan setengah-menjauhi-nol pada nilai desimalnya).
fn fmt1(v: f64) -> String {
    format!("{:.1}", (v * 10.0).round() / 10.0)
}
