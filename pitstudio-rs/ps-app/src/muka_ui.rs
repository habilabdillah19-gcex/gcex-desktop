//! Pit Schedule › tampilan Permukaan per periode dan ekspor face position untuk jadwal blok (a102 `plVw`, a54 `plFaceStr` /
//! `plFaceDxf`; mesin: `ps_core::muka_jadwal`).

use super::*;
use ps_core::jalur::Kisi;
use ps_core::muka_jadwal::{Galian, urut_selesai};

const WASTE: u32 = 0xa1887f;
const PUDAR: u32 = 0xc9c4b8;

/// warna kelas kadar ke-`i` (bawaan GT.rules: LG hijau, HG merah, tambahan oranye)
fn warna_kelas(i: usize) -> [f32; 3] {
    ps_core::hex(*[0x7ee04a, 0xff1a1a].get(i).unwrap_or(&0xffa94d))
}

/// panjang deret terpanjang bernilai sama
fn deret(v: impl Iterator<Item = Option<i32>>) -> i64 {
    let (mut maks, mut n, mut lama) = (1, 0, None);
    for q in v {
        n = if q.is_some() && q == lama { n + 1 } else { 1 };
        lama = q;
        maks = maks.max(n);
    }
    maks
}

impl App {
    /// jadwal blok sedang ditampilkan sebagai permukaan
    pub(super) fn mj_aktif(&self) -> bool {
        self.bt.muka && self.ada_hasil && !self.jl.aktif && !self.alat_aktif()
    }

    pub(super) fn mj_set(&mut self, on: bool) {
        self.bt.muka = on;
        self.tampil.warna = ModeWarna::Periode;
        self.un.warna = Default::default();
        if on {
            // blok tidak tampak: klik kunci & animasi alat tidak berlaku
            self.bt.kunci_on = false;
            self.alat = false;
            self.tampil.sampai_periode = self.tampil.sampai_periode.max(1);
            self.lini = true;
        }
        self.kotor = true;
    }

    fn mj<R>(&self, f: impl FnOnce(&Galian, &DataJadwal, &ps_core::jadwal::HasilJadwal) -> R) -> Option<R> {
        let j = self.jadwal.as_ref()?;
        let h = j.hasil.as_ref()?;
        let p = &self.proyek;
        let d = p.hitung.as_ref()?;
        let g = &d.grid;
        let kisi = Kisi {
            bx: g.bx,
            by: g.by,
            u: [g.ux, g.uy],
            v: [g.vx, g.vy],
            s0: g.s0,
            t0: g.t0,
            nx: p.nx,
            ny: p.ny,
            h: g.h,
            cx: Vec::new(),
            cy: Vec::new(),
            z0: d.z0.iter().map(|z| z.map_or(f32::NAN, |z| z as f32)).collect(),
        };
        let n = |v: f64| v.round() as i64;
        let ns = if self.bt.dari_pit {
            (n(self.bt.a.uk.strip / g.by), n(self.bt.a.uk.blok / g.bx))
        } else {
            let y = (0..p.nx).map(|i| deret((0..p.ny).map(|y| p.strip[y * p.nx + i]))).max();
            let x = (0..p.ny).map(|y| deret((0..p.nx).map(|i| p.blokx[y * p.nx + i]))).max();
            (y.unwrap_or(1), x.unwrap_or(1))
        };
        let blok = j.inp.blok.iter().map(|o| (o.k, o.s, o.b)).collect();
        Some(f(&Galian::new(&kisi, p.bh, ns, &d.fl, &p.strip, &p.blokx, blok, urut_selesai(h)), j, h))
    }

    /// indeks periode kalender dari kartu lini waktu terpilih
    fn mj_periode(&self) -> Option<usize> {
        let h = self.jadwal.as_ref()?.hasil.as_ref()?;
        h.periode.get((self.tampil.sampai_periode as usize).checked_sub(1)?).map(|q| q.p)
    }

    fn mj_kelas(&self) -> &[ps_core::cadangan::KelasData] {
        self.proyek.hitung.as_ref().map_or(&[], |h| &h.aturan.kelas)
    }

