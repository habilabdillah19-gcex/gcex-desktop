//! Impor berkas (tahap 4): topografi & desain (.str / .dxf) serta block model Surpac (.mdl) memakai pembaca
//! `ps_core::berkas` / `ps_core::mdl` (paritas dengan Pit Studio HTML 0.1.39). Berkas dibaca di thread latar agar UI
//! tetap responsif untuk block model besar.

use ps_core::{berkas, mdl};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Jenis {
    Topo,
    Desain,
    Bm,
}

/// Ringkasan per nomor string (desain bulanan: string 8 = batas desain).
pub struct PerNomor {
    pub sn: i64,
    pub n_string: usize,
    pub n_titik: usize,
    pub desk: String,
}

pub struct Lapisan {
    pub jenis: Jenis,
    pub nama: String,
    pub ukuran: u64,
    /// segmen [x, y, z] (topografi / desain); untuk block model: kotak batas
    pub garis: Vec<Vec<[f64; 3]>>,
    /// nomor string tiap segmen (desain); kosong untuk topografi
    pub sn: Vec<i64>,
    pub per_nomor: Vec<PerNomor>,
    pub bad: usize,
    pub bm: Option<std::sync::Arc<mdl::ModelBlok>>,
    /// ringkasan atribut block model (dihitung sekali saat baca)
    pub atribut: Vec<(String, String)>,
    pub ms: u128,
    pub tampil: bool,
    /// block model yang hanya dimuat sebagian: jendela XY / RL yang dipakai
    pub jendela: Option<String>,
    /// asal di project `.pit.json`: indeks `topo` (objek aslinya disimpan ulang utuh); `usize::MAX` = pit final / pit
    /// diedit dari project (tidak ditulis ulang sebagai `fin`)
    pub asal: Option<usize>,
}

impl Lapisan {
    /// Lapisan dari string project `.pit.json` (topografi / pit final / pit diedit).
    pub fn dari_string(jenis: Jenis, s: &ps_core::proyek_pit::SetString, asal: Option<usize>) -> Self {
        let n = s.l.len();
        Lapisan {
            jenis,
            nama: s.nama.clone(),
            ukuran: 0,
            garis: s.l.clone(),
            sn: if jenis == Jenis::Desain { vec![1; n] } else { vec![] },
            per_nomor: vec![],
            bad: 0,
            bm: None,
            atribut: vec![],
            ms: 0,
            tampil: s.tampil,
            asal,
            jendela: None,
        }
    }
    pub fn n_titik(&self) -> usize {
        self.garis.iter().map(|g| g.len()).sum()
    }
    /// [x0, x1, y0, y1, z0, z1]
    pub fn kotak(&self) -> Option<[f64; 6]> {
        let mut k = [f64::MAX, f64::MIN, f64::MAX, f64::MIN, f64::MAX, f64::MIN];
        for p in self.garis.iter().flatten() {
            for a in 0..3 {
                k[2 * a] = k[2 * a].min(p[a]);
                k[2 * a + 1] = k[2 * a + 1].max(p[a]);
            }
        }
        (k[0] <= k[1]).then_some(k)
    }
}

pub struct Muat {
    pub jenis: Jenis,
    pub nama: String,
    pub prog: Arc<AtomicU32>,
    pub hasil: Arc<Mutex<Option<Result<Lapisan, String>>>>,
}

impl Muat {
    pub fn persen(&self) -> u32 {
        self.prog.load(Ordering::Relaxed)
    }
    pub fn ambil(&self) -> Option<Result<Lapisan, String>> {
        self.hasil.lock().ok()?.take()
    }
}

pub fn mulai(jenis: Jenis, path: std::path::PathBuf) -> Muat {
    mulai_opsi(jenis, path, mdl::OpsiMdl::default())
}

