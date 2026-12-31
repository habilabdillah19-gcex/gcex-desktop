//! Grade × tonnage per periode jadwal *Tarik jalur alat* (a36 `gtNeed` / `gtPhase` / `gtAgg`) dan jadwal *Turun per bench* (a39 `schElev`).
//! Tiap blok (atau sub-blok minimumnya) masuk ke periode saat kotak jadwal di atasnya digali melewati pusatnya; ruang galian tanpa blok = waste.
use crate::cadangan::{Aturan, Cakupan, each_kol, sub_n};
use crate::jalur::{Rentang, Simulasi, Tugas};
use crate::laporan_bm::{Ambil, Isi, Jumlah, Raster, Rekaman, jendela};
use crate::mdl::ModelBlok;

pub struct Laporan {
    /// rekaman: `bi` = jam ke-, dengan armada di `fleet`
    pub rek: Vec<Rekaman>,
    pub fleet: Vec<u8>,
    /// kotak jadwal tiap rekaman
    pub kotak: Vec<u32>,
    pub isi: Isi,
    pub n_in: usize,
    /// ruang galian di luar block model (BCM, dihitung waste)
    pub unc: f64,
    /// blok di jendela kerja
    pub n_jendela: usize,
}

/// `gtRun`: jendela kerja lalu penugasan blok. `topo` = raster topografi aktif (saringan pembaca GC-Ex).
pub fn hitung(m: &ModelBlok, s: &Simulasi, topo: &Raster, a: &Aturan) -> Result<Laporan, String> {
    if !m.num.contains_key(&a.attr) {
        return Err(format!("Atribut kadar \"{}\" tidak ada di block model.", a.attr));
    }
    if s.np == 0 {
        return Err("Jalankan simulasi Pit Schedule dulu.".into());
    }
    let g = &s.g;
    let n = g.nx * g.ny;
    // gtNeed: kotak grid × RL (dasar galian … topografi)
    let mut k = [1e18f64, -1e18, 1e18, -1e18];
    for (i, j) in [(0, 0), (g.nx, 0), (g.nx, g.ny), (0, g.ny)] {
        let p = g.sudut(i as f64, j as f64);
        k = [k[0].min(p[0]), k[1].max(p[0]), k[2].min(p[1]), k[3].max(p[1])];
    }
    let akhir = s.permukaan(Some(s.np - 1));
    let (mut zlo, mut zhi) = (1e18f64, -1e18f64);
    for c in 0..n {
        if !g.z0[c].is_finite() {
            continue;
        }
        zhi = zhi.max(g.z0[c] as f64);
        if s.first[c].is_some() {
            zlo = zlo.min(akhir[c] as f64);
        }
    }
    if !(zlo < 1e17) {
        zlo = zhi;
    }
    let mw = jendela(m, k, zlo, zhi, topo);
    let m = &mw;
    // riwayat penggalian per kotak: (jam, RL sesudah digali, armada), jam naik
    let mut riw: Vec<Vec<(usize, f64, u8)>> = vec![Vec::new(); n];
    for (p, d) in s.dc.iter().enumerate() {
        for &(c, z, f) in d {
            riw[c as usize].push((p, z as f64, f));
        }
    }
    let gr = &m.num[&a.attr];
    let sga = a.sg.as_ref().and_then(|s| m.num.get(s));
    let mut o = Laporan { rek: Vec::new(), fleet: Vec::new(), kotak: Vec::new(), isi: Isi::default(), n_in: 0, unc: 0.0, n_jendela: m.n };
    let smin = m.sub_min();
    let am = Ambil::baru(m, a);
    o.isi = am.isi.clone();
    let kotak = |x: f64, y: f64| g.kotak(x, y).filter(|&c| !riw[c].is_empty() && !g.z0[c].is_nan());
    for b in 0..m.n {
        let vol = m.sx[b] as f64 * m.sy[b] as f64 * m.sz[b] as f64;
        let sg = sga.map_or(a.sgc, |v| v[b] as f64);
        let sg = if sg >= 0.0 { sg } else { a.sgc };
        let kd = gr[b] as f64;
        let kc = a.kelas_dari(kd);
        let mut catat = |c: usize, h: &(usize, f64, u8), f: f64| {
            o.kotak.push(c as u32);
            let (kat, x) = am.blok(b);
            o.rek.push(Rekaman { bi: h.0, kc, t: vol * sg * f, g: kd, vol: vol * f, kat, x });
            o.fleet.push(h.2);
        };
        let ns = sub_n(m, &smin, b);
        if ns[0] * ns[1] * ns[2] > 1 {
            // blok induk octree: tiap sub-blok ke kotak & periodenya sendiri
            let mut w: Vec<((usize, usize), f64)> = Vec::new();
            each_kol(m, ns, b, |x, y, kol| {
                let Some(c) = kotak(x, y) else { return };
                let mut isi = |h: usize, f: f64| match w.iter_mut().find(|q| q.0 == (c, h)) {
                    Some(q) => q.1 += f,
                    None => w.push(((c, h), f)),
                };
                if a.proporsional {
                    let mut zp = g.z0[c] as f64;
                    for (h, q) in riw[c].iter().enumerate() {
                        let f = kol.irisan(q.1, zp);
                        if f > 0.0 {
                            isi(h, f);
                        }
                        zp = q.1;
                    }
                    return;
                }
                // sub-blok masuk ke penggalian pertama yang melewati pusatnya; dicatat dari bawah ke atas
                let mut e = kol.rentang(f64::NEG_INFINITY, g.z0[c] as f64, true).1;
                let mut l: Vec<(usize, i64)> = Vec::new();
                for (h, q) in riw[c].iter().enumerate() {
                    let a = kol.rentang(q.1, f64::INFINITY, true).0;
                    if a <= e {
                        l.push((h, e - a + 1));
                        e = a - 1;
                    }
                }
                for (h, jml) in l.into_iter().rev() {
                    isi(h, jml as f64 * kol.w);
                }
            });
            w.iter().for_each(|((c, h), f)| catat(*c, &riw[*c][*h], *f));
            o.n_in += usize::from(!w.is_empty());
            continue;
        }
        let Some(c) = kotak(m.x[b], m.y[b]) else { continue };
        let (zt, cz, hz) = (g.z0[c] as f64, m.z[b], m.sz[b] as f64 / 2.0);
        if !a.proporsional {
            if let Some(h) = riw[c].iter().find(|h| h.1 < cz).filter(|_| cz < zt) {
                catat(c, h, 1.0);
                o.n_in += 1;
            }
            continue;
        }
        let mut zp = zt;
        for h in &riw[c] {
            let (top, bot) = (zp.min(cz + hz), h.1.max(cz - hz));
            if top > bot {
                catat(c, h, (top - bot) / (2.0 * hz));
                o.n_in += 1;
            }
            zp = h.1;
        }
    }
    // ruang galian tanpa blok → waste (volume × SG konstanta)
    let cov = Cakupan::baru(m);
    let sgc = if a.sgc != 0.0 && !a.sgc.is_nan() { a.sgc } else { 2.6 };
    for c in (0..n).filter(|&c| !g.z0[c].is_nan()) {
        let p = g.sudut((c % g.nx) as f64 + 0.5, (c / g.nx) as f64 + 0.5);
        let mut zp = g.z0[c] as f64;
        for (i, h) in riw[c].iter().enumerate() {
            let u = cov.unc(m, p[0], p[1], h.1, zp, i == 0) * g.bx * g.by;
            if u > 1e-3 {
                let (kat, x) = am.kosong();
                o.rek.push(Rekaman { bi: h.0, kc: -1, t: u * sgc, g: f64::NAN, vol: u, kat, x });
                o.fleet.push(h.2);
                o.kotak.push(c as u32);
                o.unc += u;
            }
            zp = h.1;
        }
    }
    Ok(o)
}

