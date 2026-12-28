//! Naskah video **Pit Schedule** (Inggris): blok tambang → tanpa aturan → aturan tambang → target SR → alat → penampang →
//! strategi lain → laporan. Data latihan fiktif demo K. Angka di kartu dibaca dari hasil jadwal saat itu, bukan ditulis tetap.

use super::*;
use crate::naskah::{Op, Sasaran, teks};
use egui::{Key, PointerButton, Pos2};

pub(super) fn k(b: &str, j: &str, c: &str) -> Op {
    Op::Kartu(b.into(), j.into(), c.into())
}
pub(super) fn klik(s: &str) -> Op {
    Op::Klik(teks(s))
}
pub(super) fn isi(label: &str, v: &str) -> Vec<Op> {
    vec![Op::Klik(Sasaran::Isian(label.into())), Op::Ketik(v.into()), Op::Tombol(Key::Enter)]
}
fn kam(y: f32, p: f32, f: f32, ms: f64) -> Op {
    Op::Kamera(Box::new(move |a| { let q = a.kamera_utuh(y, p); let s = a.rect_3d.width() / a.rect_3d.height().max(1.0); Kamera { jarak: q.jarak * f * (1.3 / s).max(1.0), ..q } }), ms)
}
/// seret di area 3D (pecahan lebar / tinggi)
fn seret3(app: &App, l: &[[f32; 2]], v: f64, b: PointerButton) -> Op {
    let r = app.rect_3d;
    Op::Seret(l.iter().map(|q| Pos2::new(r.left() + q[0] * r.width(), r.top() + q[1] * r.height())).collect(), v, b)
}
pub(super) fn seret(l: &'static [[f32; 2]], v: f64) -> Op {
    Op::Rakit(Box::new(move |a| vec![seret3(a, l, v, PointerButton::Primary)]))
}
fn ke3(x: f32, y: f32) -> Op {
    Op::Ke(Sasaran::Hitung(Box::new(move |a| Some(Pos2::new(a.rect_3d.left() + x * a.rect_3d.width(), a.rect_3d.top() + y * a.rect_3d.height())))))
}
pub(super) fn periode(n: usize) -> Op {
    Op::Klik(Sasaran::Hitung(Box::new(move |a| a.kartu0.map(|p| p + Vec2::new(70.0 * (n - 1) as f32, 0.0)))))
}

struct Angka {
    hari: usize,
    tanpa_ore: usize,
    sumur: usize,
    bench: usize,
    kena: i64,
}
fn angka_hasil(a: &App) -> Angka {
    let h = a.jadwal.as_ref().and_then(|j| j.hasil.as_ref()).expect("hasil jadwal");
    Angka {
        hari: h.periode.len(),
        tanpa_ore: h.periode.iter().filter(|p| p.ore <= 0.0).count(),
        sumur: h.buka.iter().filter(|b| b.ada_atas > 0 && b.atas < 3).count(),
        bench: h.buka.len(),
        kena: h.ok_pct as i64,
    }
}
/// kartu yang kalimatnya memakai angka hasil saat itu
fn kh(b: &'static str, j: &'static str, f: impl Fn(&Angka) -> String + 'static) -> Op {
    Op::Rakit(Box::new(move |a| {
        let x = angka_hasil(a);
        eprintln!("angka: {} hari · {} tanpa ore · {} dari {} bench < 3 blok · {}% kena SR", x.hari, x.tanpa_ore, x.sumur, x.bench, x.kena);
        vec![k(b, j, &f(&x))]
    }))
}

