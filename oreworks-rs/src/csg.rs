//! Boolean mesh tertutup (union / intersect / potong bidang) dengan pohon BSP (cara csg.js, Evan Wallace, MIT).
//! Pengganti pustaka Manifold (WASM) yang dipakai HTML: geometri hasil sama (volume, bentuk), triangulasi bisa berbeda.
//! Koordinat sebaiknya digeser ke pusat dulu (seperti `MFB._pusat`) agar presisi terjaga.
use std::collections::HashMap;

const EPS: f64 = 1e-5;

type V3 = [f64; 3];

fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn lerp(a: V3, b: V3, t: f64) -> V3 {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}

#[derive(Clone, Copy, Debug)]
struct Bidang {
    n: V3,
    w: f64,
}

impl Bidang {
    fn dari(a: V3, b: V3, c: V3) -> Option<Bidang> {
        let n = cross(sub(b, a), sub(c, a));
        let l = dot(n, n).sqrt();
        if l < 1e-12 {
            return None;
        }
        let n = [n[0] / l, n[1] / l, n[2] / l];
        Some(Bidang { n, w: dot(n, a) })
    }
    fn balik(&mut self) {
        self.n = [-self.n[0], -self.n[1], -self.n[2]];
        self.w = -self.w;
    }
    /// bagi poligon: (coplanar depan, coplanar belakang, depan, belakang)
    fn bagi(&self, p: &Poli, cf: &mut Vec<Poli>, cb: &mut Vec<Poli>, f: &mut Vec<Poli>, b: &mut Vec<Poli>) {
        const SEB: u8 = 0;
        const DEP: u8 = 1;
        const BEL: u8 = 2;
        let mut jenis = 0u8;
        let tipe: Vec<u8> = p
            .v
            .iter()
            .map(|v| {
                let t = dot(self.n, *v) - self.w;
                let k = if t < -EPS { BEL } else if t > EPS { DEP } else { SEB };
                jenis |= k;
                k
            })
            .collect();
        match jenis {
            SEB => {
                if dot(self.n, p.b.n) > 0.0 {
                    cf.push(p.clone())
                } else {
                    cb.push(p.clone())
                }
            }
            DEP => f.push(p.clone()),
            BEL => b.push(p.clone()),
            _ => {
                let (mut fv, mut bv) = (Vec::new(), Vec::new());
                let n = p.v.len();
                for i in 0..n {
                    let j = (i + 1) % n;
                    let (ti, tj) = (tipe[i], tipe[j]);
                    let (vi, vj) = (p.v[i], p.v[j]);
                    if ti != BEL {
                        fv.push(vi);
                    }
                    if ti != DEP {
                        bv.push(vi);
                    }
                    if (ti | tj) == 3 {
                        let t = (self.w - dot(self.n, vi)) / dot(self.n, sub(vj, vi));
                        let v = lerp(vi, vj, t);
                        fv.push(v);
                        bv.push(v);
                    }
                }
                if fv.len() >= 3 {
                    f.push(Poli { v: fv, b: p.b });
                }
                if bv.len() >= 3 {
                    b.push(Poli { v: bv, b: p.b });
                }
            }
        }
    }
}

#[derive(Clone, Debug)]
struct Poli {
    v: Vec<V3>,
    b: Bidang,
}

impl Poli {
    fn balik(&mut self) {
        self.v.reverse();
        self.b.balik();
    }
}

#[derive(Default)]
struct Simpul {
    b: Option<Bidang>,
    depan: Option<Box<Simpul>>,
    belakang: Option<Box<Simpul>>,
    p: Vec<Poli>,
}

