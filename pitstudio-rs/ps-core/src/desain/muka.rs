//! a31 **Desain dari face position**: hasil akhir jadwal jalur alat (jejak kotak tergali + lantai dominan) dijadikan pit
//! berbench. Tahap 1 mencoba geser batas × lantai dengan jalan spiral sampai volumenya sama dengan jadwal, tahap 2 membandingkan
//! empat pola jalan pada dua kombinasi terbaik (`schFaceRing`, `schFaceFloor`, `schOffRing`, `schFaceDesign`).
use super::bangkit::Mesin;
use super::halus::rdp3;
use super::klip::{Kl, Sudut, c_area, js_round};
use super::rancang::{self, Baris, Kandidat, Nilai};
use super::{Base, Konteks, Opsi, klip};
use crate::clipper::{ClipType, Path, Paths};
use crate::jalur::Simulasi;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

type P2 = [f64; 2];

/// satu simulasi (`SCHFD.res`)
#[derive(Clone)]
pub struct Muka {
    pub nama: &'static str,
    pub zig: bool,
    pub balik: bool,
    /// geser batas (m)
    pub o: f64,
    /// RL lantai yang diminta (isian "RL dasar", 1 desimal)
    pub zf: f64,
    pub batas: Vec<P2>,
    pub nilai: Result<Nilai, String>,
    /// selisih volume terhadap jadwal (%)
    pub dv: f64,
    pub skor: f64,
}

const POLA: [(&str, bool, bool); 4] = [("Spiral", false, false), ("Spiral · arah dibalik", false, true), ("Lurus + switchback", true, false), ("Lurus + switchback · dibalik", true, true)];

fn terluas(p: &Paths) -> Option<&Path> {
    let (mut b, mut ba) = (None, 0.0);
    for r in p {
        let a = c_area(r).abs();
        if a > ba {
            ba = a;
            b = Some(r);
        }
    }
    b
}

fn kl_bulat(k: &Konteks) -> Kl {
    Kl { o: k.o, cor: std::cell::Cell::new(Sudut::Round), ujung_bulat: k.ujung_bulat }
}

/// kotak yang tergali > 0,5 m pada akhir jadwal: (indeks, RL permukaan)
fn tergali(s: &Simulasi) -> Vec<(usize, f64)> {
    let z = s.permukaan(s.np.checked_sub(1));
    s.g.z0.iter().zip(z).enumerate().filter(|(_, (z0, z))| z0.is_finite() && (*z as f64) < **z0 as f64 - 0.5).map(|(c, (_, z))| (c, z as f64)).collect()
}

/// `schFaceRing`: jejak kotak tergali, dihaluskan 8 m
pub fn batas(k: &Konteks, s: &Simulasi) -> Option<Vec<P2>> {
    let (kl, g) = (kl_bulat(k), &s.g);
    let kotak: Paths = tergali(s)
        .into_iter()
        .map(|(c, _)| {
            let (i, j) = ((c % g.nx) as f64, (c / g.nx) as f64);
            kl.to_c(&[g.sudut(i, j), g.sudut(i + 1.0, j), g.sudut(i + 1.0, j + 1.0), g.sudut(i, j + 1.0)])
        })
        .collect();
    if kotak.is_empty() {
        return None;
    }
    let mut u = kl.c_bool(&kotak, &Vec::new(), ClipType::Union);
    for d in [8.0, -8.0, -6.0, 6.0] {
        u = kl.c_off(&u, d);
    }
    let mut r: Vec<[f64; 3]> = kl.ring_of(terluas(&u)?).into_iter().map(|p| [p[0], p[1], 0.0]).collect();
    r.push(*r.first()?);
    let mut q = rdp3(&r, 2.0);
    q.pop();
    Some(q.into_iter().map(|p| [p[0], p[1]]).collect())
}

/// `schFaceFloor`: RL lantai yang paling banyak muncul
pub fn lantai(s: &Simulasi) -> Option<f64> {
    let h = s.g.h;
    let mut m: Vec<(f64, usize)> = Vec::new();
    for (_, z) in tergali(s) {
        let k = js_round(z / h);
        match m.iter_mut().find(|q| q.0 == k) {
            Some(q) => q.1 += 1,
            None => m.push((k, 1)),
        }
    }
    let (mut bk, mut bn) = (None, 0);
    for (k, n) in m {
        if n > bn {
            bn = n;
            bk = Some(k * h);
        }
    }
    bk
}

