//! Pembentukan model: model sintetis, dari CSV (+ Lengkapi grid), dari data proyek (bor + wireframe), topografi dan pit eksisting
//! (`modelSintetis`, `modelDariCSV`, `modelProyek`, `bangunModel`).
use crate::bm::{bangun_bm, DomBm, EPar, Konsep, VeinPar};
use crate::bor::BorHasil;
use crate::model::{Domain, Grid};
use crate::permukaan::{isi_tetangga, permukaan_dari_titik, raster_permukaan, GridXY};
use crate::strdtm::Solid;

/// Parameter (objek `nilai` HTML) dengan pembaca longgar: angka atau teks numerik.
#[derive(Debug, Clone)]
pub struct Nilai(pub serde_json::Value);
impl Nilai {
    pub fn f(&self, k: &str) -> f64 {
        match &self.0[k] {
            serde_json::Value::Number(n) => n.as_f64().unwrap_or(f64::NAN),
            serde_json::Value::String(s) => crate::tabel::parse_float(s),
            serde_json::Value::Bool(b) => *b as i32 as f64,
            _ => f64::NAN,
        }
    }
    pub fn s(&self, k: &str) -> String {
        self.0[k].as_str().unwrap_or("").to_string()
    }
}

/// `Math.round` JS (setengah ke +tak hingga).
pub fn js_round(x: f64) -> f64 { (x + 0.5).floor() }

/// `mulberry32`.
pub struct Mulberry(u32);
impl Mulberry {
    pub fn baru(a: f64) -> Self { Mulberry(a as i64 as i32 as u32) }
    pub fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x6D2B79F5);
        let a = self.0;
        let mut t = (a ^ (a >> 15)).wrapping_mul(1 | a);
        t = t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t)) ^ t;
        ((t ^ (t >> 14)) as f64) / 4294967296.0
    }
}

