//! "Buat pit" untuk aplikasi native: generator desain (mode dari dasar, tanpa jalan) → permukaan pit → garis potong
//! topografi → volume per bench, plus keluaran tombol Ekspor (.str / .dxf / .dxf permukaan / .csv). Setiap langkah
//! adalah port yang diuji paritas terhadap HTML 0.1.39 (`desain_paritas`, `permukaan_paritas`, `ekspor_paritas`).
//! Perbedaan yang disengaja: volume & garis potong dihitung dari permukaan akhir (HTML menyimpan nilai basi bila
//! smVerify mengembalikan string — MIGRASI.md bug 4).

use crate::desain::{self, Konteks, Opsi, Str};
use crate::ekspor_pit::{self, Lingkungan};
use crate::permukaan_pit::{self, Permukaan, Potong, Volume};
use crate::tin_pit::{self, Grid, TinPit};
use serde_json::Value;

pub struct PitFinal {
    pub o: [f64; 3],
    pub hasil: desain::Hasil,
    pub surf: Permukaan,
    pub day: Vec<Str>,
    pub vol: Volume,
    /// mesh pit terpotong topografi (`pitMesh`)
    pub mesh_pit: Potong,
    /// topografi aktif terpotong permukaan pit (`cutTopo` → `s.show`)
    pub mesh_topo: Vec<Potong>,
    pub topo_g: Vec<Grid>,
    pub topo_t: Vec<TinPit>,
    /// parameter umum (H, A, B, N) untuk .csv
    pub prm: [f64; 4],
    pub nama: String,
    /// hasil jenis desain Staging (akhiran `_staging` di nama berkas ekspor)
    pub staging: bool,
    pub ms: u128,
    /// Hauling Road yang dipakai (a15 `XR.res`): ikut di string & permukaan ekspor
    pub luar: std::sync::RwLock<Option<std::sync::Arc<crate::hauling::Jalan>>>,
    /// kerapian string & permukaan (a11 tidyGet); None untuk hasil edit / pit dari string
    pub rapi: Option<desain::rapi::Nilai>,
    /// overall slope aktual (dihitung saat pertama ditampilkan, lihat `lereng_total`)
    pub lereng: std::sync::OnceLock<Option<Lereng>>,
}

/// `slopeStat` a5: overall slope aktual (derajat) dari crest teratas yang masih di dalam tanah ke lantai terdekat
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lereng {
    pub rata: f64,
    /// persentil 95 (dibandingkan dengan batas `pO`)
    pub curam: f64,
    pub landai: f64,
}

impl PitFinal {
    /// Overall slope aktual pit (termasuk jalan). Pit impor tidak bertipe crest / lantai: string datar dianggap crest dan
    /// string datar tertutup di RL terendah dianggap lantai. None = tidak ada dinding setinggi ≥ 10 m.
    pub fn lereng_total(&self) -> Option<Lereng> {
        *self.lereng.get_or_init(|| {
            let mut a: Vec<f64> = self.lereng_titik().iter().map(|p| p[3]).collect();
            a.sort_by(f64::total_cmp);
            let n = a.len();
            (n > 0).then(|| Lereng { rata: a.iter().sum::<f64>() / n as f64, curam: a[(n as f64 * 0.95).floor() as usize], landai: a[0] })
        })
    }

    /// `slopePts` a5: titik crest teratas per petak 10 m [E, N, RL, sudut ke lantai terdekat]
    pub fn lereng_titik(&self) -> Vec<[f64; 4]> {
        use desain::klip::{js_round, ring_cum, ring_near};
        let s = &self.hasil.s;
        let datar = |q: &Str| q.t == "old" && q.pts.len() > 2 && q.pts.iter().all(|p| (p[2] - q.z).abs() < 0.25);
        let mut fl: Vec<&Str> = s.iter().filter(|q| q.t == "floor").collect();
        if fl.is_empty() {
            let l: Vec<&Str> = s.iter().filter(|q| datar(q) && (q.pts[0][0] - q.pts[q.pts.len() - 1][0]).hypot(q.pts[0][1] - q.pts[q.pts.len() - 1][1]) < 0.5).collect();
            let z = l.iter().fold(f64::INFINITY, |a, q| a.min(q.z));
            fl = l.into_iter().filter(|q| q.z < z + 0.05).collect();
        }
        let fl: Vec<(Vec<[f64; 2]>, Vec<f64>, f64)> = fl
            .iter()
            .map(|q| {
                let r: Vec<[f64; 2]> = q.pts.iter().map(|p| [p[0], p[1]]).collect();
                let c = ring_cum(&r);
                (r, c, q.z)
            })
            .collect();
        // crest tertinggi per petak 10 m
        let mut puncak: Vec<[f64; 3]> = Vec::new();
        let mut letak: std::collections::HashMap<(i64, i64), usize> = Default::default();
        for q in s.iter().filter(|q| q.t == "crest" || datar(q)) {
            for p in q.pts.iter().step_by((q.pts.len() / 80).max(1)) {
                if self.topo_z(p[0], p[1]) < q.z - 0.5 {
                    continue;
                }
                let k = (js_round(p[0] / 10.0) as i64, js_round(p[1] / 10.0) as i64);
                let i = *letak.entry(k).or_insert_with(|| {
                    puncak.push([p[0], p[1], q.z]);
                    puncak.len() - 1
                });
                if q.z > puncak[i][2] {
                    puncak[i] = [p[0], p[1], q.z];
                }
            }
        }
        let mut a: Vec<[f64; 4]> = Vec::new();
        for p in &puncak {
            let (mut d, mut z) = (1e18, 0.0);
            for (r, c, zf) in fl.iter().filter(|f| f.2 <= p[2] - 1.0) {
                let e = ring_near(r, c, [p[0], p[1]]).1;
                if e < d {
                    (d, z) = (e, *zf);
                }
            }
            if d < 1e17 && d > 0.5 && p[2] - z >= 10.0 {
                a.push([p[0], p[1], p[2], (p[2] - z).atan2(d).to_degrees()]);
            }
        }
        a
    }

