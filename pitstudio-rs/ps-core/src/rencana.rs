//! Rencana tambang a54 `plRun` — cara gali **Klik blok** (antrean klik, kunci periode, isi otomatis a103) dan
//! **Otomatis non-pintar** (`sq.smart === false`; mode otomatis pintar = [`crate::jadwal::jalankan`] / `apRun`).
//! Port setia dari Pit Studio HTML 0.1.39 (diuji terhadap `data/jadwal/pl_*.json`, `data/ekspor_jadwal_pl.js`).
//! Masukan blok, fleet dan kalender sama dengan [`crate::jadwal`].

use crate::jadwal::{Fleet, InputJadwal, Pengaturan, PeriodeKal, ap_cone, js_num, truthy};
use indexmap::{IndexMap, IndexSet};
use std::collections::HashMap;

/// Antrean klik & kunci (state `PL` HTML).
#[derive(Debug, Clone, Default)]
pub struct Klik {
    /// cara gali manual (`c.mode !== "auto"`)
    pub man: bool,
    /// `c.fillAuto`: sisa blok yang tidak diklik diisi otomatis
    pub isi_otomatis: bool,
    /// `PL.q` (kunci blok "k|s|b", urut klik) dan `PL.qN` (jumlah klik yang dipakai)
    pub antrean: Vec<String>,
    pub n_antrean: usize,
    /// `PL.lock`: blok → indeks periode (urut sisipan)
    pub kunci: Vec<(String, usize)>,
}

#[derive(Debug, Clone, Default)]
pub struct PeriodePl {
    pub p: usize,
    pub lab: String,
    pub shifts: f64,
    pub cap: f64,
    pub fc: Vec<f64>,
    pub fu: Vec<f64>,
    /// indeks blok (urut pertama kali disentuh)
    pub blok: Vec<usize>,
    pub vol: f64,
    pub ore: f64,
    pub met: f64,
    pub wv: f64,
    pub wt: f64,
    /// blok yang digali melanggar aturan (kerucut / akses)
    pub viol: usize,
}

#[derive(Debug, Clone, Default)]
pub struct HasilPl {
    pub periode: Vec<PeriodePl>,
    /// blok selesai → periode (urut selesai)
    pub selesai: IndexMap<usize, usize>,
    /// blok sebagian → fraksi sisa
    pub sebagian: IndexMap<usize, f64>,
    /// blok → [(periode, fraksi, fleet)]
    pub bagian: IndexMap<usize, Vec<(usize, f64, usize)>>,
    pub fleet_blok: IndexMap<usize, usize>,
    /// blok belum / belum selesai (urut peringkat)
    pub sisa: Vec<usize>,
    /// blok yang diisi otomatis (tidak diklik)
    pub isi: IndexSet<usize>,
}

fn n(v: Option<&serde_json::Value>) -> f64 {
    js_num(v)
}