impl Simpul {
    fn baru(p: Vec<Poli>) -> Simpul {
        let mut s = Simpul::default();
        s.bangun(p);
        s
    }
    fn balik(&mut self) {
        for p in &mut self.p {
            p.balik();
        }
        if let Some(b) = &mut self.b {
            b.balik();
        }
        if let Some(d) = &mut self.depan {
            d.balik();
        }
        if let Some(d) = &mut self.belakang {
            d.balik();
        }
        std::mem::swap(&mut self.depan, &mut self.belakang);
    }
    fn klip(&self, p: Vec<Poli>) -> Vec<Poli> {
        let Some(b) = self.b else { return p };
        let (mut f, mut bk) = (Vec::new(), Vec::new());
        for q in &p {
            let (mut cf, mut cb) = (Vec::new(), Vec::new());
            b.bagi(q, &mut cf, &mut cb, &mut f, &mut bk);
            f.extend(cf);
            bk.extend(cb);
        }
        let f = match &self.depan {
            Some(d) => d.klip(f),
            None => f,
        };
        let bk = match &self.belakang {
            Some(d) => d.klip(bk),
            None => Vec::new(),
        };
        let mut o = f;
        o.extend(bk);
        o
    }
    fn klip_ke(&mut self, lain: &Simpul) {
        self.p = lain.klip(std::mem::take(&mut self.p));
        if let Some(d) = &mut self.depan {
            d.klip_ke(lain);
        }
        if let Some(d) = &mut self.belakang {
            d.klip_ke(lain);
        }
    }
    fn semua(&self) -> Vec<Poli> {
        let mut o = self.p.clone();
        if let Some(d) = &self.depan {
            o.extend(d.semua());
        }
        if let Some(d) = &self.belakang {
            o.extend(d.semua());
        }
        o
    }
    fn bangun(&mut self, p: Vec<Poli>) {
        if p.is_empty() {
            return;
        }
        // iteratif untuk menghindari rekursi sangat dalam pada mesh besar
        let mut tumpuk: Vec<(*mut Simpul, Vec<Poli>)> = vec![(self as *mut Simpul, p)];
        while let Some((s, p)) = tumpuk.pop() {
            // SAFETY: setiap simpul hanya diakses sekali per iterasi; anak dibuat sebelum penunjuknya disimpan
            let s = unsafe { &mut *s };
            if p.is_empty() {
                continue;
            }
            if s.b.is_none() {
                s.b = Some(p[0].b);
            }
            let b = s.b.unwrap();
            let (mut f, mut bk) = (Vec::new(), Vec::new());
            let (mut cf, mut cb) = (Vec::new(), Vec::new());
            for q in &p {
                b.bagi(q, &mut cf, &mut cb, &mut f, &mut bk);
            }
            s.p.extend(cf);
            s.p.extend(cb);
            if !f.is_empty() {
                let d = s.depan.get_or_insert_with(Default::default);
                tumpuk.push((&mut **d as *mut Simpul, f));
            }
            if !bk.is_empty() {
                let d = s.belakang.get_or_insert_with(Default::default);
                tumpuk.push((&mut **d as *mut Simpul, bk));
            }
        }
    }
}

/// mesh segitiga tertutup (koordinat & indeks)
#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub v: Vec<V3>,
    pub t: Vec<[u32; 3]>,
}

impl Mesh {
    fn poli(&self) -> Vec<Poli> {
        self.t
            .iter()
            .filter_map(|t| {
                let (a, b, c) = (self.v[t[0] as usize], self.v[t[1] as usize], self.v[t[2] as usize]);
                Bidang::dari(a, b, c).map(|bd| Poli { v: vec![a, b, c], b: bd })
            })
            .collect()
    }
    fn dari_poli(p: &[Poli]) -> Mesh {
        let mut m = Mesh::default();
        let mut idx: HashMap<[u64; 3], u32> = HashMap::new();
        let mut id = |m: &mut Mesh, v: V3| {
            // satukan titik yang nyaris sama (hasil potong sisi yang sama dari dua poligon)
            let k = [(v[0] * 1e6).round() as i64 as u64, (v[1] * 1e6).round() as i64 as u64, (v[2] * 1e6).round() as i64 as u64];
            *idx.entry(k).or_insert_with(|| {
                m.v.push(v);
                (m.v.len() - 1) as u32
            })
        };
        for q in p {
            let ix: Vec<u32> = q.v.iter().map(|v| id(&mut m, *v)).collect();
            for k in 1..ix.len().saturating_sub(1) {
                let t = [ix[0], ix[k], ix[k + 1]];
                if t[0] != t[1] && t[1] != t[2] && t[0] != t[2] {
                    m.t.push(t);
                }
            }
        }
        m
    }
    /// volume bertanda (positif bila normal keluar)
    pub fn volume(&self) -> f64 {
        let mut v = 0.0;
        for t in &self.t {
            let (a, b, c) = (self.v[t[0] as usize], self.v[t[1] as usize], self.v[t[2] as usize]);
            v += dot(a, cross(b, c)) / 6.0;
        }
        v
    }
    /// normal keluar (balik bila volume negatif, seperti `keMf`)
    pub fn keluar(mut self) -> Mesh {
        if self.volume() < 0.0 {
            for t in &mut self.t {
                t.swap(1, 2);
            }
        }
        self
    }
    pub fn geser(&self, d: V3) -> Mesh {
        Mesh { v: self.v.iter().map(|p| [p[0] + d[0], p[1] + d[1], p[2] + d[2]]).collect(), t: self.t.clone() }
    }
}