/// `opsi` hanya dipakai block model: jendela XY / RL yang dimuat.
pub fn mulai_opsi(jenis: Jenis, path: std::path::PathBuf, opsi: mdl::OpsiMdl) -> Muat {
    let nama = path.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    let (prog, hasil) = (Arc::new(AtomicU32::new(0)), Arc::new(Mutex::new(None)));
    let (p2, h2, nm) = (prog.clone(), hasil.clone(), nama.clone());
    std::thread::spawn(move || {
        let t0 = std::time::Instant::now();
        let r = baca(jenis, &path, &nm, &opsi, &p2).map(|mut l| {
            l.ms = t0.elapsed().as_millis();
            l
        });
        if let Ok(mut h) = h2.lock() {
            *h = Some(r);
        }
    });
    Muat { jenis, nama, prog, hasil }
}

/// data bawaan (demo): `isi` menghasilkan bita berkas di utas latar
pub fn mulai_data(jenis: Jenis, nama: String, isi: fn() -> Vec<u8>) -> Muat {
    let (prog, hasil) = (Arc::new(AtomicU32::new(0)), Arc::new(Mutex::new(None)));
    let (p2, h2, nm) = (prog.clone(), hasil.clone(), nama.clone());
    std::thread::spawn(move || {
        let t0 = std::time::Instant::now();
        let b = isi();
        let mut l = kosong(jenis, &nm, b.len() as u64);
        let r = isi_bm(&mut l, &mut std::io::Cursor::new(b), &nm, &mdl::OpsiMdl::default(), &p2).map(|()| {
            l.ms = t0.elapsed().as_millis();
            l
        });
        if let Ok(mut h) = h2.lock() {
            *h = Some(r);
        }
    });
    Muat { jenis, nama, prog, hasil }
}

fn kosong(jenis: Jenis, nama: &str, ukuran: u64) -> Lapisan {
    Lapisan { jenis, nama: nama.into(), ukuran, garis: vec![], sn: vec![], per_nomor: vec![], bad: 0, bm: None, atribut: vec![], ms: 0, tampil: true, asal: None, jendela: None }
}

fn isi_bm(l: &mut Lapisan, f: &mut (impl std::io::Read + std::io::Seek), nama: &str, opsi: &mdl::OpsiMdl, prog: &AtomicU32) -> Result<(), String> {
    let m = mdl::baca_mdl(f, nama, opsi, &mut |p, _, _| prog.store(p, Ordering::Relaxed))?;
    let mut k = [f64::MAX, f64::MIN, f64::MAX, f64::MIN, f64::MAX, f64::MIN];
    for j in 0..m.n {
        for (a, (c, s)) in [(m.x[j], m.sx[j]), (m.y[j], m.sy[j]), (m.z[j], m.sz[j])].into_iter().enumerate() {
            k[2 * a] = k[2 * a].min(c - s as f64 / 2.0);
            k[2 * a + 1] = k[2 * a + 1].max(c + s as f64 / 2.0);
        }
    }
    l.garis = kotak_garis(k);
    l.atribut = ringkas_atribut(&m);
    // model yang dimuat sebagian harus terlihat: laporan & cadangan hanya menghitung blok di dalam jendela
    let a = |v: f64| crate::tema::angka(v, 0);
    let mut j = Vec::new();
    if let Some(k) = opsi.kotak {
        j.push(format!("X {} – {} · Y {} – {}", a(k[0]), a(k[1]), a(k[2]), a(k[3])));
    }
    if let (Some(z0), Some(z1)) = (opsi.z_min, opsi.z_maks) {
        j.push(format!("RL {} – {}", a(z0), a(z1)));
    }
    l.jendela = (!j.is_empty()).then(|| j.join(" · "));
    l.bm = Some(std::sync::Arc::new(m));
    Ok(())
}