impl App {
    /// titik dunia → layar area 3D
    pub(super) fn layar3(&self, e: f64, n: f64, z: f64) -> Option<Pos2> {
        let r = self.rect_3d;
        let o = self.proyek.pusat();
        let c = self.kam.vp(r.width() / r.height()) * Vec4::new((e - o[0]) as f32, (n - o[1]) as f32, (z - o[2]) as f32, 1.0);
        (c.w > 0.0).then(|| Pos2::new(r.left() + (c.x / c.w + 1.0) / 2.0 * r.width(), r.top() + (1.0 - c.y / c.w) / 2.0 * r.height()))
    }
    /// blok ore berkadar tertinggi yang benar-benar tampak di layar
    pub(super) fn blok_tampak(&self) -> Option<Pos2> {
        let r = self.rect_3d;
        let inv = self.kam.vp(r.width() / r.height()).inverse();
        let mut b: Option<(f64, Pos2)> = None;
        for iy in 6..15 {
            for ix in 6..15 {
                let (x, y) = (ix as f32 / 20.0, iy as f32 / 20.0);
                let (nx, ny) = (x * 2.0 - 1.0, 1.0 - y * 2.0);
                let (a, c) = (inv * Vec4::new(nx, ny, 0.0, 1.0), inv * Vec4::new(nx, ny, 1.0, 1.0));
                let (a, c) = (a.truncate() / a.w, c.truncate() / c.w);
                let Some(o) = raycast(&self.mesh, a, (c - a).normalize()).and_then(|h| self.proyek.blok.get(h.0 as usize)) else { continue };
                let g = o.g.unwrap_or(0.0);
                if o.ore > 0.0 && b.is_none_or(|q| g > q.0) {
                    b = Some((g, Pos2::new(r.left() + x * r.width(), r.top() + y * r.height())));
                }
            }
        }
        b.map(|q| q.1)
    }

    pub(super) fn siapkan_naskah(&mut self) {
        self.demo_muat();
        self.hapus_hasil();
        self.legenda = true;
        self.lini = true;
        self.tampil.warna = ModeWarna::Bench;
        self.un.warna = Default::default();
        self.kam = Kamera { jarak: self.kam.jarak * 1.25, ..self.kamera_utuh(-1.5, 0.5) };
        self.naskah = Some(naskah::Naskah::baru(susun()));
    }
}