    /// `surfZf(r)` a7: RL permukaan akhir = min(topo, permukaan pit di dalam tapak)
    pub fn surf_zf(&self, e: f64, n: f64) -> f64 {
        let g: Vec<&Grid> = self.topo_g.iter().collect();
        let t = tin_pit::topo_z(&g, e, n);
        if permukaan_pit::in_foot(&self.hasil.foot, e, n) {
            let p = tin_pit::grid_z(&self.surf.g, e, n);
            if p.is_finite() {
                return if t.is_finite() { t.min(p) } else { p };
            }
        }
        t
    }

    /// Permukaan pit & topografi untuk 3D bila galian baru sampai RL `rl` (−∞ = pit utuh). Beda dari `mesh_pit` / `mesh_topo`
    /// (dipakai ekspor, sama dengan HTML): segitiga di bibir pit diperhalus dulu sehingga tidak ada celah antara keduanya.
    pub fn mesh_tampil(&self, rl: f64) -> (Potong, Vec<Potong>) {
        let tin = &self.surf.tin;
        let pit = Potong { x: tin.x.clone(), y: tin.y.clone(), z: tin.z.iter().map(|z| z.max(rl)).collect(), t: tin.t.clone() };
        if self.topo_t.is_empty() {
            return (pit, Vec::new());
        }
        let iris = |m: &Potong, d: &dyn Fn(f64, f64, f64) -> Option<f64>| {
            let h = permukaan_pit::perhalus(m, 1.5, 60.0, d);
            permukaan_pit::split_tris(&h.x, &h.y, &h.z, &h.t, &|i| d(h.x[i], h.y[i], h.z[i]).unwrap_or(-1.0))
        };
        let tz = |x: f64, y: f64, z: f64| Some(self.topo_z(x, y)).filter(|t| t.is_finite()).map(|t| z - t - 0.02);
        let kt = self.hasil.foot.iter().flatten().fold([1e18f64, 1e18, -1e18, -1e18], |k, p| [k[0].min(p[0]), k[1].min(p[1]), k[2].max(p[0]), k[3].max(p[1])]);
        let pz = |x: f64, y: f64, z: f64| {
            if x < kt[0] - 1.0 || y < kt[1] - 1.0 || x > kt[2] + 1.0 || y > kt[3] + 1.0 {
                return None;
            }
            let g = tin_pit::grid_z(&self.surf.g, x, y);
            Some(if g.is_finite() { z - g.max(rl) - 0.02 } else { -1.0 })
        };
        let topo = self.topo_t.iter().map(|t| iris(&Potong { x: t.x.clone(), y: t.y.clone(), z: t.z.clone(), t: t.t.clone() }, &pz)).collect();
        (iris(&pit, &tz), topo)
    }
    /// galian (m³) sampai RL `rl`
    pub fn galian_sampai(&self, rl: f64) -> f64 {
        self.vol.rows.iter().map(|b| b.v * ((b.hi - rl) / (b.hi - b.lo)).clamp(0.0, 1.0)).sum()
    }

    pub fn jalan_luar(&self) -> Option<std::sync::Arc<crate::hauling::Jalan>> {
        self.luar.read().ok()?.clone()
    }
    pub fn pasang_jalan(&self, j: Option<std::sync::Arc<crate::hauling::Jalan>>) {
        if let Ok(mut g) = self.luar.write() {
            *g = j;
        }
    }