    /// permukaan galian di 3D (true = topografi sudah digambar)
    pub(super) fn mj_mesh(&self, m: &mut Mesh, o: &[f64; 3]) -> bool {
        let (true, Some(p)) = (self.mj_aktif(), self.mj_periode()) else { return false };
        let kelas = self.mj_kelas();
        self.mj(|q, j, _| {
            let s = q.permukaan(Some(p));
            let dasar: Vec<[f32; 3]> = j
                .inp
                .blok
                .iter()
                .map(|b| {
                    // `plSurfCls`: waste dominan → cokelat, selain itu kelas kadar
                    let fo = b.wv.filter(|_| b.vol > 0.0).map_or(1.0, |w| (b.vol - w) / b.vol);
                    if !(b.ore > 0.0) || fo < 0.35 {
                        return ps_core::hex(WASTE);
                    }
                    let g = b.g.unwrap_or(0.0);
                    kelas.iter().rposition(|k| g >= k.lo && k.hi.is_none_or(|h| g < h)).map_or(ps_core::hex(0xf4c430), warna_kelas)
                })
                .collect();
            let pudar = ps_core::hex(PUDAR);
            let tin = self.permukaan.as_ref();
            let (z0, z1) = s.z.iter().filter(|z| z.is_finite()).fold((f32::MAX, f32::MIN), |(a, b), &z| (a.min(z), b.max(z)));
            // tanpa lapisan topografi: kotak yang belum digali digambar datar
            let gali: Vec<bool> = (0..s.z.len()).map(|c| s.blok[c].is_some() || (tin.is_none() && s.z[c].is_finite())).collect();
            let topo = |x: f64, y: f64| match (&self.pf.hasil, tin) {
                (Some(p), _) => p.topo_z(x, y),
                (_, Some(t)) => t.z(x, y).unwrap_or(f64::NAN),
                _ => f64::NAN,
            };
            q.g.mesh(m, &s.z, &gali, tin, o, &topo, &|c| match s.blok[c] {
                Some(b) if s.periode[c] == p => dasar[b],
                Some(b) => [0, 1, 2].map(|i| dasar[b][i] + (pudar[i] - dasar[b][i]) * 0.4),
                None => ps_core::warna_topo(s.z[c] as f64, z0 as f64, z1 as f64),
            });
        })
        .is_some()
    }

    /// garis face position periode terpilih; pada tampilan Permukaan, garis lain di atas kotak tergali dibuang dulu
    pub(super) fn mj_garis(&self, v: &mut Vec<f32>, o: [f64; 3]) {
        if self.jl.aktif || !self.ada_hasil {
            return;
        }
        let Some(p) = self.mj_periode() else { return };
        self.mj(|q, _, _| {
            if self.mj_aktif() {
                let s = q.permukaan(Some(p));
                *v = v
                    .chunks_exact(12)
                    .filter(|w| q.g.kotak((w[0] + w[6]) as f64 / 2.0 + o[0], (w[1] + w[7]) as f64 / 2.0 + o[1]).is_none_or(|c| s.blok[c].is_none()))
                    .flatten()
                    .copied()
                    .collect();
            }
            let c = ps_core::hex(0xffd43b);
            for w in q.garis(p).iter().flat_map(|l| l.windows(2)).flatten() {
                v.extend_from_slice(&[(w[0] - o[0]) as f32, (w[1] - o[1]) as f32, (w[2] - o[2] + 0.4) as f32]);
                v.extend_from_slice(&c);
            }
        });
    }

    pub(super) fn mj_legenda(&self, kotak: &dyn Fn(&mut egui::Ui, [f32; 3], &str), ui: &mut egui::Ui) {
        for (i, k) in self.mj_kelas().iter().enumerate() {
            kotak(ui, warna_kelas(i), &k.nama);
        }
        kotak(ui, ps_core::hex(WASTE), "waste");
        kotak(ui, ps_core::hex(PUDAR), t("pudar = periode sebelumnya"));
        kotak(ui, ps_core::hex(0xffd43b), t("face position"));
    }

    /// 1 = face position .str (periode terpilih, atau semua periode bila belum ada yang dipilih), 2 = permukaan .dxf
    pub(super) fn mj_ekspor(&mut self, n: u8, ke: Option<std::path::PathBuf>) {
        let sp = self.tampil.sampai_periode as usize;
        let nama = ps_core::ekspor_pit::pj_name(self.pit.as_ref().and_then(|p| p["name"].as_str()).unwrap_or(&self.nama_file), false);
        let hasil = self.mj(|q, _, h| {
            if n == 2 {
                let i = sp.max(1);
                return h.periode.get(i - 1).map(|p| (format!("{nama}_face_periode{i}.dxf"), q.dxf(p.p)));
            }
            let lab: Vec<(usize, String)> = h.periode.iter().enumerate().filter(|(i, p)| (sp == 0 || i + 1 == sp) && !p.blok.is_empty()).map(|(_, p)| (p.p, p.lab.clone())).collect();
            let akhir = if sp > 0 { format!("_P{sp}") } else { String::new() };
            Some((format!("{nama}_face_position{akhir}.str"), q.str(&nama, &pit_ui::tanggal_str(), &lab)))
        });
        let Some((berkas, isi)) = hasil.flatten() else { return };
        let ext = if n == 2 { "dxf" } else { "str" };
        let Some(path) = ke.or_else(|| rfd::FileDialog::new().add_filter(ext, &[ext]).set_file_name(&berkas).save_file()) else { return };
        self.pesan = match std::fs::write(&path, isi) {
            Ok(()) => tr!("Disimpan: {}", path.display()),
            Err(e) => tr!("⚠ Gagal menyimpan: {}", e),
        };
    }
}