impl Laporan {
    /// kelas blok terakhir yang tergali di tiap kotak sampai jam `p` (`schPaint` "kelas material"): None = belum tergali, −1 = waste
    pub fn kelas_kotak(&self, p: usize, n: usize) -> Vec<Option<i32>> {
        let mut o: Vec<Option<(usize, i32)>> = vec![None; n];
        for (r, &c) in self.rek.iter().zip(&self.kotak) {
            if r.bi <= p && o[c as usize].is_none_or(|q| r.bi >= q.0) {
                o[c as usize] = Some((r.bi, r.kc));
            }
        }
        o.into_iter().map(|q| q.map(|q| q.1)).collect()
    }

    /// `gtAgg`: jumlah per periode (dan per armada bila `nf` > 1) untuk `k` kelas; total di akhir
    pub fn agregasi(&self, r: &[Rentang], np: usize, k: usize, nf: usize) -> (Vec<Vec<Jumlah>>, Jumlah) {
        let mut pita = vec![usize::MAX; np];
        for (i, q) in r.iter().enumerate() {
            pita[q.a..=q.b].fill(i);
        }
        let mut rows = vec![vec![Jumlah::rinci(k, &self.isi); nf.max(1)]; r.len()];
        let mut tot = Jumlah::rinci(k, &self.isi);
        for (q, f) in self.rek.iter().zip(&self.fleet) {
            let Some(b) = rows.get_mut(pita[q.bi]) else { continue };
            let kk = if q.kc < 0 { k } else { q.kc as usize };
            b[if nf > 1 { *f as usize } else { 0 }].tambah(kk, q);
            tot.tambah(kk, q);
        }
        (rows, tot)
    }
}

/// `schElev`: seluruh isi batas fase digali lapis demi lapis. `des` = id desain lantai (kosong = kedalaman tetap maks(`dz`, 30) m).
pub fn tugas_area(id: f64, bnd: &[[f64; 3]], des: Option<&str>, dz: f64) -> Tugas {
    // schAdd: arah maju = azimut sisi terpanjang
    let (mut sisi, mut adv) = (0.0, 0.0);
    for (i, a) in bnd.iter().enumerate() {
        let b = bnd[(i + 1) % bnd.len()];
        let l = (b[0] - a[0]).hypot(b[1] - a[1]);
        if l > sisi {
            sisi = l;
            let az = crate::jsmath::atan2(b[0] - a[0], b[1] - a[1]) * 180.0 / std::f64::consts::PI + 360.0;
            adv = ((az % 360.0) + 0.5).floor();
        }
    }
    let mut t = Tugas { id, nm: "Area fase (turun per elevasi)".into(), pts: bnd.to_vec(), jenis: "poly".into(), adv, fv: 5.0, ..Default::default() };
    match des {
        Some(d) => (t.fm, t.fd) = ("des".into(), d.into()),
        None => (t.fm, t.fv) = ("depth".into(), dz.max(30.0)),
    }
    t
}