/// a ∪ b — lokal: segitiga a dipotong hanya oleh bidang segitiga b yang kotaknya bersinggungan (dan sebaliknya),
/// lalu tiap potongan diklasifikasi dengan uji titik-dalam-mesh. Jauh lebih cepat dari BSP penuh untuk mesh besar
/// (puluhan ribu segitiga hasil RBF); BSP (`union_bsp`) tetap ada untuk perbandingan uji.
pub fn union(a: &Mesh, b: &Mesh) -> Mesh {
    let (ga, gb) = (Grid::baru(a), Grid::baru(b));
    let mut p = sisi_luar(a, b, &gb, false);
    p.extend(sisi_luar(b, a, &ga, true));
    Mesh::dari_poli(&p)
}

/// a ∪ b dengan pohon BSP (cara csg.js)
pub fn union_bsp(a: &Mesh, b: &Mesh) -> Mesh {
    let mut x = Simpul::baru(a.poli());
    let mut y = Simpul::baru(b.poli());
    x.klip_ke(&y);
    y.klip_ke(&x);
    y.balik();
    y.klip_ke(&x);
    y.balik();
    let mut p = x.semua();
    p.extend(y.semua());
    Mesh::dari_poli(&p)
}

/// sisi `m` yang berada di luar `lain`. `kedua`: potongan sebidang searah dengan `lain` dibuang
/// (satu salinan saja, seperti aturan union csg.js); sebidang berlawanan selalu dibuang.
fn sisi_luar(m: &Mesh, lain: &Mesh, g: &Grid, kedua: bool) -> Vec<Poli> {
    const D: f64 = 1e-4;
    let mut o = Vec::new();
    for q in m.poli() {
        let (lo, hi) = kotak(&q.v);
        let cal = g.calon(lain, lo, hi);
        let mut fr = vec![q];
        for k in cal {
            let t = lain.t[k];
            let Some(bd) = Bidang::dari(lain.v[t[0] as usize], lain.v[t[1] as usize], lain.v[t[2] as usize]) else { continue };
            let mut baru = Vec::with_capacity(fr.len() + 2);
            for f in &fr {
                let (mut cf, mut cb, mut d, mut bl) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
                bd.bagi(f, &mut cf, &mut cb, &mut d, &mut bl);
                baru.extend(cf);
                baru.extend(cb);
                baru.extend(d);
                baru.extend(bl);
            }
            fr = baru;
        }
        for f in fr {
            let c = pusat(&f.v);
            let n = f.b.n;
            let luar = [c[0] + n[0] * D, c[1] + n[1] * D, c[2] + n[2] * D];
            if g.dalam(lain, luar) {
                continue;
            }
            if kedua && g.dalam(lain, [c[0] - n[0] * D, c[1] - n[1] * D, c[2] - n[2] * D]) {
                continue;
            }
            o.push(f);
        }
    }
    o
}

fn kotak(v: &[V3]) -> (V3, V3) {
    let (mut lo, mut hi) = ([f64::MAX; 3], [f64::MIN; 3]);
    for p in v {
        for i in 0..3 {
            lo[i] = lo[i].min(p[i]);
            hi[i] = hi[i].max(p[i]);
        }
    }
    (lo, hi)
}

fn pusat(v: &[V3]) -> V3 {
    let n = v.len() as f64;
    let mut c = [0.0; 3];
    for p in v {
        for i in 0..3 {
            c[i] += p[i] / n;
        }
    }
    c
}