fn baca(jenis: Jenis, path: &std::path::Path, nama: &str, opsi: &mdl::OpsiMdl, prog: &AtomicU32) -> Result<Lapisan, String> {
    let ukuran = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
    let mut l = kosong(jenis, nama, ukuran);
    match jenis {
        Jenis::Topo => {
            let buf = std::fs::read(path).map_err(|e| format!("{nama}: {e}"))?;
            let (g, bad) = berkas::baca_garis(&buf, nama).map_err(|e| format!("{nama}: {e}"))?;
            l.garis = g;
            l.bad = bad;
        }
        Jenis::Desain => {
            let buf = std::fs::read(path).map_err(|e| format!("{nama}: {e}"))?;
            for s in berkas::baca_str_rinci(&buf, nama).map_err(|e| format!("{nama}: {e}"))? {
                let n0 = s.p.len();
                let p: Vec<[f64; 3]> = s.p.iter().copied().filter(berkas::titik_wajar).collect();
                l.bad += n0 - p.len();
                if p.is_empty() {
                    continue;
                }
                match l.per_nomor.iter_mut().find(|x| x.sn == s.sn) {
                    Some(x) => {
                        x.n_string += 1;
                        x.n_titik += p.len();
                    }
                    None => l.per_nomor.push(PerNomor {
                        sn: s.sn,
                        n_string: 1,
                        n_titik: p.len(),
                        desk: s.d.iter().find(|d| !d.is_empty()).map(|d| d.join(", ")).unwrap_or_default(),
                    }),
                }
                l.sn.push(s.sn);
                l.garis.push(p);
            }
            if l.garis.is_empty() {
                return Err(format!("{nama}: tidak ada string berkoordinat"));
            }
            l.per_nomor.sort_by_key(|x| x.sn);
        }
        Jenis::Bm => {
            let mut f = std::fs::File::open(path).map_err(|e| format!("{nama}: {e}"))?;
            isi_bm(&mut l, &mut f, nama, opsi, prog)?;
        }
    }
    prog.store(100, Ordering::Relaxed);
    Ok(l)
}

/// 12 rusuk kotak sebagai segmen 2 titik
fn kotak_garis(k: [f64; 6]) -> Vec<Vec<[f64; 3]>> {
    let c = |i: usize| [k[i & 1], k[2 + ((i >> 1) & 1)], k[4 + ((i >> 2) & 1)]];
    [(0, 1), (2, 3), (4, 5), (6, 7), (0, 2), (1, 3), (4, 6), (5, 7), (0, 4), (1, 5), (2, 6), (3, 7)].iter().map(|&(a, b)| vec![c(a), c(b)]).collect()
}

/// warna garis lapisan; desain diwarnai per nomor string (string 8 = batas desain, merah)
pub fn warna(l: &Lapisan, i: usize) -> [f32; 3] {
    let rgb = |u: u32| [((u >> 16) & 255) as f32 / 255.0, ((u >> 8) & 255) as f32 / 255.0, (u & 255) as f32 / 255.0];
    match l.jenis {
        Jenis::Topo => rgb(0x5f8a3a),
        Jenis::Bm => rgb(0xf08c00),
        Jenis::Desain => match l.sn.get(i).copied().unwrap_or(1) {
            8 => rgb(0xe03131),
            sn => rgb(crate::tema::PLC[(sn.unsigned_abs() as usize) % crate::tema::PLC.len()]),
        },
    }
}

/// Vertex garis berwarna pos(3) col(3), pasangan per segmen, relatif terhadap titik pusat dunia `o`.
/// `tergali(titik)`: ruas topografi di atas galian tidak digambar (kontur lama tidak melayang di atas pit)
pub fn vertex_garis(lap: &[Lapisan], o: [f64; 3], w: &ps_core::topowarna::TopoWarna, tergali: &dyn Fn([f64; 3]) -> bool) -> Vec<f32> {
    let mut v = Vec::new();
    for l in lap.iter().filter(|l| l.tampil && (l.jenis != Jenis::Topo || w.kontur)) {
        for (i, g) in l.garis.iter().enumerate() {
            let c = if l.jenis == Jenis::Topo { ps_core::hex(w.kc) } else { warna(l, i) };
            for w in g.windows(2) {
                if l.jenis == Jenis::Topo && tergali([0, 1, 2].map(|k| (w[0][k] + w[1][k]) / 2.0)) {
                    continue;
                }
                for p in w {
                    v.extend_from_slice(&[(p[0] - o[0]) as f32, (p[1] - o[1]) as f32, (p[2] - o[2]) as f32]);
                    v.extend_from_slice(&c);
                }
            }
        }
    }
    v
}