    pub fn topo_z(&self, e: f64, n: f64) -> f64 {
        let g: Vec<&Grid> = self.topo_g.iter().collect();
        tin_pit::topo_z(&g, e, n)
    }
    fn lk<'a>(&'a self, tz: &'a dyn Fn(f64, f64) -> f64, potong: bool, tutup: bool) -> Lingkungan<'a> {
        Lingkungan { topo_z: if self.topo_g.is_empty() { None } else { Some(tz) }, potong, tutup, kait: true }
    }
    /// potongan string di bawah topografi untuk 3D (`drawStrings` → `cutPieces(s, true)`)
    pub fn potongan_tampil(&self, s: &Str) -> Vec<Vec<[f64; 3]>> {
        let tz = |e: f64, n: f64| self.topo_z(e, n);
        ekspor_pit::cut_pieces(s, true, &self.lk(&tz, true, true)).pcs
    }
    /// string ekspor (`xcStrings`) sesuai opsi "Potong string di topografi" / "Tutup string"
    pub fn string_ekspor(&self, potong: bool, tutup: bool) -> Vec<ekspor_pit::StrX> {
        let tz = |e: f64, n: f64| self.topo_z(e, n);
        let mut s = self.hasil.s.clone();
        if let Some(j) = self.jalan_luar() {
            s.extend(j.s.iter().map(|q| Str { t: q.0.into(), z: q.1, pts: q.2.clone() }));
        }
        ekspor_pit::xc_strings(&s, &self.day, &self.lk(&tz, potong, tutup))
    }
    pub fn teks_str(&self, tgl: &str, potong: bool, tutup: bool) -> String {
        ekspor_pit::tulis_str(&ekspor_pit::pj_name(&self.nama, self.staging), tgl, &self.string_ekspor(potong, tutup))
    }
    pub fn teks_dxf(&self, potong: bool, tutup: bool) -> String {
        ekspor_pit::tulis_dxf(&self.string_ekspor(potong, tutup))
    }
    pub fn teks_dxf_permukaan(&self) -> String {
        let t: Vec<&Potong> = self.mesh_topo.iter().collect();
        let mut d = ekspor_pit::tulis_dxf_permukaan(&self.mesh_pit, &t);
        if let Some(s) = self.jalan_luar().as_ref().and_then(|j| j.surf.as_ref()) {
            let akhir = "0\nENDSEC\n0\nEOF\n";
            d.truncate(d.len() - akhir.len());
            d += &crate::hauling::dxf_wajah(s);
            d += akhir;
        }
        d
    }
    pub fn teks_csv(&self) -> String {
        let [h, a, b, n] = self.prm;
        ekspor_pit::tulis_csv(&self.vol.rows, self.vol.tot, h, a, b, n)
    }
    /// Mesh rangkaian front bulanan di atas pit dasar ini: (permukaan pit + bulan, topografi), masing-masing hanya bagian
    /// yang masih ada setelah semua bulan digali.
    pub fn mesh_bulan(&self, bulan: &[&desain::front::Bulan]) -> (Vec<Potong>, Vec<Potong>) {
        let mut pit = vec![self.mesh_pit.clone()];
        let mut topo = self.mesh_topo.clone();
        for (k, b) in bulan.iter().enumerate() {
            let g = &b.permukaan.g;
            for q in pit.iter_mut().chain(&mut topo) {
                *q = ekspor_pit::potong_mesh_oleh_pit(&q.x, &q.y, &q.z, &q.t, &b.foot, g);
            }
            // bagian bulan ini di bawah permukaan kerja (topografi, pit dasar, bulan sebelumnya)
            pit.push(permukaan_pit::potong_topo(&b.permukaan.tin, true, &|x, y| {
                bulan[..k].iter().map(|q| &q.permukaan.g).chain([&self.surf.g]).map(|g| tin_pit::grid_z(g, x, y)).fold(self.topo_z(x, y), f64::min)
            }));
        }
        (pit, topo)
    }
    /// `.str` satu bulan front (`planExport`): (awalan nama berkas, isi). String dipotong di permukaan kerja sebelum bulan
    /// itu (topografi, pit ini, `lama` = bulan-bulan sebelumnya).
    pub fn bulan_str(&self, pj: &Value, lama: &[desain::front::Bulan], b: &desain::front::Bulan, tgl: &str, potong: bool, tutup: bool) -> Result<(String, String), String> {
        let n = lama.len() + 1;
        let g: Vec<&Grid> = self.topo_g.iter().chain([&self.surf.g]).chain(lama.iter().map(|q| &q.permukaan.g)).collect();
        let tz = |e: f64, n: f64| tin_pit::topo_z(&g, e, n);
        let pss = Konteks::dari_pit(pj)?.num("pss");
        let hl = |p: &[[f64; 3]]| desain::halus_day(p, pss);
        let day = ekspor_pit::day_of(&b.foot, &b.permukaan.g, self.o, &self.lk(&tz, true, true), Some(&hl));
        let nm = ekspor_pit::pj_name(&format!("{}_bulan{n}_RL{}", self.nama, crate::desain::klip::js_round(b.zbase)), false);
        let xs = ekspor_pit::xc_strings(&b.string(), &day, &self.lk(&tz, potong, tutup));
        let teks = ekspor_pit::tulis_str(&nm, tgl, &xs);
        Ok((nm, teks))
    }
    /// awalan nama berkas ekspor (`pjName()`)
    pub fn awalan(&self) -> String {
        ekspor_pit::pj_name(&self.nama, self.staging)
    }
}

/// Buat pit final dari project `.pit.json` (bentuk awal `base` mode dari dasar, satu area).
pub fn buat(pj: &Value) -> Result<PitFinal, String> {
    buat_ter(pj, None)
}