/// grid XY indeks segitiga: kandidat singgung kotak & uji titik-dalam (parity sinar vertikal ke atas)
struct Grid {
    x0: f64,
    y0: f64,
    s: f64,
    c: HashMap<(i64, i64), Vec<usize>>,
    kt: Vec<(V3, V3)>,
}

impl Grid {
    fn baru(m: &Mesh) -> Grid {
        let kt: Vec<(V3, V3)> = m.t.iter().map(|t| kotak(&[m.v[t[0] as usize], m.v[t[1] as usize], m.v[t[2] as usize]])).collect();
        let (mut x0, mut y0, mut rata) = (f64::MAX, f64::MAX, 0.0);
        for (lo, hi) in &kt {
            x0 = x0.min(lo[0]);
            y0 = y0.min(lo[1]);
            rata += (hi[0] - lo[0]).max(hi[1] - lo[1]);
        }
        let s = (2.0 * rata / kt.len().max(1) as f64).max(1e-3);
        let mut c: HashMap<(i64, i64), Vec<usize>> = HashMap::new();
        for (k, (lo, hi)) in kt.iter().enumerate() {
            for a in ((lo[0] - x0) / s).floor() as i64..=((hi[0] - x0) / s).floor() as i64 {
                for b in ((lo[1] - y0) / s).floor() as i64..=((hi[1] - y0) / s).floor() as i64 {
                    c.entry((a, b)).or_default().push(k);
                }
            }
        }
        Grid { x0, y0, s, c, kt }
    }
    fn sel(&self, x: f64, y: f64) -> (i64, i64) {
        (((x - self.x0) / self.s).floor() as i64, ((y - self.y0) / self.s).floor() as i64)
    }
    /// segitiga yang kotaknya bersinggungan dengan [lo, hi]
    fn calon(&self, _m: &Mesh, lo: V3, hi: V3) -> Vec<usize> {
        const E: f64 = 1e-6;
        let (a0, b0) = self.sel(lo[0] - E, lo[1] - E);
        let (a1, b1) = self.sel(hi[0] + E, hi[1] + E);
        let mut o = Vec::new();
        for a in a0..=a1 {
            for b in b0..=b1 {
                if let Some(l) = self.c.get(&(a, b)) {
                    for &k in l {
                        let (p, q) = self.kt[k];
                        if (0..3).all(|i| p[i] <= hi[i] + E && q[i] >= lo[i] - E) {
                            o.push(k);
                        }
                    }
                }
            }
        }
        o.sort_unstable();
        o.dedup();
        o
    }
    fn dalam(&self, m: &Mesh, p: V3) -> bool {
        let (x, y, z) = (p[0] + 3.1e-6, p[1] + 7.3e-6, p[2]);
        let Some(l) = self.c.get(&self.sel(x, y)) else { return false };
        let mut n = 0;
        for &k in l {
            let t = m.t[k];
            let (a, b, c) = (m.v[t[0] as usize], m.v[t[1] as usize], m.v[t[2] as usize]);
            let d = (b[1] - c[1]) * (a[0] - c[0]) + (c[0] - b[0]) * (a[1] - c[1]);
            if d.abs() < 1e-14 {
                continue;
            }
            let l1 = ((b[1] - c[1]) * (x - c[0]) + (c[0] - b[0]) * (y - c[1])) / d;
            let l2 = ((c[1] - a[1]) * (x - c[0]) + (a[0] - c[0]) * (y - c[1])) / d;
            let l3 = 1.0 - l1 - l2;
            if l1 < 0.0 || l2 < 0.0 || l3 < 0.0 {
                continue;
            }
            if l1 * a[2] + l2 * b[2] + l3 * c[2] > z {
                n += 1;
            }
        }
        n % 2 == 1
    }
}

/// a ∩ b
pub fn intersect(a: &Mesh, b: &Mesh) -> Mesh {
    let mut x = Simpul::baru(a.poli());
    let mut y = Simpul::baru(b.poli());
    x.balik();
    y.klip_ke(&x);
    y.balik();
    x.klip_ke(&y);
    y.klip_ke(&x);
    let mut p = x.semua();
    p.extend(y.semua());
    let mut s = Simpul::baru(p);
    s.balik();
    Mesh::dari_poli(&s.semua())
}