pub fn model_sintetis(p: &Nilai) -> Grid {
    let (nx, ny, nz) = (js_round(p.f("nx")) as usize, js_round(p.f("ny")) as usize, js_round(p.f("nz")) as usize);
    let (dx, dy, dz) = (p.f("dx"), p.f("dy"), p.f("dz"));
    let (x0, y0, z0) = (p.f("x0"), p.f("y0"), p.f("z0"));
    let mut m = Grid { nx, ny, nz, dx, dy, dz, x0, y0, z0, ..Default::default() };
    let (n, c) = (nx * ny * nz, nx * ny);
    let mut rnd = Mulberry::baru(js_round(p.f("benih")));
    let (lx, ly, lz) = (nx as f64 * dx, ny as f64 * dy, nz as f64 * dz);
    let pi = std::f64::consts::PI;
    let (f1, f2) = (rnd.next() * 6.28, rnd.next() * 6.28);
    let (rl, rel) = (p.f("rlTopo"), p.f("reliefTopo"));
    m.topo = vec![0.0; c];
    for j in 0..ny {
        for i in 0..nx {
            let (u, v) = ((i as f64 + 0.5) / nx as f64, (j as f64 + 0.5) / ny as f64);
            m.topo[i + nx * j] = rl + rel * (0.6 * (2.2 * u * pi + f1).sin() * (1.6 * v * pi + f2).cos() + 0.4 * (u - 0.5));
        }
    }
    if p.s("modeTopo") != "sintetis" { m.topo.fill(rl); }
    let z_top = m.topo.iter().cloned().fold(f64::INFINITY, f64::min);
    struct Lensa { c: [f64; 3], s: [f64; 3], n: [f64; 3], w: [f64; 3], pj: f64, ek: f64, tb: f64, g: f64 }
    let mut lensa: Vec<Lensa> = Vec::new();
    for l in 0..js_round(p.f("jmlLensa")) as i64 {
        let cx = x0 + lx * (0.3 + 0.4 * rnd.next());
        let cy = y0 + ly * (0.3 + 0.4 * rnd.next());
        let cz = z0 + (lz * 0.75).min((z_top - z0) * (0.45 + 0.3 * rnd.next()));
        let st = (p.f("strikeLensa") + if l != 0 { (rnd.next() - 0.5) * 30.0 } else { 0.0 }) * pi / 180.0;
        let dp = p.f("dipLensa") * pi / 180.0;
        let s = [st.sin(), st.cos(), 0.0];
        let h = [st.cos(), -st.sin(), 0.0];
        let nn = [h[0] * dp.sin(), h[1] * dp.sin(), dp.cos()];
        let w = [nn[1] * s[2] - nn[2] * s[1], nn[2] * s[0] - nn[0] * s[2], nn[0] * s[1] - nn[1] * s[0]];
        let pj = lx.min(ly) * (0.35 + 0.25 * rnd.next());
        let ek = lz * (0.45 + 0.3 * rnd.next());
        let tb = p.f("tebalLensa") * (0.7 + 0.6 * rnd.next());
        let g = p.f("kadarPuncak") * (0.7 + 0.5 * rnd.next());
        lensa.push(Lensa { c: [cx, cy, cz], s, n: nn, w, pj, ek, tb, g });
    }
    if let Some(l) = lensa.first() { m.pusat_pit = Some([l.c[0], l.c[1]]); }
    let mut g = vec![0f32; n];
    let lat = p.f("kadarLatar");
    for k in 0..nz {
        for j in 0..ny {
            for i in 0..nx {
                let (x, y, z) = (x0 + (i as f64 + 0.5) * dx, y0 + (j as f64 + 0.5) * dy, z0 + (k as f64 + 0.5) * dz);
                let mut best = rnd.next() * lat;
                for l in &lensa {
                    let q = [x - l.c[0], y - l.c[1], z - l.c[2]];
                    let d = (q[0] * l.n[0] + q[1] * l.n[1] + q[2] * l.n[2]).abs();
                    let u = (q[0] * l.s[0] + q[1] * l.s[1] + q[2] * l.s[2]).abs();
                    let v = (q[0] * l.w[0] + q[1] * l.w[1] + q[2] * l.w[2]).abs();
                    if u > l.pj / 2.0 || v > l.ek / 2.0 { continue; }
                    let (a, b) = (u / (l.pj / 2.0), v / (l.ek / 2.0));
                    let taper = (1.0 - a * a) * (1.0 - 0.6 * (b * b));
                    let mut gg = 0.0;
                    if d < l.tb / 2.0 { gg = l.g * taper * (0.6 + 0.8 * rnd.next()); } else if d < l.tb { gg = 0.3 * l.g * taper * rnd.next(); }
                    if gg > best { best = gg; }
                }
                g[i + nx * (j + ny * k)] = best as f32;
            }
        }
    }
    m.grade = g;
    m
}

#[derive(Debug, Clone, Copy)]
pub struct Bbox { pub x1: f64, pub x2: f64, pub y1: f64, pub y2: f64 }

/// Peta kolom CSV → indeks (None = tidak ada).
pub struct PetaKolom { pub x: usize, pub y: usize, pub z: usize, pub kadar: usize, pub dens: Option<usize>, pub frac: Option<usize> }