/// *Buat pit* dengan a23 Lantai bertingkat + jalan tengah (`ter` aktif: jalan biasa dimatikan seperti pembungkus runNew HTML).
pub fn buat_ter(pj: &Value, ter: Option<desain::teras::Teras>) -> Result<PitFinal, String> {
    buat_dgn(pj, ter, None)
}

/// *Buat pit* dengan lantai bertingkat (a23) dan / atau jalan penghubung dua lantai (a26).
pub fn buat_dgn(pj: &Value, ter: Option<desain::teras::Teras>, lnk: Option<desain::penghubung::Penghubung>) -> Result<PitFinal, String> {
    let t0 = std::time::Instant::now();
    let k = konteks(pj, ter, lnk)?;
    let (hasil, rapi) = desain::rapi::buat_dinilai(&k, &Opsi::default())?;
    let mut p = rakit(pj, &k, hasil, t0)?;
    p.rapi = rapi;
    Ok(p)
}

/// *Buat staging*: bentuk awal `pj.stg` dijepit batas pit final `pj.fin` (a8/a9 mode Staging).
pub fn staging(pj: &Value) -> Result<PitFinal, String> {
    let t0 = std::time::Instant::now();
    let k = Konteks::dari_pit(pj)?.staging()?;
    let (hasil, rapi) = desain::rapi::buat_dinilai(&k, &Opsi::default())?;
    let mut p = rakit(pj, &k, hasil, t0)?;
    p.rapi = rapi;
    Ok(p)
}

/// konteks *Buat pit* pit final: lantai bertingkat (a23) mematikan jalan biasa, RL jalan penghubung (a26) dari lantai pertamanya
pub fn konteks(pj: &Value, ter: Option<desain::teras::Teras>, lnk: Option<desain::penghubung::Penghubung>) -> Result<Konteks, String> {
    let mut k = Konteks::dari_pit(pj)?;
    k.lnk = lnk.map(|mut u| {
        if !u.z0.is_finite() {
            u.z0 = desain::penghubung::rl_lantai(&k, u.a);
        }
        u
    });
    if ter.is_some() {
        k.ron = false;
        k.ter = ter;
    }
    Ok(k)
}

/// a18 Bandingkan ramp di luar poligon: angka pembanding + (cara A) pit siap pakai; cara B membawa batas baru untuk *Buat pit*.
pub fn ramp_luar(pj: &Value) -> Result<(desain::ramp_luar::Banding, Option<PitFinal>), String> {
    let t0 = std::time::Instant::now();
    let mut k = Konteks::dari_pit(pj)?;
    let mut b = desain::ramp_luar::banding(&k)?;
    // permukaan & batas RL atas mengikuti dasar desain naik (BASE sementara di roApply)
    k.base.mode = "bot".into();
    k.base.z_top = f64::NAN;
    let p = b.hasil.take().map(|h| rakit(pj, &k, h, t0)).transpose()?;
    Ok((b, p))
}

/// a11 Rancang Otomatis → *Pakai*: kandidat terpilih menjadi pit final
pub fn rancang(pj: &Value, c: &desain::rancang::Kandidat) -> Result<PitFinal, String> {
    let t0 = std::time::Instant::now();
    let k = Konteks::dari_pit(pj)?;
    rakit(pj, &k, desain::rancang::pakai(&k, c)?, t0)
}

/// a31 Desain dari face position → *Pakai sebagai desain*: simulasi terpilih menjadi pit final (bentuk awal `pj` diganti batasnya)
pub fn muka(pj: &Value, m: &desain::muka::Muka) -> Result<PitFinal, String> {
    let t0 = std::time::Instant::now();
    let mut pj = pj.clone();
    m.ke_project(&mut pj);
    let mut k = Konteks::dari_pit(&pj)?;
    k.kotak = true;
    rakit(&pj, &k, desain::rancang::pakai(&k, &m.kandidat())?, t0)
}

/// grid topografi yang tampil (Layout peta tanpa pit)
pub fn grid_topo(isi: &crate::proyek_pit::Isi) -> Vec<Grid> {
    isi.topo.iter().filter(|t| t.tampil).filter_map(|t| tin_pit::tin_from(&t.l, 0.0, false, isi.o).ok()).map(|t| tin_pit::grid_of(&t, None)).collect()
}