/// `plRun()` (lapis inti a54; pembungkus a55/a102 hanya tampilan, a68 mengalihkan mode otomatis pintar ke apRun)
pub fn jalankan_pl(inp: &InputJadwal, cfg: &Pengaturan, fleet: &[Fleet], kal: &[PeriodeKal], kl: &Klik) -> Result<HasilPl, String> {
    let (tg, sq) = (&cfg.tg, &cfg.sq);
    let b = &inp.blok;
    let caps: Vec<f64> = fleet.iter().map(|f| f.cap).collect();
    if !caps.iter().any(|&v| v > 0.0) {
        return Err("Kapasitas fleet 0 — atur unit di Pengaturan unit.".into());
    }
    let (ds, db) = (n(sq.get("ds")), n(sq.get("db")));
    let strip = sq.get("mode").and_then(|v| v.as_str()) == Some("strip");
    let rank = |i: usize| -> [f64; 3] {
        let o = &b[i];
        let (s, bb) = (o.s as f64 * ds, o.b as f64 * db);
        if strip { [s, -o.k as f64, bb] } else { [-o.k as f64, s, bb] }
    };
    let mut bs: Vec<usize> = (0..b.len()).collect();
    bs.sort_by(|&x, &y| {
        let (p, q) = (rank(x), rank(y));
        let c = |a: f64, z: f64| a - z;
        let d = [c(p[0], q[0]), c(p[1], q[1]), c(p[2], q[2])];
        let v = if d[0] != 0.0 && !d[0].is_nan() { d[0] } else if d[1] != 0.0 && !d[1].is_nan() { d[1] } else { d[2] };
        v.partial_cmp(&0.0).unwrap_or(std::cmp::Ordering::Equal)
    });
    let m: HashMap<&str, usize> = b.iter().enumerate().map(|(i, o)| (o.key.as_str(), i)).collect();
    let by_ksb: HashMap<(i32, i32, i32), usize> = b.iter().enumerate().map(|(i, o)| ((o.k, o.s, o.b), i)).collect();
    let has = |k: i32, s: i32, bb: i32| by_ksb.get(&(k, s, bb)).copied();
    // kolom (urut kemunculan di X.B), blok di kolom urut bench atas → bawah
    let mut kol_id: IndexMap<(i32, i32), usize> = IndexMap::new();
    let mut kol: Vec<Vec<usize>> = Vec::new();
    let mut kol_blok = vec![0usize; b.len()];
    for (i, o) in b.iter().enumerate() {
        let nk = kol_id.len();
        let c = *kol_id.entry((o.s, o.b)).or_insert(nk);
        if c == kol.len() {
            kol.push(Vec::new());
        }
        kol[c].push(i);
        kol_blok[i] = c;
    }
    for a in kol.iter_mut() {
        a.sort_by(|&p, &q| b[q].k.cmp(&b[p].k));
    }
    let prec = truthy(sq.get("prec"));
    let acc = truthy(sq.get("acc"));
    let cn = prec.then(|| ap_cone(b, &inp.grid, sq, inp.bh, &kol_blok, kol.len()));
    let (tg_bcm, tg_ore, tg_gmin, tg_sr) = (n(tg.get("bcm")), n(tg.get("ore")), n(tg.get("gmin")), n(tg.get("srmax")));

    let mut selesai: IndexMap<usize, usize> = IndexMap::new();
    let mut rem: IndexMap<usize, f64> = IndexMap::new();
    let mut bagian: IndexMap<usize, Vec<(usize, f64, usize)>> = IndexMap::new();
    let mut fleet_blok: IndexMap<usize, usize> = IndexMap::new();

    // ok(o): kerucut lereng kerja (a104) + akses (blok sebelumnya di strip / strip sebelumnya)
    let ok = |o: usize, selesai: &IndexMap<usize, usize>, rem: &IndexMap<usize, f64>| -> bool {
        let q = &b[o];
        if let Some(cn) = &cn {
            let d_max = (cn.kmax - q.k) as f64 * cn.r1 + cn.eps;
            for &(ck, d) in &cn.nb[kol_blok[o]] {
                if d > d_max {
                    break;
                }
                let t = kol[ck].iter().find(|&&x| !selesai.contains_key(&x)).map(|&x| b[x].k as f64).unwrap_or(-1e9);
                if t <= q.k as f64 {
                    continue;
                }
                if d <= (t - q.k as f64) * cn.r1 + cn.eps {
                    return false;
                }
            }
        }
        if acc {
            let pb = (q.b as f64 - db) as i32;
            let ps = (q.s as f64 - ds) as i32;
            let a1 = match has(q.k, q.s, pb) {
                None => true,
                Some(x) => selesai.contains_key(&x) || rem.contains_key(&x),
            };
            let a2 = has(q.k, ps, q.b).is_some_and(|x| selesai.contains_key(&x));
            if !a1 && !a2 {
                return false;
            }
        }
        true
    };

    let mut per: Vec<PeriodePl> = kal
        .iter()
        .enumerate()
        .map(|(p, q)| PeriodePl {
            p,
            lab: q.lab.clone(),
            shifts: q.shifts,
            cap: caps.iter().fold(0.0, |a, v| a + v) * q.shifts,
            fc: caps.iter().map(|v| v * q.shifts).collect(),
            fu: vec![0.0; caps.len()],
            ..Default::default()
        })
        .collect();
    let mut last_o: Option<usize> = None;
    let mut isi: IndexSet<usize> = IndexSet::new();
    // Map JS `PL.lock`: set ulang kunci yang sama tidak memindah posisi; kunci yang bukan blok tetap dihitung di anyLock
    let kunci: Vec<(Option<usize>, usize)> = {
        let mut k: IndexMap<&str, usize> = IndexMap::new();
        for (key, p) in &kl.kunci {
            k.insert(key.as_str(), *p);
        }
        k.into_iter().map(|(key, p)| (m.get(key).copied(), p)).collect()
    };
    let lock_of = |i: usize| kunci.iter().find(|x| x.0 == Some(i)).map(|x| x.1);
    let q: Vec<usize> = kl.antrean.iter().take(kl.n_antrean.min(kl.antrean.len())).filter_map(|k| m.get(k.as_str()).copied()).collect();
    let mut qi = 0usize;
    let mut idle = 0;
    for pi in 0..per.len() {
        let (cap, p_no) = (per[pi].cap, per[pi].p);
        let lim = if tg_bcm > 0.0 { cap.min(tg_bcm) } else { cap };
        let any_lock = kunci.iter().any(|x| x.1 >= p_no);
        let work = !rem.is_empty()
            || any_lock
            || if kl.man {
                q.iter().any(|k| !selesai.contains_key(k)) || (kl.isi_otomatis && bs.iter().any(|k| !selesai.contains_key(k)))
            } else {
                bs.iter().any(|k| !selesai.contains_key(k))
            };
        if !work {
            break;
        }
        let mut take = |o: usize, p0: &mut PeriodePl, f: f64, rem: &mut IndexMap<usize, f64>, selesai: &mut IndexMap<usize, usize>, last_o: &mut Option<usize>| -> f64 {
            let mut r = rem.get(&o).copied().unwrap_or(1.0);
            let f = f.min(r);
            if !(f > 1e-6) {
                return 0.0;
            }
            *last_o = Some(o);
            r -= f;
            rem.insert(o, r);
            if !p0.blok.contains(&o) {
                p0.blok.push(o);
            }
            let x = &b[o];
            p0.vol += x.vol * f;
            p0.ore += x.ore * f;
            p0.met += x.met * f;
            p0.wv += x.wv.unwrap_or(x.vol) * f;
            p0.wt += x.waste * f;
            let (mut fi, mut best) = (0usize, -1e18f64);
            for (i, v) in p0.fc.iter().enumerate() {
                let d = v - p0.fu[i];
                if d > best {
                    best = d;
                    fi = i;
                }
            }
            p0.fu[fi] += x.vol * f;
            fleet_blok.entry(o).or_insert(fi);
            bagian.entry(o).or_default().push((p0.p, f, fi));
            if r <= 1e-6 {
                selesai.insert(o, p0.p);
                rem.shift_remove(&o);
            }
            f
        };
        // 1. blok terkunci ke periode ini (seluruh sisanya)
        for &(key, pp) in &kunci {
            let Some(key) = key else { continue };
            if pp == p_no && !selesai.contains_key(&key) {
                if !ok(key, &selesai, &rem) {
                    per[pi].viol += 1;
                }
                take(key, &mut per[pi], 1.0, &mut rem, &mut selesai, &mut last_o);
            }
        }
        let mut guard = 0;
        while guard < 200000 && lim - per[pi].vol > 1e-3 {
            guard += 1;
            let mut o: Option<usize> = None;
            let mut from_fill = false;
            // 2. blok yang sedang digali (sebagian) dilanjutkan
            for &key in rem.keys() {
                if !selesai.contains_key(&key) && !lock_of(key).is_some_and(|x| x != p_no) {
                    o = Some(key);
                    break;
                }
            }
            // 3. manual: urutan klik
            if o.is_none() && kl.man {
                while qi < q.len() && (selesai.contains_key(&q[qi]) || lock_of(q[qi]).is_some_and(|x| x != p_no)) {
                    qi += 1;
                }
                if qi < q.len() {
                    o = Some(q[qi]);
                    if !ok(q[qi], &selesai, &rem) {
                        per[pi].viol += 1;
                    }
                }
            }
            // 4. otomatis (atau sisa setelah antrean manual bila dipilih)
            if o.is_none() && (!kl.man || kl.isi_otomatis) {
                let mut e: Vec<usize> = bs
                    .iter()
                    .copied()
                    .filter(|x| !selesai.contains_key(x) && !rem.contains_key(x) && lock_of(*x).is_none() && !q.contains(x) && ok(*x, &selesai, &rem))
                    .collect();
                // a103: Klik blok + isi otomatis → hanya blok teratas kolomnya, dari yang terdekat dengan blok terakhir
                if kl.man && !e.is_empty() {
                    let e2: Vec<usize> = e
                        .iter()
                        .copied()
                        .filter(|&x| {
                            let w = &b[x];
                            match has(w.k + 1, w.s, w.b) {
                                None => true,
                                Some(a) => selesai.contains_key(&a),
                            }
                        })
                        .collect();
                    if !e2.is_empty() {
                        e = e2;
                    }
                    if let Some(l0) = last_o {
                        let l0 = &b[l0];
                        let dd = |x: usize| {
                            let w = &b[x];
                            ((w.s - l0.s).abs() + (w.b - l0.b).abs() + 2 * (w.k - l0.k).abs()) as f64
                        };
                        let mut v: Vec<(f64, usize, usize)> = e.iter().enumerate().map(|(i, &x)| (dd(x), i, x)).collect();
                        v.sort_by(|a, c| (a.0 - c.0).partial_cmp(&0.0).unwrap().then((a.1 as f64 - c.1 as f64).partial_cmp(&0.0).unwrap()));
                        e = v.into_iter().map(|x| x.2).collect();
                    }
                }
                if !e.is_empty() {
                    o = Some(e[0]);
                    from_fill = kl.man;
                    let p0 = &per[pi];
                    let sr = if p0.ore > 0.0 { p0.wv / p0.ore } else { f64::INFINITY };
                    if tg_ore > 0.0 && p0.ore < tg_ore {
                        let eo = e.iter().copied().find(|&x| b[x].ore > 0.0 && (!(tg_gmin > 0.0) || b[x].g.unwrap_or(f64::NAN) >= tg_gmin));
                        if let Some(eo) = eo
                            && (if tg_sr > 0.0 { sr > tg_sr } else { true })
                        {
                            o = Some(eo);
                        }
                    } else if tg_sr > 0.0 && sr > tg_sr {
                        if let Some(eo) = e.iter().copied().find(|&x| b[x].ore > 0.0) {
                            o = Some(eo);
                        }
                    }
                }
            }
            let Some(o) = o else { break };
            if from_fill {
                isi.insert(o);
            }
            let r0 = rem.get(&o).copied().unwrap_or(1.0);
            let f = r0.min((lim - per[pi].vol) / b[o].vol.max(1e-9));
            if take(o, &mut per[pi], f, &mut rem, &mut selesai, &mut last_o) <= 1e-6 {
                break;
            }
        }
        if per[pi].shifts > 0.0 && per[pi].blok.is_empty() {
            idle += 1;
            if idle > 3 {
                break;
            }
        } else if !per[pi].blok.is_empty() {
            idle = 0;
        }
    }
    // periode sesudah berhenti tetap ada di P (kosong) → buang periode kosong di ujung
    while per.last().is_some_and(|x| x.blok.is_empty()) {
        per.pop();
    }
    let sisa: Vec<usize> = bs.iter().copied().filter(|x| !selesai.contains_key(x)).collect();
    Ok(HasilPl { periode: per, selesai, sebagian: rem, bagian, fleet_blok, sisa, isi })
}

