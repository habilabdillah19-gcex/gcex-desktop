//! Naskah video **pembentukan pit final** (`PITSTUDIO_NASKAH=pit`, project
//! `PITSTUDIO_PIT` = isi `data/proyek/switchback.pit.json.gz`): satu pit dalam dengan jalan switchback. Pit dihitung mesin yang
//! sebenarnya lewat tombol *Buat pit*, lalu galiannya diputar dari permukaan sampai lantai.

use super::*;
use crate::naskah::{Op, teks};

/// kamera ke pusat pit (geser E, N dari pusat lantai; RL)
fn kam(p: [f64; 3], yaw: f32, pitch: f32, jarak: f32, ms: f64) -> Op {
    Op::Kamera(
        Box::new(move |a| {
            let (o, c) = (a.proyek.pusat(), a.pusat_lantai());
            Kamera { yaw, pitch, jarak, target: Vec3::new((c[0] + p[0] - o[0]) as f32, (c[1] + p[1] - o[1]) as f32, (p[2] - o[2]) as f32) }
        }),
        ms,
    )
}
fn k(b: &str, j: &str, c: String) -> Op {
    Op::Kartu(b.into(), j.into(), c)
}
fn f(g: impl FnOnce(&mut App) + 'static) -> Op {
    Op::Jalan(Box::new(g))
}

impl App {
    fn pusat_lantai(&self) -> [f64; 2] {
        let l = self.pit.as_ref().and_then(|p| p["base"]["src"].as_array().cloned()).unwrap_or_default();
        let n = l.len().max(1) as f64;
        [0, 1].map(|i| l.iter().filter_map(|q| q[i].as_f64()).sum::<f64>() / n)
    }
    pub(super) fn siapkan_naskah_pit(&mut self) {
        self.pilih = Pilih::PitFinal;
        (self.legenda, self.vtab) = (false, 0);
        // hasil ditahan tertutup topografi sampai galian diputar
        self.pf.sampai = Some(1e9);
        let mut n = naskah::Naskah::baru(susun());
        n.kartu_min = 5_000.0;
        self.naskah = Some(n);
    }
}

fn susun() -> Vec<Op> {
    vec![
        kam([0.0, 60.0, 280.0], -2.1, 0.6, 1750.0, 50.0),
        k("1 · Topografi", "Rona awal & lantai pit", "Lantai pit digambar mengikuti dasar bijih yang kecil dan dalam, di RL 0.".into()),
        kam([0.0, 40.0, 260.0], -1.57, 0.85, 1350.0, 8000.0),
        Op::TungguKamera,
        k("2 · Parameter", "Bench, berm, jalan", "Bench 5 m, berm 4 m tiap 3 bench, muka 65°. Jalan 12 m, 10 %, pola lurus + switchback. Sudut keseluruhan maks 55°.".into()),
        Op::Ke(naskah::Sasaran::Isian("Tinggi bench".into())),
        Op::Ke(naskah::Sasaran::Isian("Lebar berm".into())),
        Op::Ke(naskah::Sasaran::Isian("Lebar jalan".into())),
        Op::Klik(teks("▶ Buat pit")),
        Op::Ke(naskah::Sasaran::Hitung(Box::new(|_| Some(egui::Pos2::new(700.0, -60.0))))),
        Op::Tunggu(Box::new(|a| a.pf.hasil.is_some() && a.pf.jalan.is_none()), 600_000.0),
        f(|a| a.ra.buka = false),
        Op::Rakit(Box::new(gali)),
    ]
}

/// galian dari titik tertinggi bibir pit ke lantai, lalu jalan switchback dari dekat
fn gali(a: &mut App) -> Vec<Op> {
    let Some(h) = a.pf.hasil.clone() else { return Vec::new() };
    let atas = h.day.iter().flat_map(|s| &s.pts).map(|p| p[2]).fold(f64::MIN, f64::max);
    let dasar = h.hasil.s.iter().map(|s| s.z).filter(|z| z.is_finite()).fold(f64::MAX, f64::min);
    let di = |u: f64| atas + (dasar - atas) * u;
    let (n, v) = (h.hasil.bench.len(), h.vol.tot / 1e6);
    vec![
        k("3 · Penggalian", "Mulai dari bench teratas", "Bench teratas dibuka lebih dulu. Selama masih memotong lereng, alat masuk langsung dari permukaan.".into()),
        Op::Gali(atas, di(0.3), 12_000.0),
        kam([0.0, 20.0, 230.0], -1.45, 0.92, 1200.0, 12_000.0),
        Op::TungguKamera,
        k("3 · Penggalian", "Jalan mulai berbalik arah", "Jalan masuk dari bibir selatan (RL 285), menyusuri dinding, lalu berbalik di landasan switchback.".into()),
        Op::Gali(di(0.3), di(0.68), 15_000.0),
        kam([0.0, 10.0, 170.0], -1.75, 0.95, 1020.0, 15_000.0),
        Op::TungguKamera,
        k("3 · Penggalian", "Turun ke lantai", "Makin dalam ruang makin sempit, jadi titik balik makin rapat sampai lantai RL 0.".into()),
        Op::Gali(di(0.68), dasar, 13_000.0),
        kam([0.0, 0.0, 110.0], -1.5, 0.98, 820.0, 13_000.0),
        Op::TungguKamera,
        f(|a| (a.pf.sampai, a.kotor) = (None, true)),
        k("4 · Jalan angkut", "Enam titik balik", "Jalan 10 % selebar 12 m menyusuri dinding barat–selatan–timur; dinding utara di atas RL 150 bersih dari jalan.".into()),
        kam([0.0, 10.0, 60.0], -1.15, 0.85, 430.0, 7_000.0),
        Op::TungguKamera,
        kam([-20.0, 60.0, 130.0], -0.75, 0.8, 560.0, 9_000.0),
        Op::TungguKamera,
        kam([-150.0, 60.0, 210.0], 0.0, 0.8, 560.0, 9_000.0),
        Op::TungguKamera,
        k(
            "5 · Pit final",
            "Satu lubang, siap dijadwalkan",
            format!("{n} bench, dalam {} m dari bibir tertinggi, galian {} juta m³, bukaan {} ha.", angka(atas - dasar, 0), angka(v, 1), angka(h.vol.area / 1e4, 0)),
        ),
        kam([0.0, 20.0, 180.0], -1.3, 0.92, 1080.0, 9_000.0),
        Op::TungguKamera,
        kam([0.0, 20.0, 180.0], -1.75, 1.1, 1150.0, 7_000.0),
        Op::TungguKamera,
        Op::Diam(900.0),
    ]
}