/// Kemas hasil desain menjadi `PitFinal`: permukaan, garis potong topografi, volume, mesh.
pub fn rakit(pj: &Value, k: &Konteks, mut hasil: desain::Hasil, t0: std::time::Instant) -> Result<PitFinal, String> {
    let isi = crate::proyek_pit::isi(pj);
    let o = isi.o;
    // topografi aktif: TIN (untuk dipotong pit) & grid (topoZ)
    let mut topo_t: Vec<TinPit> = Vec::new();
    for t in isi.topo.iter().filter(|t| t.tampil) {
        topo_t.push(tin_pit::tin_from(&t.l, 0.0, false, o)?);
    }
    let topo_g: Vec<Grid> = topo_t.iter().map(|t| tin_pit::grid_of(t, None)).collect();
    let ada_topo = !topo_g.is_empty();
    let gref: Vec<&Grid> = topo_g.iter().collect();
    // a14 CAPG (≥ 2 area dengan RL atas): topoZ dijepit ke permukaan batas atas gabungan
    let capg = hasil.cap.clone();
    let tz = |e: f64, n: f64| {
        let t = tin_pit::topo_z(&gref, e, n);
        match &capg {
            Some(g) if t.is_finite() => t.min(g.z(e, n)),
            _ => t,
        }
    };
    // permukaan dari smVerify bila ada (string akhir sesudah jaring pengaman penghalusan); garis potong & volume dihitung
    // dari permukaan akhir ini (MIGRASI.md bug 4: HTML memakai r.vol / r.day basi dari sebelum smVerify)
    let surf = match hasil.surf.take() {
        Some(s) => s,
        None => permukaan_pit::surf_of(hasil.s.iter().map(|q| (q.t.as_str(), q.pts.as_slice())), &hasil.foot, 0.0, k.base.mode == "topo", ada_topo, &tz, o)?,
    };
    let pss = k.num("pss");
    let hl = |p: &[[f64; 3]]| desain::halus_day(p, pss);
    let lk = Lingkungan { topo_z: if ada_topo { Some(&tz) } else { None }, potong: true, tutup: true, kait: true };
    let day = ekspor_pit::day_of(&hasil.foot, &surf.g, o, &lk, Some(&hl));
    let h = k.num("pH");
    // rlCap (a5): satu area → RL atas galian `aTop` = zTop area atau isian pZmax; volume dibatasi RL itu
    // ≥ 2 area: rlCap tidak dipakai (CAPG) atau RL atas tak berhingga; batas per wilayah (__CAPOLD) tidak diport
    let zt = if !k.base.extra.is_empty() {
        f64::NAN
    } else if k.base.z_top.is_finite() {
        k.base.z_top
    } else {
        k.pfloat("pZmax")
    };
    let cap = move |_: f64, _: f64| zt;
    let capr: Option<&dyn Fn(f64, f64) -> f64> = if zt.is_finite() { Some(&cap) } else { None };
    let vol = if ada_topo { permukaan_pit::vol_of(&hasil.foot, &surf.g, hasil.zmin, h, &tz, capr) } else { Volume::default() };
    let mesh_pit = permukaan_pit::potong_topo(&surf.tin, ada_topo, &tz);
    let mesh_topo = topo_t.iter().map(|t| ekspor_pit::potong_topo_oleh_pit(t, &hasil.foot, &surf.g)).collect();
    let prm = [h, k.num("pA"), k.num("pB"), k.num("pN")];
    Ok(PitFinal { o, hasil, surf, day, vol, mesh_pit, mesh_topo, topo_g, topo_t, prm, nama: isi.nama.clone(), staging: crate::proyek_pit::staging_aktif(pj), ms: t0.elapsed().as_millis(), luar: Default::default(), lereng: Default::default(), rapi: None })
}

/// Edit pit → Perdalam: pit lama (string `l`, mis. hasil Buat pit) diperdalam sampai RL `zt`; hasil dikemas seperti Buat pit
/// (permukaan, garis potong, volume, mesh). Volume dari permukaan string akhir (surfOf + volOf seperti `ED.out`).
pub fn perdalam(pj: &Value, l: &[Vec<[f64; 3]>], zt: f64) -> Result<(PitFinal, crate::desain::edit::HasilEdit), String> {
    let t0 = std::time::Instant::now();
    let e = crate::desain::edit::perdalam(pj, l, zt)?;
    dari_edit(pj, e, t0, &[])
}

/// Edit pit → muat pit jadi (a6 `edLoad` / a52 pilih pit): string impor `l` menjadi pit yang bisa diedit, beserta parameter terbaca.
pub fn muat(pj: &Value, l: &[Vec<[f64; 3]>]) -> Result<(PitFinal, crate::desain::edit::HasilEdit), String> {
    let t0 = std::time::Instant::now();
    let e = crate::desain::edit::dari_l(pj, l)?;
    dari_edit(pj, e, t0, &[])
}

/// Hauling Road (a15 `xrBuild`): varian + indeks rekomendasi. `pit` = pit final yang tampil (boleh kosong bila titik awal
/// diklik sendiri); tapaknya tidak dilewati bila `u.hindari`.
pub fn hauling(pj: &Value, pit: Option<&PitFinal>, u: &crate::hauling::Masukan) -> Result<(Vec<crate::hauling::Jalan>, usize), String> {
    use crate::hauling::{Acuan, Hauling, titik_awal};
    // jalan bebas tidak butuh bentuk awal: bentuk pengganti hanya untuk memuat topografi & parameter
    let mut ganti = Value::Null;
    if !pj["base"].is_object() {
        ganti = pj.clone();
        ganti["base"] = serde_json::json!({"kind": "poly", "mode": "bot", "z": 0, "src": [[0, 0, 0], [1, 0, 0], [0, 1, 0]]});
    }
    let k = Konteks::dari_pit(if ganti.is_null() { pj } else { &ganti })?;
    let op = Opsi::default();
    let m = desain::bangkit::Mesin::new(&k, &op);
    let tz = |e: f64, n: f64| m.topo_z(e, n);
    let r = pit.map(|p| Acuan { awal: titik_awal(&p.hasil.jalan, &p.hasil.s, &tz), foot: &p.hasil.foot, grid: Some(&p.surf.g), s: p.hasil.s.iter().map(|q| q.pts.as_slice()).collect() });
    let hindar = pit.map(|p| ("pit final".to_string(), p.hasil.foot.as_slice(), true)).into_iter().collect();
    Hauling { m: &m, r, pit: hindar }.buat(u)
}