/// `modelDariCSV`. `baris` = nilai numerik per baris (parseFloat). `wil` = kotak wilayah gambar (untuk Lengkapi grid).
pub fn model_dari_csv(p: &Nilai, baris: &[Vec<f64>], pk: &PetaKolom, wil: Option<Bbox>, mode_topo: &str) -> Result<(Grid, String), String> {
    let g = |r: &Vec<f64>, i: usize| *r.get(i).unwrap_or(&f64::NAN);
    let r: Vec<&Vec<f64>> = baris.iter().filter(|r| (g(r, pk.x) + g(r, pk.y) + g(r, pk.z)).is_finite()).collect();
    if r.is_empty() { return Err("Tidak ada baris dengan koordinat valid di CSV.".into()); }
    let langkah = |idx: usize, def: f64| -> (f64, f64, f64) {
        let mut u: Vec<f64> = r.iter().map(|row| js_round(g(row, idx) * 1000.0) / 1000.0).collect();
        u.sort_by(|a, b| a.partial_cmp(b).unwrap());
        u.dedup();
        let mut m = f64::INFINITY;
        for i in 1..u.len() { let d = u[i] - u[i - 1]; if d > 1e-6 && d < m { m = d; } }
        (if m.is_finite() { m } else { def }, u[0], *u.last().unwrap())
    };
    let ((mut dx, mut xa, mut xb), (mut dy, mut ya, mut yb), (mut dz, mut za, mut zb)) = (langkah(pk.x, p.f("dx")), langkah(pk.y, p.f("dy")), langkah(pk.z, p.f("dz")));
    let dim0 = [js_round((xb - xa) / dx) as i64 + 1, js_round((yb - ya) / dy) as i64 + 1, js_round((zb - za) / dz) as i64 + 1];
    let lengkapi = p.s("lengkapi") == "ya";
    if lengkapi {
        let bf = { let v = p.f("lengkapiBuffer"); if v.is_nan() { 0.0 } else { v.max(0.0) } };
        let nb = { let v = p.f("lengkapiBawah"); if v.is_nan() { 0.0 } else { js_round(v).max(0.0) } };
        let na = { let v = p.f("lengkapiAtas"); if v.is_nan() { 0.0 } else { js_round(v).max(0.0) } };
        let (mut x0_, mut x1_, mut y0_, mut y1_) = (xa - bf, xb + bf, ya - bf, yb + bf);
        if let Some(w) = wil { x0_ = x0_.min(w.x1 - bf); x1_ = x1_.max(w.x2 + bf); y0_ = y0_.min(w.y1 - bf); y1_ = y1_.max(w.y2 + bf); }
        xa -= ((xa - x0_) / dx - 1e-9).ceil() * dx;
        xb += ((x1_ - xb) / dx - 1e-9).ceil() * dx;
        ya -= ((ya - y0_) / dy - 1e-9).ceil() * dy;
        yb += ((y1_ - yb) / dy - 1e-9).ceil() * dy;
        za -= nb * dz;
        zb += na * dz;
    }
    let (nx, ny, nz) = (js_round((xb - xa) / dx) as usize + 1, js_round((yb - ya) / dy) as usize + 1, js_round((zb - za) / dz) as usize + 1);
    let info = if lengkapi { format!("{}×{}×{} → {}×{}×{}", dim0[0], dim0[1], dim0[2], nx, ny, nz) } else { String::new() };
    if (nx * ny * nz) as f64 > 6e6 { return Err(format!("Grid terlalu besar untuk prototipe ({nx}×{ny}×{nz}). Perbesar ukuran blok atau potong data.")); }
    let n = nx * ny * nz;
    let mut m = Grid { nx, ny, nz, dx, dy, dz, x0: xa - dx / 2.0, y0: ya - dy / 2.0, z0: za - dz / 2.0, ..Default::default() };
    m.grade = vec![0f32; n];
    if pk.dens.is_some() { m.dens = Some(vec![p.f("densitas") as f32; n]); }
    if pk.frac.is_some() { m.frac = Some(vec![0f32; n]); }
    let mut ada = vec![0u8; n];
    for row in &r {
        let (i, j, k) = (js_round((g(row, pk.x) - xa) / dx) as usize, js_round((g(row, pk.y) - ya) / dy) as usize, js_round((g(row, pk.z) - za) / dz) as usize);
        let q = i + nx * (j + ny * k);
        ada[q] = 1;
        let kd = g(row, pk.kadar);
        m.grade[q] = if kd.is_finite() && kd > 0.0 { kd as f32 } else { 0.0 };
        if let (Some(d), Some(di)) = (m.dens.as_mut(), pk.dens) { let v = g(row, di); if v.is_finite() && v > 0.0 { d[q] = v as f32; } }
        if let (Some(f), Some(fi)) = (m.frac.as_mut(), pk.frac) { let v = g(row, fi); f[q] = if v.is_finite() { v.max(0.0).min(1.0) as f32 } else { 0.0 }; }
    }
    let c = nx * ny;
    m.topo = vec![f64::NAN; c];
    for cc in 0..c {
        for k in (0..nz).rev() {
            if ada[cc + c * k] != 0 { m.topo[cc] = m.z0 + (k as f64 + 1.0) * dz; break; }
        }
    }
    if mode_topo == "puncak" {
        let q: Vec<usize> = (0..c).filter(|&i| !m.topo[i].is_nan()).collect();
        isi_tetangga(&mut m.topo, q, nx, ny);
    }
    Ok((m, info))
}