fn susun() -> Vec<Op> {
    let mut v: Vec<Op> = Vec::new();
    // ---------------------------------------------------------------- 0 pembuka
    v.extend([
        // regresi: hapus hasil jadwal juga menghapus ringkasan & waktu hitungnya di panel
        Op::Periksa("ringkasan jadwal lama terhapus", |a| a.jadwal.as_ref().is_none_or(|j| j.ringkas.is_empty() && j.ms == 0.0)),
        kam(-0.75, 0.72, 1.0, 9500.0),
        Op::Judul("Pit Schedule".into(), "From mining blocks to a day-by-day mine plan".into(), 6500.0),
        k("PIT STUDIO · SCHEDULING", "Mining blocks", "The pit area is divided into 631 mining blocks on 13 benches, each 10 m high. Every block already carries its volume, ore tonnes and grade."),
        Op::Diam(3600.0),
        klik("Block model 3D"),
        Op::Diam(700.0),
        klik("Kadar"),
        Op::Diam(900.0),
        seret(&[[0.72, 0.62], [0.52, 0.55], [0.34, 0.58]], 330.0),
        Op::Diam(500.0),
        klik("Ore / waste"),
        Op::Diam(1400.0),
        k("1 · THE BLOCKS", "Read a single block", "Click any block: bench, elevation, volume, ore, grade, waste and strip ratio. Its mining period is still empty, because nothing is scheduled yet."),
        klik("Kadar"),
        Op::Diam(500.0),
        Op::Klik(Sasaran::Hitung(Box::new(|a| a.blok_tampak()))),
        Op::Diam(4800.0),
        klik("Lepas pilihan"),
        Op::Diam(400.0),
        klik("☰ Legenda"),
        Op::Rakit(Box::new(|a| {
            let p = Pos2::new(a.rect_3d.right() + 1.0, a.rect_3d.center().y + 60.0);
            vec![Op::Seret(vec![p, p + Vec2::new(45.0, 5.0), p + Vec2::new(78.0, 0.0)], 190.0, PointerButton::Primary)]
        })),
        Op::Diam(300.0),
    ]);
    // ---------------------------------------------------------------- 1 tanpa aturan
    v.extend([
        k("2 · OPEN PIT SCHEDULE", "Four steps, one panel", "Data, mining blocks, mining sequence, results. Drag the panel edge to give the 3D view more room."),
        klik("Fase 1"),
        Op::Diam(900.0),
        Op::Rakit(Box::new(|a| {
            let r = a.rect_3d;
            let p = Pos2::new(r.right() + 1.0, r.center().y);
            vec![Op::Seret(vec![p, p + Vec2::new(60.0, 6.0), p + Vec2::new(118.0, 0.0)], 190.0, PointerButton::Primary)]
        })),
        kam(-0.75, 0.75, 1.0, 1800.0),
        Op::Diam(700.0),
        klik("Data & area"),
        Op::Diam(1300.0),
        Op::Klik(Sasaran::Di("Blok tambang".into(), 0.4, 0.95)),
        Op::Diam(1900.0),
        klik("Urutan gali"),
        Op::Diam(900.0),
        k("3 · A FIRST ATTEMPT", "No mining rules", "First run without rules: switch off the drop cut and set the working floor to 0 blocks. The scheduler is now free to take the best block anywhere."),
        klik("Bench baru dibuka dari jalan angkut (drop cut)"),
        Op::Diam(700.0),
    ]);
    v.extend(isi("Lantai kerja: bench bawah dibuka setelah bench atas tergali", "0"));
    v.extend([
        Op::Diam(700.0),
        klik("▶ Jalankan"),
        kam(-0.75, 0.95, 0.82, 3200.0),
        Op::Diam(1500.0),
        kh("3 · A FIRST ATTEMPT", "It digs a sump", |x| {
            format!("{} days are scheduled, but {} of {} benches open with fewer than 3 blocks mined above them. That leaves a narrow hole with no room for an excavator and trucks.", x.hari, x.sumur, x.bench)
        }),
        periode(3),
        Op::Diam(900.0),
        periode(5),
        Op::Diam(900.0),
        periode(7),
        Op::Diam(1100.0),
        seret(&[[0.35, 0.45], [0.5, 0.5], [0.66, 0.47]], 260.0),
        Op::Diam(2600.0),
    ]);
    // ---------------------------------------------------------------- 2 aturan tambang
    v.extend([
        k("4 · MINING RULES", "Drop cut and working floor", "Each new bench must start beside the haul road at its own elevation, and only after 6 blocks above it are gone. That leaves room to load and turn."),
        klik("Urutan gali"),
        Op::Diam(600.0),
        klik("Bench baru dibuka dari jalan angkut (drop cut)"),
        Op::Diam(600.0),
    ]);
    v.extend(isi("Lantai kerja: bench bawah dibuka setelah bench atas tergali", "6"));
    v.extend([
        Op::Diam(1500.0),
        klik("▶ Jalankan"),
        Op::Diam(1500.0),
        kh("4 · MINING RULES", "Bench by bench", |x| {
            format!("Same blocks, same fleet, still {} days. Benches opened too early: {} of {}. The top bench widens first, then the pit steps down.", x.hari, x.sumur, x.bench)
        }),
        periode(3),
        Op::Diam(900.0),
        periode(5),
        Op::Diam(900.0),
        periode(7),
        Op::Diam(1100.0),
        seret(&[[0.62, 0.46], [0.48, 0.52], [0.36, 0.47]], 260.0),
        Op::Diam(2200.0),
        // ------------------------------------------------------------ 3 target SR
        kh("5 · ORE SUPPLY", "The plan is safe, not steady", |x| {
            format!("The rules fixed the geometry, not the mill feed: {} of {} days deliver no ore at all. A max strip ratio forces ore and waste to be mined together.", x.tanpa_ore, x.hari)
        }),
        Op::Ke(Sasaran::Hitung(Box::new(|a| a.kartu0.map(|p| p + Vec2::new(300.0, 0.0))))),
        Op::Roda(-55.0, 34),
        Op::Diam(900.0),
        Op::Roda(110.0, 20),
        klik("Urutan gali"),
        Op::Diam(500.0),
    ]);
    v.extend(isi("SR maks", "1.5"));
    v.extend(isi("Kuncian SR maks wajib di", "90"));
    v.extend([
        Op::Diam(900.0),
        klik("▶ Jalankan"),
        Op::Diam(1300.0),
        kh("5 · ORE SUPPLY", "Ore almost every day", |x| {
            format!("Days without ore drop to {}. The strip-ratio target is met in {}% of periods; the periods that miss it are outlined in red on the timeline.", x.tanpa_ore, x.kena)
        }),
        Op::Ke(Sasaran::Hitung(Box::new(|a| a.kartu0.map(|p| p + Vec2::new(300.0, 0.0))))),
        Op::Roda(-55.0, 34),
        Op::Diam(2600.0),
        Op::Roda(110.0, 20),
        Op::Diam(2800.0),
    ]);
    // ---------------------------------------------------------------- 4 alat
    v.extend([
        k("6 · EQUIPMENT", "Watch the shift work", "The loader follows the digging order block by block and trucks haul to the pit edge. Each period waits until the loader has finished the previous one."),
        Op::Klik(Sasaran::Di("×".into(), 0.6, 0.9)),
        kam(-0.55, 0.62, 0.72, 3600.0),
        periode(2),
        Op::Diam(500.0),
        klik("Animasi alat"),
        Op::Diam(900.0),
        klik("▶"),
        Op::Diam(2600.0),
        seret(&[[0.7, 0.4], [0.5, 0.44], [0.3, 0.4]], 210.0),
        Op::Diam(1800.0),
        klik("1×"),
        Op::Diam(2400.0),
        kam(-1.9, 0.5, 0.6, 7000.0),
        Op::TungguKamera,
        Op::Diam(1500.0),
        klik("❚❚"),
        klik("Animasi alat"),
        Op::Diam(500.0),
    ]);
    // ---------------------------------------------------------------- 5 penampang
    v.extend([
        k("7 · LOOK INSIDE", "Draw a section line", "Split view puts 3D and section side by side. Pick A, stretch the line across the pit, and drop B."),
        klik("Split"),
        kam(-1.35, 0.85, 1.15, 2200.0),
        Op::TungguKamera,
        klik("Pilih A–B di 3D"),
        Op::Diam(400.0),
        Op::Klik(Sasaran::Hitung(Box::new(|a| titik_garis(a, 0.06, 0.32)))),
        Op::Diam(400.0),
        Op::Klik(Sasaran::Hitung(Box::new(|a| titik_garis(a, 0.94, 0.62)))),
        Op::Diam(1800.0),
        k("7 · LOOK INSIDE", "Cut the schedule open", "View in 3D slices the blocks along A–B. Colour is mining order, blue first and red last, so you can check that the pit really goes down in sequence."),
        klik("Lihat di 3D"),
        Op::Diam(5200.0),
        klik("Lihat di 3D"),
        Op::Diam(1300.0),
        klik("3D"),
        Op::Diam(300.0),
        // regresi: jendela sayatan yang dibuka tab Split tidak tertinggal di tab 3D
        Op::Periksa("sayatan tab Split tertutup di tab 3D", |a| !a.say.buka),
        // ------------------------------------------------------------ satu bench
        k("7 · LOOK INSIDE", "One bench at a time", "The Data tab lists every bench. Click a row and the plan shows only that bench, coloured by mining order: a quick check of the digging direction."),
        klik("Level plan"),
        Op::Rakit(Box::new(|a| {
            a.tampil.sampai_periode = 0;
            a.kotor = true;
            Vec::new()
        })),
        Op::Klik(Sasaran::Di("DATA".into(), 0.8, 1.0)),
        Op::Diam(900.0),
        klik("340"),
        Op::Diam(3000.0),
        klik("310"),
        Op::Diam(3000.0),
        klik("310"),
        Op::Diam(500.0),
        Op::Klik(Sasaran::Di("PROPERTIES".into(), 0.8, 1.0)),
        klik("3D"),
    ]);
    // ---------------------------------------------------------------- 6 strategi lain
    v.extend([
        k("8 · WHAT IF", "Another digging strategy", "Same rules, different geometry: open at the centre and widen like a cone. Pick the strategy, type a 35° working slope and allow a strip ratio of 2."),
        klik("Fase 1"),
        kam(-0.75, 0.8, 0.92, 2600.0),
        Op::Diam(700.0),
        klik("Urutan gali"),
        Op::Diam(400.0),
        Op::Klik(Sasaran::Isian("Strategi gali".into())),
        Op::Diam(700.0),
        klik("Dari titik pusat"),
        Op::Diam(700.0),
    ]);
    v.extend(isi("    lereng kerja maks", "35"));
    v.extend(isi("SR maks", "2"));
    v.extend([
        Op::Diam(700.0),
        klik("▶ Jalankan"),
        Op::Diam(1400.0),
        kh("8 · WHAT IF", "Watch the benches step down", |x| {
            format!("Recalculated in a fraction of a second: {}% of periods on target, {} days without ore. Press play and the pit opens at the centre, then deepens day by day.", x.kena, x.tanpa_ore)
        }),
        Op::Klik(Sasaran::Di("×".into(), 0.6, 0.9)),
        Op::Diam(700.0),
        klik("▶"),
        kam(1.35, 0.78, 0.78, 33000.0),
        ke3(0.9, 0.86),
        Op::Tunggu(Box::new(|a| a.tampil.sampai_periode >= 330), 45000.0),
        klik("❚❚"),
        Op::TungguKamera,
        Op::Diam(1500.0),
    ]);
    // ---------------------------------------------------------------- 7 laporan
    v.extend([
        k("9 · REPORT", "Numbers behind the picture", "Results lists every period: ore, grade, strip ratio, blocks and fleet use. One click saves the plan as a CSV report."),
        klik("Hasil & volume"),
        kam(-0.75, 0.78, 1.0, 5200.0),
        Op::Diam(900.0),
        klik("▦ Hasil rencana"),
        Op::Diam(900.0),
        Op::Rakit(Box::new(|a| {
            let r = a.rect_3d;
            vec![Op::Ke(Sasaran::Hitung(Box::new(move |_| Some(Pos2::new(r.right() + 190.0, r.top() + 330.0))))), Op::Roda(-60.0, 26)]
        })),
        Op::Diam(1300.0),
        klik("⇩ CSV"),
        Op::Diam(2800.0),
        k("PIT STUDIO · SCHEDULING", "Rules, targets, plan", "Set the rules, type a target, run, compare. Everything runs offline on one computer; all data shown here is fictitious."),
        Op::Klik(Sasaran::Di("×".into(), 0.6, 0.9)),
        kam(-0.2, 0.6, 1.05, 6500.0),
        Op::Diam(6500.0),
    ]);
    v
}

/// titik garis A–B: pecahan (x, y) rentang kotak blok tambang, di permukaan topografi
fn titik_garis(a: &App, fx: f64, fy: f64) -> Option<Pos2> {
    let p = &a.proyek;
    let ada: Vec<(usize, usize)> = (0..p.nx * p.ny).filter(|&c| p.strip[c].is_some() && p.topo[c].is_some()).map(|c| (c % p.nx, c / p.nx)).collect();
    let (j0, j1) = (ada.iter().map(|q| q.1).min()?, ada.iter().map(|q| q.1).max()?);
    let j = j0 + ((j1 - j0) as f64 * fy) as usize;
    let bar: Vec<usize> = ada.iter().filter(|q| q.1 == j).map(|q| q.0).collect();
    let (i0, i1) = (*bar.iter().min()?, *bar.iter().max()?);
    let i = i0 + ((i1 - i0) as f64 * fx) as usize;
    let q = (j * (p.nx + 1) + i) * 2;
    a.layar3(p.nodes[q], p.nodes[q + 1], p.topo[j * p.nx + i].unwrap_or(p.pusat()[2]))
}