/// Edit titik → Perbarui permukaan: pit dari string bertipe `s` (t, titik) apa adanya → PitFinal baru. Tapak dari string
/// tertutup (`footOf` a6), permukaan `surfOf` dengan tipe string asli dan volume dibatasi RL atas galian seperti *Buat pit*.
pub fn dari_string(pj: &Value, s: &[(String, Vec<[f64; 3]>)]) -> Result<PitFinal, String> {
    let t0 = std::time::Instant::now();
    let k = Konteks::dari_pit(pj)?;
    let isi = crate::proyek_pit::isi(pj);
    let o = isi.o;
    let l: Vec<Vec<[f64; 3]>> = s.iter().map(|q| q.1.clone()).collect();
    let e = crate::desain::edit::dari_l(pj, &l)?;
    let mut topo_t: Vec<TinPit> = Vec::new();
    for t in isi.topo.iter().filter(|t| t.tampil) {
        topo_t.push(tin_pit::tin_from(&t.l, 0.0, false, o)?);
    }
    let topo_g: Vec<Grid> = topo_t.iter().map(|t| tin_pit::grid_of(t, None)).collect();
    let ada_topo = !topo_g.is_empty();
    let gref: Vec<&Grid> = topo_g.iter().collect();
    let tz = |e: f64, n: f64| tin_pit::topo_z(&gref, e, n);
    let surf = permukaan_pit::surf_of(s.iter().map(|q| (q.0.as_str(), q.1.as_slice())), &e.foot, 0.0, k.base.mode == "topo", ada_topo, &tz, o)?;
    let pss = k.num("pss");
    let hl = |p: &[[f64; 3]]| desain::halus_day(p, pss);
    let lk = Lingkungan { topo_z: if ada_topo { Some(&tz) } else { None }, potong: true, tutup: true, kait: true };
    let day = ekspor_pit::day_of(&e.foot, &surf.g, o, &lk, Some(&hl));
    let h = k.num("pH");
    let zt = if k.base.z_top.is_finite() { k.base.z_top } else { k.pfloat("pZmax") };
    let cap = move |_: f64, _: f64| zt;
    let capr: Option<&dyn Fn(f64, f64) -> f64> = if zt.is_finite() { Some(&cap) } else { None };
    let vol = if ada_topo { permukaan_pit::vol_of(&e.foot, &surf.g, e.zmin, h, &tz, capr) } else { Volume::default() };
    let mesh_pit = permukaan_pit::potong_topo(&surf.tin, ada_topo, &tz);
    let mesh_topo = topo_t.iter().map(|t| ekspor_pit::potong_topo_oleh_pit(t, &e.foot, &surf.g)).collect();
    let prm = [h, k.num("pA"), k.num("pB"), k.num("pN")];
    let (p0, _) = dari_edit(pj, e, t0, &[])?;
    let mut hasil = p0.hasil;
    for (q, (t, pts)) in hasil.s.iter_mut().zip(s) {
        q.t = t.clone();
        q.pts = pts.clone();
    }
    Ok(PitFinal { o, hasil, surf, day, vol, mesh_pit, mesh_topo, topo_g, topo_t, prm, nama: isi.nama.clone(), staging: crate::proyek_pit::staging_aktif(pj), ms: t0.elapsed().as_millis(), luar: Default::default(), lereng: Default::default(), rapi: None })
}

/// Edit pit → bentuk ulang bench di bawah string `sel` yang digeser `d` m (a6 runEdit) → PitFinal baru.
pub fn bentuk_ulang(pj: &Value, l: &[Vec<[f64; 3]>], sel: usize, d: f64, toe: bool, eup: bool) -> Result<(PitFinal, crate::desain::edit::HasilBentuk), String> {
    let t0 = std::time::Instant::now();
    dari_bentuk(pj, l, crate::desain::edit::bentuk_ulang_geser(pj, l, sel, d, toe, eup)?, t0)
}

/// Seperti `bentuk_ulang`, tetapi bentuk baru string `sel` diberikan titik demi titik (`pts`, hasil Edit titik).
pub fn bentuk_ulang_titik(pj: &Value, l: &[Vec<[f64; 3]>], sel: usize, pts: &[[f64; 3]], toe: bool, eup: bool) -> Result<(PitFinal, crate::desain::edit::HasilBentuk), String> {
    let t0 = std::time::Instant::now();
    dari_bentuk(pj, l, crate::desain::edit::bentuk_ulang(pj, l, sel, pts, toe, eup, true, true)?, t0)
}