/// `schOffRing`
fn geser(k: &Konteks, r: &[P2], d: f64) -> Vec<P2> {
    if d == 0.0 {
        return r.to_vec();
    }
    let kl = kl_bulat(k);
    terluas(&kl.c_off(&vec![kl.to_c(r)], d)).map_or(r.to_vec(), |q| kl.ring_of(q))
}

/// `setTopoBase(ring, 0)` + RL dasar + jalan nyala; dinding memakai sudut runcing kotak (`__BOXY`)
pub fn pasang(k: &Konteks, batas: &[P2], zf: f64, kotak: bool) -> Konteks {
    let mut k = k.clone();
    let mut r: Vec<[f64; 3]> = batas.iter().map(|p| [p[0], p[1], 0.0]).collect();
    if !r.is_empty() {
        r = crate::permukaan_pit::densify(&r, 2.0);
    }
    let src: Vec<P2> = r.iter().map(|p| [p[0], p[1]]).collect();
    k.base = Base { kind: "poly".into(), src3: src.clone(), src, z: 0.0, mode: "topo".into(), vein: false, w: f64::NAN, z_top: f64::NAN, z_bot: f64::NAN, rs: None, rv: None, rx: Vec::new(), lock_entry: false, pref: None, rzmax: f64::NAN, no_ramp: false, extra: Vec::new() };
    k.set_isian("pZmin", &klip::f1(zf));
    k.ron = true;
    k.balik = false;
    k.kotak = kotak;
    k
}

fn kandidat(i: usize) -> Kandidat {
    let (nm, zig, balik) = POLA[i];
    Kandidat { nama: nm.into(), mode: Some(if zig { "zig" } else { "spiral" }), balik, pt: None, lurus: None, ke_final: false, masuk: None, ramp: None }
}

struct Tugas {
    batas: Vec<P2>,
    o: f64,
    zf: f64,
    pola: usize,
}