/// Sumber permukaan untuk topografi / pit (hasil muat solid atau teks CSV titik).
#[derive(Default)]
pub struct SumberPermukaan<'a> {
    pub dtm_topo: &'a [Solid],
    pub csv_topo: Option<&'a str>,
    pub dtm_pit: &'a [Solid],
    pub csv_pit: Option<&'a str>,
}

/// Bagian `bangunModel` sesudah sumber blok: topografi dan pit eksisting. `topo_dari_proyek` = M.topo sudah diisi modelProyek.
pub fn lengkapi_topo_pit(p: &Nilai, m: &mut Grid, sumber: &SumberPermukaan, topo_dari_proyek: bool) -> Result<(), String> {
    let c = m.nx * m.ny;
    let gxy = GridXY { nx: m.nx, ny: m.ny, x0: m.x0, y0: m.y0, dx: m.dx, dy: m.dy };
    let mode_topo = p.s("modeTopo");
    match mode_topo.as_str() {
        "datar" => m.topo = vec![p.f("rlTopo"); c],
        "csv" => m.topo = permukaan_dari_titik(&gxy, sumber.csv_topo.ok_or("Pilih berkas titik topografi.")?)?,
        "puncak" => {}
        "dtm" if p.s("sumber") != "proyek" || m.topo.is_empty() => {
            if sumber.dtm_topo.is_empty() { return Err("Pilih surface topografi (.str + .dtm).".into()); }
            let ms: Vec<(&[f64], &[u32])> = sumber.dtm_topo.iter().map(|s| (&s.v[..], &s.t[..])).collect();
            m.topo = raster_permukaan(&gxy, &ms);
        }
        _ => {}
    }
    if m.topo.is_empty() { return Err("Topografi belum tersedia. Pilih sumber topografi.".into()); }
    let _ = topo_dari_proyek;
    m.pit = None;
    match p.s("modePit").as_str() {
        "sintetis" => {
            let mut pit = vec![0.0; c];
            let tn = (p.f("sudutPit") * std::f64::consts::PI / 180.0).tan();
            let (cx, cy) = match m.pusat_pit { Some(pp) => (pp[0], pp[1]), None => (m.x0 + m.nx as f64 * m.dx / 2.0, m.y0 + m.ny as f64 * m.dy / 2.0) };
            for j in 0..m.ny {
                for i in 0..m.nx {
                    let (x, y) = (m.x0 + (i as f64 + 0.5) * m.dx, m.y0 + (j as f64 + 0.5) * m.dy);
                    let r = (x - cx).hypot(y - cy);
                    pit[i + m.nx * j] = m.topo[i + m.nx * j].min(p.f("rlLantaiPit") + (r - p.f("jariLantaiPit")).max(0.0) * tn);
                }
            }
            m.pit = Some(pit);
        }
        "dtm" => {
            if sumber.dtm_pit.is_empty() { return Err("Pilih surface pit (.str + .dtm).".into()); }
            let ms: Vec<(&[f64], &[u32])> = sumber.dtm_pit.iter().map(|s| (&s.v[..], &s.t[..])).collect();
            let mut s = raster_permukaan(&gxy, &ms);
            for k in 0..c { s[k] = if s[k].is_nan() { m.topo[k] } else { s[k].min(m.topo[k]) }; }
            m.pit = Some(s);
        }
        "csv" => {
            let mut s = permukaan_dari_titik(&gxy, sumber.csv_pit.ok_or("Pilih berkas titik pit eksisting.")?)?;
            for k in 0..c { s[k] = s[k].min(m.topo[k]); }
            m.pit = Some(s);
        }
        _ => {}
    }
    Ok(())
}