/// hasil klik satu blok di 3D (`plQClick`)
#[derive(Debug, Clone, PartialEq)]
pub enum HasilKlik {
    /// indeks blok yang masuk antrean
    Masuk(usize),
    /// indeks blok yang dikeluarkan (Shift + klik)
    Keluar(usize),
    /// kolom ini masih menunggu Jalankan (blok yang sudah dipilih)
    Menunggu(usize),
    /// kolom sudah sampai bench terbawah
    Dasar,
    /// tidak ada klik yang bisa dikeluarkan
    SudahJalan,
}

impl Klik {
    /// `plQClick(o, shift)`: klik kolom yang sudah dijalankan = turun ke bench berikutnya
    pub fn klik(&mut self, b: &[crate::jadwal::BlokJ], i: usize, shift: bool) -> HasilKlik {
        let di: HashMap<&str, usize> = b.iter().enumerate().map(|(i, o)| (o.key.as_str(), i)).collect();
        let kol = |o: &crate::jadwal::BlokJ| o.s == b[i].s && o.b == b[i].b;
        let col: Vec<(usize, usize)> = self.antrean.iter().enumerate().filter_map(|(ix, k)| di.get(k.as_str()).filter(|&&q| kol(&b[q])).map(|&q| (q, ix))).collect();
        let tunggu: Vec<&(usize, usize)> = col.iter().filter(|x| x.1 >= self.n_antrean).collect();
        if shift {
            let Some(&&(q, ix)) = tunggu.last() else { return HasilKlik::SudahJalan };
            self.antrean.remove(ix);
            return HasilKlik::Keluar(q);
        }
        if let Some(x) = tunggu.first() {
            return HasilKlik::Menunggu(x.0);
        }
        let mut pilih = i;
        if let Some(dalam) = col.iter().map(|x| b[x.0].k).min() {
            let Some(q) = (0..b.len()).filter(|&q| kol(&b[q]) && b[q].k < dalam && b[q].k >= dalam - 60).max_by_key(|&q| b[q].k) else {
                return HasilKlik::Dasar;
            };
            pilih = q;
        }
        self.antrean.push(b[pilih].key.clone());
        HasilKlik::Masuk(pilih)
    }
}