fn dari_bentuk(pj: &Value, l: &[Vec<[f64; 3]>], b: crate::desain::edit::HasilBentuk, t0: std::time::Instant) -> Result<(PitFinal, crate::desain::edit::HasilBentuk), String> {
    let est = crate::desain::edit::est_old(&crate::desain::batas::old_s(l));
    let e = crate::desain::edit::HasilEdit {
        h2: None,
        s: b.s.clone(), foot: b.foot.clone(), zmin: b.zmin, n: b.n, n_baru: b.n - b.up, up: b.up, delta: 0.0, zstop: b.zmin, ms: None,
        mode: String::new(), rp: (0.0, 0.0), warn: b.warn.clone(), est, rl: 0.0, a_f: 0.0, a_f0: 0.0, sump_sb: String::new(),
    };
    let (p, _) = dari_edit(pj, e, t0, &[])?;
    Ok((p, b))
}

/// Edit pit → Perdalam di dalam poligon sump → PitFinal baru.
pub fn perdalam_sump(pj: &Value, l: &[Vec<[f64; 3]>], zt: f64, zona: &[Vec<[f64; 2]>], jalan: bool, lantai_min: f64) -> Result<(PitFinal, crate::desain::edit::HasilEdit), String> {
    let t0 = std::time::Instant::now();
    let e = crate::desain::edit::perdalam_sump(pj, l, zt, zona, jalan, lantai_min)?;
    dari_edit(pj, e, t0, &[])
}

/// Edit pit → Push Back (`push`) / Shrinkage sejauh `d` m (opsional di dalam poligon `zona`) → PitFinal baru.
/// `ktm` = catatan tali mulut jalan sesi (a92 KTM; simpan di aplikasi dan teruskan ke pemanggilan berikutnya).
pub fn ubah_ukuran(
    pj: &Value,
    l: &[Vec<[f64; 3]>],
    push: bool,
    d: f64,
    zona: Option<&[Vec<[f64; 2]>]>,
    ktm: &mut Vec<crate::desain::kt::KtM>,
) -> Result<(PitFinal, crate::desain::edit::HasilEdit), String> {
    let t0 = std::time::Instant::now();
    let e = crate::desain::edit_resize::ubah_ukuran(pj, l, push, d, zona, ktm)?;
    dari_edit(pj, e, t0, ktm)
}

/// Kuas Dinding: sapuan kuas (`titik`, jari-jari `r` m) mendorong / menarik dinding sejauh `d` m → PitFinal baru.
pub fn sapu_kuas(
    pj: &Value,
    l: &[Vec<[f64; 3]>],
    push: bool,
    d: f64,
    r: f64,
    titik: &[[f64; 2]],
    ktm: &mut Vec<crate::desain::kt::KtM>,
) -> Result<(PitFinal, crate::desain::edit::HasilEdit), String> {
    let t0 = std::time::Instant::now();
    let e = crate::desain::edit_resize::sapu_kuas(pj, l, push, d, r, titik, ktm)?;
    dari_edit(pj, e, t0, ktm)
}

/// Edit Manual (`desain::manual`) pada string `l`: menyiapkan topografi aktif dan — hanya bila perlu — permukaan pit `l`.
/// `tol` = batas celah ujung lepas (`mwtol`, bawaan 1 m).
pub fn edit_manual(pj: &Value, l: &[Vec<[f64; 3]>], sel: &[usize], op: &desain::manual::Op, tol: f64, ktm: &[crate::desain::kt::KtM]) -> Result<desain::manual::HasilManual, String> {
    use desain::manual::{Lingkup, Op, Proyeksi, jalankan};
    let butuh_pit = matches!(op, Op::Overcut { .. } | Op::Proyeksi(Proyeksi::Pit));
    let butuh_topo = butuh_pit || matches!(op, Op::Proyeksi(Proyeksi::Topo));
    let isi = crate::proyek_pit::isi(pj);
    let mut topo_g: Vec<Grid> = Vec::new();
    for t in isi.topo.iter().filter(|t| butuh_topo && t.tampil) {
        topo_g.push(tin_pit::grid_of(&tin_pit::tin_from(&t.l, 0.0, false, isi.o)?, None));
    }
    let gref: Vec<&Grid> = topo_g.iter().collect();
    let tz = |x: f64, y: f64| tin_pit::topo_z(&gref, x, y);
    let mut foot = Vec::new();
    let mut surf: Option<Permukaan> = None;
    if butuh_pit {
        let e = crate::desain::edit::dari_l(pj, l)?;
        let ks: Vec<crate::desain::kt::KtS> = e.s.iter().map(|q| crate::desain::kt::KtS { t: q.0.as_str(), flat: q.3, closed: q.4, z: q.1, pts: &q.2 }).collect();
        let ada = !topo_g.is_empty();
        let kt = crate::desain::kt::kt_make(&ks, ada, &tz, ktm);
        let ktf = kt.as_ref().map(|k| move |p: [f64; 3]| k.kena(p));
        surf = Some(permukaan_pit::surf_of_kt(e.s.iter().map(|q| (q.0.as_str(), q.2.as_slice())), &e.foot, 0.0, false, ada, &tz, isi.o, ktf.as_ref().map(|f| f as &dyn Fn([f64; 3]) -> bool))?);
        foot = e.foot;
    }
    let pz = |x: f64, y: f64| surf.as_ref().map_or(f64::NAN, |s| tin_pit::grid_z(&s.g, x, y));
    let lk = Lingkup { topo: if topo_g.is_empty() { None } else { Some(&tz) }, pit: if surf.is_some() { Some(&pz) } else { None }, foot: &foot, ktm, tol };
    jalankan(pj, l, sel, op, &lk)
}