/// buang segitiga topografi dari mesh (lapisan Topografi dimatikan)
pub fn buang_topo(m: &mut ps_core::Mesh) {
    let simpan: Vec<bool> = m.tri_blok.iter().map(|&b| b != ps_core::TOPO).collect();
    for v in [&mut m.pos, &mut m.nrm, &mut m.col] {
        let mut i = 0;
        v.retain(|_| {
            i += 1;
            simpan[(i - 1) / 3]
        });
    }
    m.tri_blok.retain(|&b| b != ps_core::TOPO);
}

/// Ringkasan atribut block model: (nama, teks)
pub fn ringkas_atribut(m: &mdl::ModelBlok) -> Vec<(String, String)> {
    let mut r = Vec::new();
    for (a, v) in &m.num {
        let (mut lo, mut hi, mut s, mut n) = (f64::MAX, f64::MIN, 0.0, 0usize);
        for &x in v {
            let x = x as f64;
            if x.is_finite() {
                lo = lo.min(x);
                hi = hi.max(x);
                s += x;
                n += 1;
            }
        }
        r.push((
            a.clone(),
            if n > 0 {
                format!("{} – {} · μ {}", crate::tema::angka(lo, 3), crate::tema::angka(hi, 3), crate::tema::angka(s / n as f64, 3))
            } else {
                "–".into()
            },
        ));
    }
    for (a, c) in &m.kat {
        let isi: Vec<String> = c.kamus.iter().zip(&c.jumlah).take(6).map(|(k, n)| format!("{k} ({n})")).collect();
        r.push((a.clone(), format!("{}{}", isi.join(", "), if c.kamus.len() > 6 { " …" } else { "" })));
    }
    r
}

/// Ukuran blok terbanyak (maks 3), seperti `m.sizes` HTML.
pub fn ukuran_blok(m: &mdl::ModelBlok) -> String {
    let mut c = std::collections::BTreeMap::<u8, usize>::new();
    for &l in &m.lv {
        *c.entry(l).or_default() += 1;
    }
    let mut v: Vec<(u8, usize)> = c.into_iter().collect();
    v.sort_by(|a, b| b.1.cmp(&a.1));
    let rt = m.kepala.root;
    let s = |l: u8, a: usize| rt[a] * 2f64.powi(-(l as i32));
    v.iter().take(3).map(|&(l, _)| format!("{}×{}×{}", s(l, 0), s(l, 1), s(l, 2))).collect::<Vec<_>>().join(", ") + &format!(" m ({} ukuran)", v.len())
}

#[cfg(test)]
mod uji_topo {
    use super::*;

    fn lap() -> Lapisan {
        let mut l = kosong(Jenis::Topo, "t", 0);
        l.garis = vec![vec![[0.0, 0.0, 10.0], [2.0, 0.0, 10.0], [4.0, 0.0, 10.0]]];
        l
    }

    #[test]
    fn kontur_di_atas_galian_dibuang() {
        let w = ps_core::topowarna::TopoWarna::default();
        let n = |f: &dyn Fn([f64; 3]) -> bool| vertex_garis(&[lap()], [0.0; 3], &w, f).len() / 12;
        assert_eq!(n(&|_| false), 2);
        assert_eq!(n(&|p| p[0] < 2.0), 1);
    }

    #[test]
    fn permukaan_topo_disembunyikan() {
        let mut m = ps_core::Mesh::default();
        for b in [ps_core::TOPO, 3] {
            m.pos.extend([[b as f32; 3]; 3]);
            m.nrm.extend([[0.0; 3]; 3]);
            m.col.extend([[0.0; 3]; 3]);
            m.tri_blok.push(b);
        }
        buang_topo(&mut m);
        assert_eq!((m.pos.len(), m.nrm.len(), m.col.len(), m.tri_blok), (3, 3, 3, vec![3]));
        assert_eq!(m.pos[0], [3.0; 3]);
    }
}