/// Masukan `modelProyek` (hasil pembacaan berkas).
pub struct MasukanProyek<'a> {
    pub gc: Option<&'a BorHasil>,
    pub exp: Option<&'a BorHasil>,
    pub wf_gc: &'a [Solid],
    pub wf_exp: &'a [Solid],
    pub topo: Option<&'a [Solid]>,
    pub koridor: Option<Vec<[f64; 2]>>,
}

pub struct HasilProyek {
    pub model: Grid,
    pub lubang: Vec<crate::bor::Lubang>,
    pub sampel: Vec<f64>,
    pub log: Vec<String>,
}

/// `modelProyek`: grid (otomatis / manual), block model dari wireframe + bor (IDW), KBM dan vein.
pub fn model_proyek(p: &Nilai, in_: &MasukanProyek, progres: &dyn Fn(&str, f64)) -> Result<HasilProyek, String> {
    if in_.gc.is_none() && in_.exp.is_none() { return Err("Data proyek: pilih collar dan assay bor GC dan/atau EXP.".into()); }
    let vein = p.s("veinAktif") == "ya";
    let kbm = p.s("kbmAktif") == "ya";
    if in_.wf_gc.is_empty() && in_.wf_exp.is_empty() && !vein && !kbm {
        return Err("Data proyek: pilih wireframe GC dan/atau EXP (.str + .dtm), atau aktifkan vein konseptual / block model konseptual.".into());
    }
    let mode_topo = p.s("modeTopo");
    if mode_topo == "dtm" && in_.topo.is_none_or(|t| t.is_empty()) { return Err("Pilih surface topografi (.str + .dtm).".into()); }
    let mut m: Grid;
    if p.s("modeGrid") == "manual" {
        m = Grid { nx: js_round(p.f("nx")) as usize, ny: js_round(p.f("ny")) as usize, nz: js_round(p.f("nz")) as usize, dx: p.f("dx"), dy: p.f("dy"), dz: p.f("dz"), x0: p.f("x0"), y0: p.f("y0"), z0: p.f("z0"), ..Default::default() };
    } else {
        let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
        for s in in_.wf_gc.iter().chain(in_.wf_exp) {
            for i in (0..s.v.len()).step_by(3) { for k in 0..3 { lo[k] = lo[k].min(s.v[i + k]); hi[k] = hi[k].max(s.v[i + k]); } }
        }
        if !lo[0].is_finite() {
            for b2 in [in_.gc, in_.exp].into_iter().flatten() {
                for i in (0..b2.sampel.len()).step_by(4) { for k in 0..3 { lo[k] = lo[k].min(b2.sampel[i + k]); hi[k] = hi[k].max(b2.sampel[i + k]); } }
            }
        }
        let b = p.f("bufferGrid");
        let mut zt = hi[2];
        if let Some(tm) = in_.topo.filter(|_| mode_topo == "dtm") {
            for s in tm {
                for i in (0..s.v.len()).step_by(3) {
                    let (x, y) = (s.v[i], s.v[i + 1]);
                    if x >= lo[0] - b && x <= hi[0] + b && y >= lo[1] - b && y <= hi[1] + b { zt = zt.max(s.v[i + 2]); }
                }
            }
        }
        if mode_topo == "datar" { zt = zt.max(p.f("rlTopo")); }
        let (dx, dy, dz) = (p.f("dx"), p.f("dy"), p.f("dz"));
        let x0 = ((lo[0] - b) / dx).floor() * dx;
        let y0 = ((lo[1] - b) / dy).floor() * dy;
        let z0 = ((lo[2] - dz) / dz).floor() * dz;
        m = Grid { dx, dy, dz, x0, y0, z0, nx: ((hi[0] + b - x0) / dx).ceil() as usize, ny: ((hi[1] + b - y0) / dy).ceil() as usize, nz: ((zt - z0) / dz).ceil() as usize + 1, ..Default::default() };
    }
    let n = m.nx * m.ny * m.nz;
    if n as f64 > 4e6 { return Err(format!("Grid {}×{}×{} ({n} blok) terlalu besar untuk prototipe. Perbesar ukuran blok, kurangi buffer, atau atur grid manual.", m.nx, m.ny, m.nz)); }
    if let Some(tm) = in_.topo.filter(|_| mode_topo == "dtm") {
        let ms: Vec<(&[f64], &[u32])> = tm.iter().map(|s| (&s.v[..], &s.t[..])).collect();
        m.topo = raster_permukaan(&GridXY { nx: m.nx, ny: m.ny, x0: m.x0, y0: m.y0, dx: m.dx, dy: m.dy }, &ms);
    }
    let ambil = |pil: &str| -> Vec<f64> {
        let mut a: Vec<f64> = Vec::new();
        if pil != "exp" { if let Some(b) = in_.gc { a.extend_from_slice(&b.sampel); } }
        if pil != "gc" { if let Some(b) = in_.exp { a.extend_from_slice(&b.sampel); } }
        a
    };
    let sol = |s: &[Solid]| s.iter().map(|x| crate::bm::SolidBm { nama: x.nama.clone(), v: x.v.clone(), t: x.t.clone() }).collect::<Vec<_>>();
    let mut dom: Vec<DomBm> = Vec::new();
    if !in_.wf_gc.is_empty() { dom.push(DomBm { nama: "GC".into(), solids: sol(in_.wf_gc), sampel: ambil(&p.s("sampelGC")), konsep: None }); }
    if !in_.wf_exp.is_empty() { dom.push(DomBm { nama: "EXP".into(), solids: sol(in_.wf_exp), sampel: ambil(&p.s("sampelEXP")), konsep: None }); }
    if kbm {
        dom.push(DomBm { nama: "KBM".into(), solids: vec![], sampel: ambil("semua"),
            konsep: Some(Konsep { cutoff: p.f("kbmCutoff"), radius: p.f("kbmJarak"), min_s: p.f("kbmMinSampel"), k: p.f("kbmK"), pangkat: p.f("kbmPangkat") }) });
    }
    let mut e = EPar { nsub: p.f("nsub"), pangkat: p.f("pangkatIDW"), k: p.f("kTetangga"), radius: p.f("radiusIDW"), min_s: p.f("minSampel"), cap_pct: p.f("capPersen"), vein: None };
    if vein {
        let g = in_.koridor.clone().ok_or("Vein konseptual: pilih polyline STR garis tengah koridor.")?;
        if g.len() < 2 { return Err("Vein konseptual: polyline koridor butuh minimal 2 titik.".into()); }
        let mut all: Vec<f64> = Vec::new();
        for b in [in_.gc, in_.exp].into_iter().flatten() { all.extend_from_slice(&b.intercept); }
        e.vein = Some(VeinPar { garis: g, lebar: p.f("lebarKoridor"), cutoff: p.f("cutoffVein"), luar_wf: p.s("luarWf") == "ya", mmw: p.f("mmw"), top: p.f("topVein"),
            tmin: p.f("tebalMin"), tmaks: p.f("tebalMaks"), bin: p.f("binVein"), radius: p.f("radiusVein"), k: p.f("kVein"), min_s: p.f("minSVein"), pangkat: p.f("pangkatVein"),
            intercept: all, semua_solid: sol(&in_.wf_gc.iter().chain(in_.wf_exp).cloned().collect::<Vec<_>>()) });
    }
    let h = bangun_bm(&m, &dom, &e, progres);
    m.dom = h.iter().map(|d| Domain { nama: d.nama.clone(), frac: Some(d.frac.clone()), grade: d.grade.clone() }).collect();
    m.grade = vec![0f32; n];
    m.frac = None;
    for d in &h { for q in 0..n { if d.frac[q] > 0.0 && d.grade[q] > m.grade[q] { m.grade[q] = d.grade[q]; } } }
    let mut lubang = Vec::new();
    for b in [in_.gc, in_.exp].into_iter().flatten() { lubang.extend(b.lubang.iter().cloned()); }
    Ok(HasilProyek { model: m, lubang, sampel: ambil("semua"), log: h.iter().filter_map(|d| d.info.clone()).collect() })
}