/// PitFinal (permukaan, garis hari, volume, mesh) dari hasil Edit pit
fn dari_edit(pj: &Value, e: crate::desain::edit::HasilEdit, t0: std::time::Instant, ktm: &[crate::desain::kt::KtM]) -> Result<(PitFinal, crate::desain::edit::HasilEdit), String> {
    let k = Konteks::dari_pit(pj)?;
    let isi = crate::proyek_pit::isi(pj);
    let o = isi.o;
    let mut topo_t: Vec<TinPit> = Vec::new();
    for t in isi.topo.iter().filter(|t| t.tampil) {
        topo_t.push(tin_pit::tin_from(&t.l, 0.0, false, o)?);
    }
    let topo_g: Vec<Grid> = topo_t.iter().map(|t| tin_pit::grid_of(t, None)).collect();
    let ada_topo = !topo_g.is_empty();
    let gref: Vec<&Grid> = topo_g.iter().collect();
    let tz = |x: f64, y: f64| tin_pit::topo_z(&gref, x, y);
    let ks: Vec<crate::desain::kt::KtS> = e.s.iter().map(|q| crate::desain::kt::KtS { t: q.0.as_str(), flat: q.3, closed: q.4, z: q.1, pts: &q.2 }).collect();
    let kt = crate::desain::kt::kt_make(&ks, ada_topo, &tz, ktm);
    let ktf = kt.as_ref().map(|k| move |p: [f64; 3]| k.kena(p));
    let surf = permukaan_pit::surf_of_kt(e.s.iter().map(|q| (q.0.as_str(), q.2.as_slice())), &e.foot, 0.0, false, ada_topo, &tz, o, ktf.as_ref().map(|f| f as &dyn Fn([f64; 3]) -> bool))?;
    let pss = k.num("pss");
    let hl = |p: &[[f64; 3]]| desain::halus_day(p, pss);
    let lk = Lingkungan { topo_z: if ada_topo { Some(&tz) } else { None }, potong: true, tutup: true, kait: true };
    let day = ekspor_pit::day_of(&e.foot, &surf.g, o, &lk, Some(&hl));
    let h = k.num("pH");
    let vol = if ada_topo { permukaan_pit::vol_of(&e.foot, &surf.g, e.zmin, h, &tz, None) } else { Volume::default() };
    let mesh_pit = permukaan_pit::potong_topo(&surf.tin, ada_topo, &tz);
    let mesh_topo = topo_t.iter().map(|t| ekspor_pit::potong_topo_oleh_pit(t, &e.foot, &surf.g)).collect();
    // bench (untuk panel): tiap RL crest string datar, tanpa poligon
    let mut zc: Vec<f64> = e.s.iter().filter(|q| q.0 == "crest" || (q.0 == "old" && q.2.iter().all(|p| (p[2] - q.1).abs() < 0.25))).map(|q| q.1).collect();
    zc.sort_by(|a, b| a.partial_cmp(b).unwrap());
    zc.dedup_by(|a, b| (*a - *b).abs() < 0.05);
    let bench = zc.iter().filter(|&&z| z > e.zmin + 0.05).map(|&z| desain::Bench { zt: z - h, zc: z, berm: false, a: f64::NAN, toe: Vec::new(), crest: Vec::new() }).collect();
    let hasil = desain::Hasil {
        cap: None,
        base_p: Vec::new(),
        bench,
        s: e.s.iter().map(|q| Str { t: q.0.clone(), z: q.1, pts: q.2.clone() }).collect(),
        foot: e.foot.clone(),
        warn: e.warn.clone(),
        zmin: e.zmin,
        surf: None,
        smv: Vec::new(),
        info: Vec::new(),
        stg: None,
        jalan: Vec::new(),
        saran_udara: None,
    };
    let prm = [h, k.num("pA"), k.num("pB"), k.num("pN")];
    Ok((PitFinal { o, hasil, surf, day, vol, mesh_pit, mesh_topo, topo_g, topo_t, prm, nama: isi.nama.clone(), staging: crate::proyek_pit::staging_aktif(pj), ms: t0.elapsed().as_millis(), luar: Default::default(), lereng: Default::default(), rapi: None }, e))
}