/// buang sisi di depan bidang n·x > off (`trimByPlane(n, off)` Manifold: simpan n·x ≥ off) —
/// dengan kotak besar sisi yang disimpan
pub fn potong_bidang(a: &Mesh, n: V3, off: f64) -> Mesh {
    if a.v.is_empty() {
        return Mesh::default();
    }
    // jari-jari mesh dari pusat koordinat (0,0,0)
    let r = a.v.iter().map(|p| dot(*p, *p).sqrt()).fold(0.0, f64::max) * 4.0 + 10.0;
    // basis bidang
    let l = dot(n, n).sqrt();
    let n = [n[0] / l, n[1] / l, n[2] / l];
    let off = off / l;
    let ax = if n[0].abs() < 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] };
    let u = {
        let c = cross(n, ax);
        let k = dot(c, c).sqrt();
        [c[0] / k, c[1] / k, c[2] / k]
    };
    let w = cross(n, u);
    let o = [n[0] * off, n[1] * off, n[2] * off];
    // kotak: alas di bidang, tinggi 2r ke arah +n
    let mut v = Vec::new();
    for h in [0.0, 2.0 * r] {
        for (su, sw) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            v.push([o[0] + u[0] * su * r + w[0] * sw * r + n[0] * h, o[1] + u[1] * su * r + w[1] * sw * r + n[1] * h, o[2] + u[2] * su * r + w[2] * sw * r + n[2] * h]);
        }
    }
    let t = vec![[0, 2, 1], [0, 3, 2], [4, 5, 6], [4, 6, 7], [0, 1, 5], [0, 5, 4], [1, 2, 6], [1, 6, 5], [2, 3, 7], [2, 7, 6], [3, 0, 4], [3, 4, 7]];
    let kotak = Mesh { v, t }.keluar();
    intersect(a, &kotak)
}

/// pecah ke bagian terhubung (berbagi verteks), besar dulu; serpihan |vol| ≤ max(1e-3, 1e-7·total) dibuang
pub fn pecah(m: &Mesh) -> (Vec<(Mesh, f64)>, usize) {
    let n = m.v.len();
    let mut par: Vec<usize> = (0..n).collect();
    fn akar(p: &mut [usize], mut x: usize) -> usize {
        while p[x] != x {
            p[x] = p[p[x]];
            x = p[x];
        }
        x
    }
    for t in &m.t {
        let (a, b, c) = (akar(&mut par, t[0] as usize), akar(&mut par, t[1] as usize), akar(&mut par, t[2] as usize));
        par[b] = a;
        let c2 = akar(&mut par, c);
        par[c2] = a;
    }
    let mut grup: HashMap<usize, Vec<[u32; 3]>> = HashMap::new();
    let mut urut = Vec::new();
    for t in &m.t {
        let k = akar(&mut par, t[0] as usize);
        grup.entry(k).or_insert_with(|| {
            urut.push(k);
            Vec::new()
        });
        grup.get_mut(&k).unwrap().push(*t);
    }
    let tot = m.volume().abs();
    let lim = 1e-3f64.max(1e-7 * tot);
    let mut o = Vec::new();
    let mut buang = 0;
    for k in urut {
        let ts = &grup[&k];
        let mut map: HashMap<u32, u32> = HashMap::new();
        let mut b = Mesh::default();
        for t in ts {
            let mut q = [0u32; 3];
            for i in 0..3 {
                q[i] = *map.entry(t[i]).or_insert_with(|| {
                    b.v.push(m.v[t[i] as usize]);
                    (b.v.len() - 1) as u32
                });
            }
            b.t.push(q);
        }
        let v = b.volume();
        if v.abs() > lim {
            o.push((b, v));
        } else {
            buang += 1;
        }
    }
    o.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    (o, buang)
}

#[cfg(test)]
mod uji {
    use super::*;