/// Simulasi penuh ([`Muka`] urut skor, terbaik dulu). `maju` = jumlah selesai, `batal` = berhenti sesudah yang sedang dihitung.
pub fn jalankan(k: &Konteks, s: &Simulasi, utas: usize, maju: &AtomicUsize, batal: &AtomicBool) -> Result<Vec<Muka>, String> {
    if k.topo.is_empty() {
        return Err("Lengkapi dulu: topografi dan batas terluar mode \"Batas topo (atas → bawah)\".".into());
    }
    let (Some(r0), Some(z0)) = (batas(k, s), lantai(s)) else { return Err("Face position kosong.".into()) };
    let (vs, h) = (s.vtot, s.g.h);
    let hitung = |t: &Tugas| -> Muka {
        let (nama, zig, balik) = POLA[t.pola];
        let nilai = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let k = pasang(k, &t.batas, t.zf, true);
            let op = Opsi::default();
            Mesin::new(&k, &op).au_run_one(&mut kandidat(t.pola), true).map(|x| x.4)
        }))
        .unwrap_or_else(|_| Err("galat internal".into()));
        let dv = nilai.as_ref().map_or(f64::NAN, |n| 100.0 * (n.vol - vs) / vs);
        maju.fetch_add(1, Ordering::Relaxed);
        Muka { nama, zig, balik, o: t.o, zf: t.zf, batas: t.batas.clone(), nilai, dv, skor: f64::NEG_INFINITY }
    };
    let semua = |t: &[Tugas]| -> Vec<Muka> {
        let urut = AtomicUsize::new(0);
        let mut o: Vec<(usize, Muka)> = std::thread::scope(|sc| {
            let u: Vec<_> = (0..utas.max(1).min(t.len()))
                .map(|_| {
                    sc.spawn(|| {
                        let mut o = Vec::new();
                        while let Some((i, q)) = Some(urut.fetch_add(1, Ordering::Relaxed)).and_then(|i| t.get(i).map(|q| (i, q))).filter(|_| !batal.load(Ordering::Relaxed)) {
                            o.push((i, hitung(q)));
                        }
                        o
                    })
                })
                .collect();
            u.into_iter().flat_map(|u| u.join().unwrap_or_default()).collect()
        });
        o.sort_by_key(|q| q.0);
        o.into_iter().map(|q| q.1).collect()
    };
    // tahap 1: geser batas × lantai (dominan, satu flitch di atasnya)
    let rl = [z0, z0 + h];
    let tahap1: Vec<Tugas> = [-4.0, 0.0, 4.0, 8.0].iter().flat_map(|&o| rl.map(|zf| (o, zf))).map(|(o, zf)| Tugas { batas: geser(k, &r0, o), o, zf, pola: 0 }).collect();
    let mut r1 = semua(&tahap1);
    // geser batas diinterpolasi supaya volumenya = volume jadwal
    let mut tepat = Vec::new();
    for zf in rl {
        let mut l: Vec<(f64, f64)> = r1.iter().filter(|r| r.zf == zf).filter_map(|r| r.nilai.as_ref().ok().map(|n| (r.o, n.vol))).collect();
        l.sort_by(|a, b| a.0.total_cmp(&b.0));
        for w in l.windows(2) {
            let ((ao, av), (bo, bv)) = (w[0], w[1]);
            if (av - vs) * (bv - vs) <= 0.0 && bv != av {
                let o = js_round(2.0 * (ao + (vs - av) * (bo - ao) / (bv - av))) / 2.0;
                if !l.iter().any(|q| q.0 == o) {
                    tepat.push(Tugas { batas: geser(k, &r0, o), o, zf, pola: 0 });
                }
            }
        }
    }
    r1.extend(semua(&tepat));
    if batal.load(Ordering::Relaxed) {
        return Ok(Vec::new());
    }
    let galat = r1.first().and_then(|r| r.nilai.as_ref().err().cloned());
    let mut ok: Vec<Muka> = r1.into_iter().filter(|r| r.nilai.is_ok()).collect();
    if ok.is_empty() {
        return Err(galat.unwrap_or_else(|| "tidak ada bench".into()));
    }
    ok.sort_by(|a, b| a.dv.abs().partial_cmp(&b.dv.abs()).unwrap_or(std::cmp::Ordering::Equal));
    ok.truncate(2);
    // tahap 2: pola jalan pada dua kombinasi terbaik (spiral sudah dihitung)
    let tahap2: Vec<Tugas> = ok.iter().flat_map(|b| (1..POLA.len()).map(|pola| Tugas { batas: b.batas.clone(), o: b.o, zf: b.zf, pola })).collect();
    let mut lain = semua(&tahap2).into_iter();
    let mut res: Vec<Muka> = Vec::new();
    for b in ok {
        res.push(b);
        res.extend(lain.by_ref().take(POLA.len() - 1));
    }
    let grade = k.num("rG") / 100.0;
    for r in &mut res {
        r.skor = match &r.nilai {
            Err(_) => -1e9,
            Ok(n) => {
                let b = Baris { k: kandidat(usize::from(r.zig) * 2 + usize::from(r.balik)), nilai: Ok(n.clone()) };
                rancang::skor(&b, None, grade).unwrap_or(0.0) - r.dv.abs() - 4.0 * f64::max(0.0, r.dv.abs() - 3.0)
            }
        };
    }
    res.sort_by(|a, b| b.skor.partial_cmp(&a.skor).unwrap_or(std::cmp::Ordering::Equal));
    Ok(res)
}

impl Muka {
    /// kandidat Rancang Otomatis untuk *Pakai sebagai desain*
    pub fn kandidat(&self) -> Kandidat {
        kandidat(usize::from(self.zig) * 2 + usize::from(self.balik))
    }
    /// bentuk awal project = batas + RL dasar simulasi ini (mode Batas topo)
    pub fn ke_project(&self, pj: &mut serde_json::Value) {
        use serde_json::json;
        let mut r: Vec<[f64; 3]> = self.batas.iter().map(|p| [p[0], p[1], 0.0]).collect();
        r = crate::permukaan_pit::densify(&r, 2.0);
        let q: Vec<P2> = r.iter().map(|p| [p[0], p[1]]).collect();
        pj["base"] = json!({"kind": "poly", "src": q, "src3": q, "z": 0, "mode": "topo", "extra": []});
        pj["prm"]["pZmin"] = klip::f1(self.zf).into();
        rancang::ke_project(&self.kandidat(), pj);
    }
}