impl HasilPl {
    /// bentuk umum hasil jadwal (lini waktu, animasi alat, CSV) dari hasil Klik blok
    pub fn ke_jadwal(&self, inp: &InputJadwal, nf: usize) -> crate::jadwal::HasilJadwal {
        let mut periode: Vec<crate::jadwal::PeriodeHasil> = self
            .periode
            .iter()
            .map(|q| crate::jadwal::PeriodeHasil {
                p: q.p,
                lab: q.lab.clone(),
                cap: q.cap,
                fc: q.fc.clone(),
                fu: q.fu.clone(),
                blok: q.blok.clone(),
                vol: q.vol,
                ore: q.ore,
                met: q.met,
                wv: q.wv,
                wt: q.wt,
                sr: if q.ore > 0.0 { q.wv / q.ore } else { f64::INFINITY },
                g: (q.ore > 0.0).then(|| q.met / q.ore),
                miss: q.viol > 0,
                viol: q.viol,
                pos: vec![Vec::new(); nf],
                ..Default::default()
            })
            .collect();
        for q in &mut periode {
            for &i in &q.blok {
                for &(p, f, fi) in self.bagian.get(&i).into_iter().flatten() {
                    if p == q.p {
                        q.frac.push((i, f));
                        q.frac_fleet.push(fi);
                        q.pos[fi].push(i);
                    }
                }
            }
        }
        let mut selesai = vec![None; inp.blok.len()];
        for (&i, &p) in &self.selesai {
            selesai[i] = Some(p);
        }
        crate::jadwal::HasilJadwal { periode, selesai, sisa: self.sisa.clone(), stop: None, ok_pct: 100, n_relax: 0, buka: Vec::new(), lock: "sr".into(), lock_on: false }
    }
}