    fn kubus(c: V3, s: f64) -> Mesh {
        let mut v = Vec::new();
        for z in [0.0, 1.0] {
            for (x, y) in [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)] {
                v.push([c[0] + (x - 0.5) * s, c[1] + (y - 0.5) * s, c[2] + (z - 0.5) * s]);
            }
        }
        Mesh { v, t: vec![[0, 2, 1], [0, 3, 2], [4, 5, 6], [4, 6, 7], [0, 1, 5], [0, 5, 4], [1, 2, 6], [1, 6, 5], [2, 3, 7], [2, 7, 6], [3, 0, 4], [3, 4, 7]] }.keluar()
    }

    fn bola(c: V3, r: f64, nu: usize, nv: usize) -> Mesh {
        let mut v = vec![[c[0], c[1], c[2] + r], [c[0], c[1], c[2] - r]];
        for i in 1..nv {
            let th = std::f64::consts::PI * i as f64 / nv as f64;
            for j in 0..nu {
                let ph = 2.0 * std::f64::consts::PI * j as f64 / nu as f64;
                v.push([c[0] + r * th.sin() * ph.cos(), c[1] + r * th.sin() * ph.sin(), c[2] + r * th.cos()]);
            }
        }
        let id = |i: usize, j: usize| (2 + (i - 1) * nu + j % nu) as u32;
        let mut t = Vec::new();
        for j in 0..nu {
            t.push([0, id(1, j), id(1, j + 1)]);
            t.push([1, id(nv - 1, j + 1), id(nv - 1, j)]);
        }
        for i in 1..nv - 1 {
            for j in 0..nu {
                t.push([id(i, j), id(i + 1, j), id(i + 1, j + 1)]);
                t.push([id(i, j), id(i + 1, j + 1), id(i, j + 1)]);
            }
        }
        Mesh { v, t }.keluar()
    }

    #[test]
    fn union_lokal_sama_dengan_bsp() {
        let a = bola([0.0, 0.0, 0.0], 3.0, 40, 20);
        let b = bola([2.1, 0.7, -0.4], 2.5, 36, 18);
        let (u, ub) = (union(&a, &b), union_bsp(&a, &b));
        assert!((u.volume() - ub.volume()).abs() < 1e-6 * ub.volume(), "{} vs {}", u.volume(), ub.volume());
        assert!(u.volume() > a.volume() && u.volume() < a.volume() + b.volume());
        // terpisah: jumlah
        let c = bola([20.0, 0.0, 0.0], 1.0, 16, 8);
        assert!((union(&a, &c).volume() - a.volume() - c.volume()).abs() < 1e-9);
    }

    /// regresi: union dua mesh rapat (±20 ribu segitiga, seperti hasil RBF) dulu memakan menit dengan BSP penuh
    #[test]
    fn union_mesh_besar_cepat() {
        let a = bola([0.0, 0.0, 0.0], 30.0, 120, 60);
        let b = bola([25.0, 6.0, -3.0], 20.0, 110, 55);
        let t0 = std::time::Instant::now();
        let u = union(&a, &b);
        let dt = t0.elapsed().as_secs_f64();
        assert!(dt < 20.0, "union {dt:.1} s");
        assert!(u.volume() > a.volume() && u.volume() < a.volume() + b.volume());
        let (p, _) = pecah(&u);
        assert_eq!(p.len(), 1);
    }

    #[test]
    fn union_intersect_potong_kubus() {
        let a = kubus([0.0, 0.0, 0.0], 2.0);
        let b = kubus([1.0, 0.0, 0.0], 2.0);
        assert!((a.volume() - 8.0).abs() < 1e-9);
        assert!((union(&a, &b).volume() - 12.0).abs() < 1e-6);
        assert!((union_bsp(&a, &b).volume() - 12.0).abs() < 1e-6);
        // berimpit penuh / bergeser miring
        assert!((union(&a, &a).volume() - 8.0).abs() < 1e-6);
        let d = kubus([0.7, 0.4, -0.3], 2.0);
        assert!((union(&a, &d).volume() - union_bsp(&a, &d).volume()).abs() < 1e-6);
        assert!((intersect(&a, &b).volume() - 4.0).abs() < 1e-6);
        // simpan n·x ≥ 0.5 (n = +x): sisa 2 × 2 × 0,5
        assert!((potong_bidang(&a, [1.0, 0.0, 0.0], 0.5).volume() - 2.0).abs() < 1e-6);
        // dua kubus terpisah → 2 bagian
        let c = kubus([10.0, 0.0, 0.0], 1.0);
        let (p, buang) = pecah(&union(&a, &c));
        assert_eq!((p.len(), buang), (2, 0));
        assert!((p[0].1 - 8.0).abs() < 1e-6 && (p[1].1 - 1.0).abs() < 1e-6);
    }
}
