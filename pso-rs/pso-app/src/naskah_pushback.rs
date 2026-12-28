//! Naskah demo langsung & video **Pushback pit**: topografi + pit eksisting + bor + vein → parameter → wilayah pushback didigitasi tangan
//! satu per satu dengan aturan yang sama → peringkat → penampang → kepekaan → ekspor Surpac. Setiap angka di kartu dibaca dari hasil
//! hitungan saat itu. Isinya digerakkan **skenario** (JSON): yang tertanam FIKTIF (`tools/buat_data_demo.py`); saat merekam, skenario lain
//! dapat dipakai dari luar repo lewat `PSO_SKENARIO=<folder berisi skenario.json + berkasnya>` (data perusahaan tidak pernah di-commit).
use crate::naskah::{teks, Naskah, Op, Sasaran};
use crate::*;
use eframe::egui::{Key, PointerButton, Pos2};
use pso_core::sesi::fmt_id;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::io::Read;

/// Bantuan → Demo langsung: (naskah, [Indonesia, English])
pub const PAMER: [(&str, [&str; 2]); 1] = [("pushback", ["Pushback pit", "Pit pushback"])];
const DATA: &[u8] = include_bytes!("../../data/demo/pushback.json.gz");

/// [English, Indonesia]
type Dwi2 = [String; 2];
#[derive(Clone, Deserialize)]
pub struct Wilayah { pub nama: Dwi2, pub p: Vec<[f64; 2]>, /** pusat pandangan (E, N, RL) */ pub pusat: [f64; 3], /** yaw awal & akhir */ pub yaw: [f64; 2], pub jarak: f64 }
#[derive(Clone, Deserialize)]
pub struct Bor2 { pub set: String, pub collar: String, pub survey: String, pub assay: String }
#[derive(Clone, Deserialize)]
pub struct Skenario {
    pub judul: Dwi2, pub sub: Dwi2,
    /// kalimat kartu pertama tentang asal data, dan penutup
    pub asal: Dwi2, pub tutup: Dwi2,
    /// "GC" / "EXP": menu bor & wireframe yang dipakai
    pub set: String,
    pub topo: Vec<String>, pub pit: Vec<String>, pub collar: String, pub survey: String, pub assay: String, pub wf: Vec<String>,
    #[serde(default)] pub koridor: Vec<String>,
    /// set bor kedua (mis. eksplorasi di samping GC)
    #[serde(default)] pub bor2: Option<Bor2>,
    /// lubang bor ditampilkan (false: dipakai estimasi saja)
    pub bor_tampil: bool,
    /// langkah pengisian per bab: ["grup", nama] · ["isi" | "teks" | "pilih", label, nilai]
    pub bor: Vec<Vec<String>>, pub grid: Vec<Vec<String>>, pub ekonomi: Vec<Vec<String>>, pub aturan: Vec<Vec<String>>,
    pub kalimat_grid: Dwi2, pub kalimat_ekonomi: Dwi2, pub kalimat_bor: Dwi2, pub kalimat_vein: Dwi2,
    /// pusat pandangan seluruh pit dan jarak kamera
    pub pusat: [f64; 3], pub jarak: f64,
    /// diurutkan dari yang ditampilkan pertama; yang terakhir dipakai untuk penampang & ekspor
    pub wilayah: Vec<Wilayah>,
}

/// Isi berkas skenario: nama → byte. Folder luar hanya dibaca saat merekam (PSO_REKAM).
fn sumber() -> (Skenario, BTreeMap<String, Vec<u8>>) {
    if let (Ok(d), Ok(_)) = (std::env::var("PSO_SKENARIO"), std::env::var("PSO_REKAM")) {
        let d = PathBuf::from(d);
        let b: BTreeMap<String, Vec<u8>> = std::fs::read_dir(&d).expect("folder skenario").flatten().filter_map(|e| Some((e.file_name().to_string_lossy().into_owned(), std::fs::read(e.path()).ok()?))).collect();
        return (serde_json::from_slice(&b["skenario.json"]).expect("skenario.json"), b);
    }
    let mut t = String::new();
    flate2::read::GzDecoder::new(DATA).read_to_string(&mut t).expect("data demo");
    let b: BTreeMap<String, String> = serde_json::from_str(&t).expect("data demo");
    (serde_json::from_str(&b["skenario.json"]).expect("skenario demo"), b.into_iter().map(|(k, v)| (k, v.into_bytes())).collect())
}
#[cfg(test)]
pub fn skenario_uji() -> (Skenario, BTreeMap<String, Vec<u8>>) { sumber() }

/// ringkasan satu pushback, disimpan untuk kartu perbandingan
#[derive(Clone, Copy, Default)]
pub struct Ringkas { pub rl: f64, pub tot: f64, pub ore: f64, pub au: f64, pub sr: f64, pub nilai: f64, pub luas: f64 }

type Dwi = (&'static str, &'static str);
fn dw(a: &App, t: &Dwi2) -> String { a.dwi(&t[1], &t[0]) }
/// kartu dwibahasa: (bab, judul, kalimat), masing-masing (English, Indonesia)
fn k(b: Dwi, j: Dwi, c: Dwi) -> Op { kh(b, j, move |a| a.dwi(c.1, c.0)) }
/// kartu yang kalimatnya memakai angka hasil saat itu
fn kh(b: Dwi, j: Dwi, f: impl Fn(&App) -> String + 'static) -> Op {
    Op::Rakit(Box::new(move |a| vec![Op::Kartu(a.dwi(b.1, b.0), a.dwi(j.1, j.0), f(a))]))
}
fn klik(s: &str) -> Op { Op::Klik(teks(s)) }
fn klik_di(s: &str, a: f32, b: f32) -> Op { Op::Klik(Sasaran::Di(s.into(), a, b)) }
/// klik widget tepat di bawah label panel properti (tombol "Pilih berkas…", isian, pilihan)
fn bawah(s: &str) -> Op { Op::Klik(Sasaran::Bawah(s.into())) }
fn menu(m: &str, l: &[&str]) -> Vec<Op> {
    let mut v = vec![klik_di(m, 0.0, 0.45), Op::Diam(160.0)];
    for s in l { v.push(klik(s)); v.push(Op::Diam(120.0)); }
    v
}
/// isian angka di bawah label panel properti: klik, ketik, Enter
fn isi(label: &str, v: &str) -> Vec<Op> { vec![bawah(label), Op::Ketik(v.into()), Op::Tombol(Key::Enter)] }
fn pilih(label: &str, v: &str) -> Vec<Op> { vec![bawah(label), Op::Diam(160.0), klik_di(v, 0.6, 1.0), Op::Diam(160.0)] }
fn langkah(l: &[Vec<String>]) -> Vec<Op> {
    l.iter().flat_map(|q| match q[0].as_str() {
        "grup" => vec![klik_di(&q[1], 0.0, 0.25), Op::Diam(120.0)],
        "pilih" => pilih(&q[1], &q[2]),
        "teks" => vec![bawah(&q[1]), Op::Ctrl(Key::A), Op::Ketik(q[2].clone()), Op::Tombol(Key::Enter)],
        _ => isi(&q[1], &q[2]),
    }).collect()
}
fn jalan(f: impl FnOnce(&mut App) + 'static) -> Op { Op::Jalan(Box::new(f)) }
fn tunggu_hasil() -> Vec<Op> { vec![Op::Diam(400.0), Op::Tunggu(Box::new(|a| !a.sibuk()), 1_800_000.0)] }
/// kamera 3D: pusat dunia (E, N, RL), yaw & pitch (rad), jarak (1 = model memenuhi layar)
fn kam(p: [f64; 3], yaw: f64, pitch: f64, jarak: f64, ms: f64) -> Op {
    Op::Kamera(Box::new(move |a| { let t = a.s.model.as_ref().or(a.prat.1.as_ref()).map_or([0.0; 3], |m| [p[0] - m.x0 - m.nx as f64 * m.dx / 2.0, p[1] - m.y0 - m.ny as f64 * m.dy / 2.0, p[2] - m.z0 - m.nz as f64 * m.dz / 2.0]); Kam3 { yaw, pitch, jarak, t } }), ms)
}
/// klik satu titik dunia di peta denah
fn klik_peta(q: [f64; 2]) -> Op {
    Op::Klik(Sasaran::Hitung(Box::new(move |a| { let (r, [cx, cy, sc]) = a.peta_layar?; let c = r.center(); Some(Pos2::new(c.x + ((q[0] - cx) * sc) as f32, c.y - ((q[1] - cy) * sc) as f32)) })))
}
fn poligon(p: &[[f64; 2]]) -> Vec<Op> {
    let mut v = vec![klik("Poligon"), Op::Diam(200.0)];
    v.extend(p.iter().map(|q| klik_peta(*q)));
    v.extend([Op::Tombol(Key::Enter), Op::Periksa("wilayah poligon terbentuk", |a| a.s.wilayah.is_some() && a.digit.is_none())]);
    v
}
impl App {
    fn model_ada(&self) -> bool { self.s.model.is_some() || self.prat.1.is_some() }
    fn ringkas(&self) -> Ringkas {
        let Some(h) = &self.s.hasil else { return Ringkas::default() };
        let Some(s) = h.k.shell.get(self.s.shell_pilih.max(0) as usize) else { return Ringkas::default() };
        let luas = s.rl.and_then(|r| h.k.kandidat.iter().filter(|k| k.rl == r).map(|k| k.sel).max()).unwrap_or(0) as f64 * self.s.f("dx") * self.s.f("dy");
        Ringkas { rl: s.rl.unwrap_or(f64::NAN), tot: s.st.tot / 1e3, ore: s.st.ore / 1e3, au: s.st.kadar, sr: s.st.sr, nilai: s.st.nilai / 1e6, luas }
    }
    /// Pushback sah menurut aturan yang diketik: lantai cukup lebar, SR di bawah batas, bernilai, dan tidak menggali di luar wilayah pada lantai.
    fn pushback_sah(&self) -> bool {
        let r = self.ringkas();
        r.ore > 0.0 && r.nilai > 0.0 && r.sr < self.s.f("srMaks") && r.luas >= self.s.f("lebarLantai").powi(2) * 0.8
    }

    /// Bantuan → Demo langsung: proyek pengguna disisihkan utuh dan kembali sesudahnya.
    pub fn mulai_pamer(&mut self, ctx: &egui::Context, v: &str) {
        if self.sibuk() || self.naskah.is_some() { self.s.set_status("Tunggu optimasi yang sedang berjalan selesai sebelum memulai demo.", Jenis::Galat); return; }
        if self.demo.is_some() { self.demo_selesai(); }
        let mut baru = App::baru();
        (baru.bhs, baru.jam) = (self.bhs, self.jam);
        let mut lama = std::mem::replace(self, baru);
        self.lis = lama.lis.take();
        self.lama = Some(Box::new(lama));
        let ingat = ctx.data_mut(std::mem::take);
        ctx.memory_mut(|m| m.reset_areas());
        self.siapkan_pamer(ctx, v);
        if let Some(n) = &mut self.naskah { (n.langsung, n.laju, n.ingat) = (true, 2.0, Some(ingat)); }
    }
    pub fn siapkan_pamer(&mut self, ctx: &egui::Context, v: &str) {
        if !PAMER.iter().any(|p| p.0 == v) { return; }
        self.atur_tema(ctx, Tema::Gelap);
        self.latar = Latar::Tema;
        let (sk, b) = sumber();
        let mut n = Naskah::baru(naskah(&sk, b));
        n.kartu_min = 6_500.0;
        self.naskah = Some(n);
    }
    pub fn pamer_selesai(&mut self, ctx: &egui::Context) {
        let (jam, lis) = (self.jam, self.lis.take());
        if let Some(l) = self.lama.take() { *self = *l; }
        (self.jam, self.lis) = (jam, lis);
        self.atur_tema(ctx, self.tema);
        ctx.memory_mut(|m| m.reset_areas());
        ctx.set_cursor_icon(egui::CursorIcon::Default);
    }
    /// Berkas skenario yang "dipilih" setiap kali tombol impor diklik, berurutan.
    fn antre_berkas(&mut self, sk: &Skenario, b: &BTreeMap<String, Vec<u8>>) {
        let satu = |n: &String| vec![n.clone()];
        let mut l = vec![sk.topo.clone(), sk.pit.clone(), satu(&sk.collar), satu(&sk.survey), satu(&sk.assay)];
        if let Some(q) = &sk.bor2 { l.extend([&q.collar, &q.survey, &q.assay].map(satu)); }
        l.push(sk.wf.clone());
        if !sk.koridor.is_empty() { l.push(sk.koridor.clone()); }
        self.berkas_demo = l.iter().map(|l| l.iter().map(|n| (n.clone(), b.get(n).unwrap_or_else(|| panic!("berkas skenario tidak ada: {n}")).clone())).collect()).collect();
    }
}

fn naskah(sk: &Skenario, b: BTreeMap<String, Vec<u8>>) -> Vec<Op> {
    let (s0, s1) = (sk.clone(), sk.clone());
    let set = sk.set.clone();
    let (pusat, jarak) = (sk.pusat, sk.jarak);
    let id = |j: &str| format!("{j}{set}");
    let (c, w) = (id("collar"), id("wf"));
    let mut v = vec![
        // pembuka: permukaan sungguhan dari berkas yang sama, sebelum data dimuat di depan penonton
        jalan(move |a| {
            for (k, v) in [("modeTopo", "dtm"), ("modePit", "dtm")] { a.s.nilai.insert(k.into(), v.into()); }
            for (id, l) in [("dtmTopo", &s0.topo), ("dtmPit", &s0.pit)] { let _ = a.s.set_berkas(id, l.iter().map(|n| (n.clone(), b[n].clone())).collect()); }
            (a.vp, a.presentasi, a.l3_sampel) = (Vp::D3, true, s0.bor_tampil);
            a.antre_berkas(&s0, &b);
        }),
        Op::Diam(50.0),
        kam(pusat, -1.1, 0.5, jarak * 0.8, 50.0),
        Op::TungguKamera,
        kam(pusat, -0.45, 0.72, jarak * 0.66, 9_500.0),
        Op::Rakit(Box::new(move |a| vec![Op::Judul(dw(a, &s1.judul), dw(a, &s1.sub), 9_000.0)])),
        jalan(|a| { a.presentasi = false; a.baru_proyek(); a.prat = (0, None); }),
    ];
    let asal = sk.asal.clone();
    // ------------------------------------------------------------ data
    v.push(kh(("1 · DATA", "1 · DATA"), ("Start from the ground", "Mulai dari permukaan tanah"), move |a| dw(a, &asal)));
    v.extend(menu("Data", &["Topografi (.str + .dtm)…"]));
    v.extend([Op::Periksa("topografi tampil sebelum model dibangun", |a| a.prat.1.is_some()), kam(pusat, -0.45, 0.8, jarak * 0.95, 50.0), Op::TungguKamera, kam(pusat, -0.85, 0.6, jarak * 0.85, 9000.0), Op::Diam(700.0)]);
    v.extend(menu("Data", &["Pit eksisting (.str + .dtm)…"]));
    v.push(Op::TungguKamera);
    let kb = sk.kalimat_bor.clone();
    v.push(kh(("1 · DATA", "1 · DATA"), ("Then the drillholes", "Lalu data bor"), move |a| dw(a, &kb)));
    v.extend(menu("Data", &[&format!("Bor {set}"), "Collar (CSV)…"]));
    v.extend([klik("Ya"), Op::Diam(300.0), Op::Rakit(Box::new(move |a| if a.s.berkas.contains_key(&c) { vec![] } else { vec![Op::Periksa("collar termuat", |_| false)] }))]);
    v.extend([bawah(&format!("Bor {set}: survey (CSV)")), Op::Diam(150.0), bawah(&format!("Bor {set}: assay (CSV)")), Op::Diam(150.0)]);
    v.extend(langkah(&sk.bor));
    v.push(Op::Periksa("sampel bor terbaca", |a| a.model_ada() && !a.s.sampel.is_empty()));
    if let Some(b) = &sk.bor2 { for j in ["collar", "survey", "assay"] { v.extend([bawah(&format!("Bor {}: {j} (CSV)", b.set)), Op::Diam(250.0)]); } }
    v.extend([kam(pusat, 0.15, 0.5, jarak * 0.8, 8000.0), Op::TungguKamera]);
    let kv = sk.kalimat_vein.clone();
    v.push(kh(("1 · DATA", "1 · DATA"), ("And the veins", "Dan vein-nya"), move |a| dw(a, &kv)));
    v.extend([bawah(&format!("Wireframe {set} (pasangan .str + .dtm, boleh banyak)")), Op::Diam(500.0), kam(pusat, -0.35, 0.6, jarak * 0.8, 6000.0), Op::Diam(900.0)]);
    if !sk.koridor.is_empty() { v.extend(menu("Data", &["Koridor vein (polyline STR)…"])); v.push(Op::Diam(300.0)); }
    v.push(Op::Rakit(Box::new(move |a| if a.s.berkas.contains_key(&w) && a.berkas_demo.is_empty() { vec![] } else { vec![Op::Periksa("semua berkas termuat", |_| false)] })));
    // ------------------------------------------------------------ parameter
    let kg = sk.kalimat_grid.clone();
    v.push(kh(("2 · BLOCK MODEL", "2 · BLOCK MODEL"), ("Blocks small enough for a vein", "Blok yang cukup kecil untuk vein"), move |a| dw(a, &kg)));
    v.extend(langkah(&sk.grid));
    let ke = sk.kalimat_ekonomi.clone();
    v.push(kh(("3 · ECONOMICS", "3 · EKONOMI"), ("What makes a block worth mining", "Kapan sebuah blok layak ditambang"), move |a| dw(a, &ke)));
    v.extend(langkah(&sk.ekonomi));
    v.push(k(("4 · MINING RULES", "4 · ATURAN TAMBANG"), ("Make it mineable", "Buat bisa ditambang"), ("A new floor at least 25 m wide so the fleet can turn, and a strip ratio below 10 bcm/t. Every RL is tried as the floor.", "Lantai baru selebar minimal 25 m supaya alat bisa bermanuver, dan strip ratio di bawah 10 bcm/t. Setiap RL dicoba sebagai lantai.")));
    v.extend(langkah(&sk.aturan));
    v.push(Op::Periksa("aturan pushback sesuai", |a| a.s.s("mode") == "pushback" && a.s.f("lebarLantai") == 25.0 && a.s.f("srMaks") == 10.0 && a.s.f("harga") == 3000.0 && a.s.f("cutoff") == 0.5 && a.s.f("dx") == 5.0));
    // ------------------------------------------------------------ wilayah satu per satu
    for (i, w) in sk.wilayah.iter().enumerate() {
        let h = char::from(b'A' + i as u8);
        let bab = move |a: &App| a.dwi(&format!("5 · KANDIDAT {h}"), &format!("5 · CANDIDATE {h}"));
        let nm = w.nama.clone();
        v.push(Op::Rakit(Box::new(move |a| vec![Op::Kartu(bab(a), dw(a, &nm), if i == 0 {
            a.dwi("Klik batas wilayahnya di peta. Hanya dinding ini yang boleh mundur; bagian pit lain tetap.", "Click the outline on the map. Only this wall may move; the rest of the pit stays as it is.")
        } else {
            a.dwi("Batas baru, aturan sama: harga, lereng, lebar lantai dan strip ratio tidak berubah, jadi perbandingannya adil.", "New outline, same rules: price, slope, floor width and strip ratio do not change, so the comparison is fair.")
        })])));
        v.extend([klik_di("Peta level", 0.2, 0.8), Op::Diam(300.0)]);
        if i > 0 { v.extend([klik("Hapus wilayah"), Op::Diam(200.0)]); }
        v.extend(poligon(&w.p));
        v.push(klik("▶ Jalankan optimasi"));
        v.extend(tunggu_hasil());
        v.extend([
            Op::Periksa("pushback sah menurut aturan", |a| a.pushback_sah()),
            jalan(|a| { let r = a.ringkas(); a.demo_ringkas.push(r); eprintln!("angka: RL {} · {:.0} kt · ore {:.1} kt @ {:.3} · SR {:.2} · USD {:.3} juta", r.rl, r.tot, r.ore, r.au, r.sr, r.nilai); }),
            klik_di("3D", 0.2, 0.8),
            kam(w.pusat, w.yaw[0], 0.72, w.jarak * 1.2, 50.0),
            Op::TungguKamera,
        ]);
        let nm = w.nama.clone();
        v.push(Op::Rakit(Box::new(move |a| vec![Op::Kartu(bab(a), dw(a, &nm), kalimat(a, a.demo_ringkas[i]))])));
        v.extend([kam(w.pusat, w.yaw[1], 0.6, w.jarak, 10_000.0), Op::TungguKamera]);
    }
    // ------------------------------------------------------------ peringkat
    let nama: Vec<Dwi2> = sk.wilayah.iter().map(|w| w.nama.clone()).collect();
    let akhir = sk.wilayah.last().expect("wilayah").clone();
    let n0 = akhir.pusat[1];
    v.extend([
        kh(("6 · DECIDE", "6 · PUTUSKAN"), ("Which wall first?", "Dinding mana yang didahulukan?"), move |a| {
            let mut u: Vec<(usize, f64)> = a.demo_ringkas.iter().map(|r| r.nilai).enumerate().collect();
            u.sort_by(|x, y| y.1.total_cmp(&x.1));
            let l = u.iter().map(|(i, n)| format!("{} {}", dw(a, &nama[*i]), fmt_id(*n, 1))).collect::<Vec<_>>().join(" · ");
            a.dwi(&format!("Nilai pushback, juta USD: {l}. Aturannya sama untuk semua, jadi peringkatnya setara."), &format!("Pushback value, USD M: {l}. Same rules for all, so the ranking is like for like."))
        }),
        Op::Ke(Sasaran::Di("Kandidat lantai pushback".into(), 0.6, 1.0)),
        Op::Diam(1200.0),
        // ------------------------------------------------------------ periksa (penampang dibuka di dekat pushback)
        jalan(move |a| if let Some(m) = &a.s.model { a.posisi = (((n0 - m.y0) / m.dy) as usize).saturating_sub(m.ny / 12); }),
        k(("7 · CHECK", "7 · PERIKSA"), ("Cut through the new wall", "Potong dinding barunya"), ("Slide the section through the pushback: the outlined dark area is what gets mined, coloured blocks are ore left below.", "Geser penampang melewati pushback: bidang gelap adalah yang digali, blok berwarna adalah ore yang tersisa di bawahnya.")),
        klik_di("Penampang", 0.2, 0.8),
        Op::Rakit(Box::new(move |a| {
            let Some(m) = &a.s.model else { return vec![] };
            let (n, mx) = (a.posisi as f64, a.maks_posisi() as f64);
            let q = (akhir.pusat[1] - m.y0) / m.dy;
            let r = a.vp_rect;
            let x = move |v: f64| r.right() - 245.0 + (100.0 * (v / mx).clamp(0.0, 1.0)) as f32;
            let y = r.top() + 15.0;
            vec![Op::Seret([n, q - 0.07 * mx, q + 0.07 * mx, q].iter().map(|v| Pos2::new(x(*v), y)).collect(), 26.0, PointerButton::Primary)]
        })),
        Op::Periksa("penampang memotong shell", |a| { let (Some(m), Some(h)) = (&a.s.model, &a.s.hasil) else { return false }; let s = &h.k.shell[a.s.shell_pilih.max(0) as usize]; (0..s.mask.len()).any(|q| s.mask[q] != 0 && q % (m.nx * m.ny) / m.nx == a.posisi) }),
        Op::Diam(900.0),
        k(("7 · CHECK", "7 · PERIKSA"), ("What could break it?", "Apa yang bisa menggagalkannya?"), ("Each bar shows how a ±20% change moves the NPV. The longest bar is the assumption to test first.", "Setiap batang menunjukkan pengaruh perubahan ±20% terhadap NPV. Batang terpanjang adalah asumsi yang harus diuji lebih dulu.")),
        klik_di("Sensitivitas NPV", 0.2, 0.8),
        Op::Diam(2500.0),
        // ------------------------------------------------------------ ekspor
        k(("8 · HAND OVER", "8 · SERAHKAN"), ("Ready for Surpac", "Siap untuk Surpac"), ("The shell goes out as STR + DTM. It is a conceptual optimization result, not an Ore Reserve: benches, berms and ramps come next.", "Shell keluar sebagai STR + DTM. Ini hasil optimasi konseptual, bukan Cadangan Bijih: bench, berm dan ramp dikerjakan berikutnya.")),
        klik_di("3D", 0.2, 0.8),
    ]);
    v.extend(menu("Berkas", &["Ekspor", "Permukaan shell (STR + DTM Surpac)"]));
    let tutup = sk.tutup.clone();
    v.extend([
        Op::Periksa("ekspor STR + DTM disiapkan", |a| a.s.status.0.contains(".str") && a.s.status.0.contains(".dtm")),
        kam(pusat, -0.75, 0.6, jarak * 0.8, 10_000.0),
        Op::Diam(2500.0),
        Op::Rakit(Box::new(move |a| vec![Op::Judul("Pit Shell Optimization".into(), dw(a, &tutup), 7_000.0)])),
    ]);
    v
}

fn kalimat(a: &App, r: Ringkas) -> String {
    let (rl, tot, ore, au, sr, n) = (fmt_id(r.rl, 0), fmt_id(r.tot, 0), fmt_id(r.ore, 0), fmt_id(r.au, 2), fmt_id(r.sr, 1), fmt_id(r.nilai, 1));
    a.dwi(&format!("Lantai terbaik RL {rl}: {ore} kt ore @ {au} g/t Au dari total {tot} kt, SR {sr} bcm/t, nilai USD {n} juta."),
        &format!("Best floor RL {rl}: {ore} kt of ore at {au} g/t Au out of {tot} kt, SR {sr} bcm/t, worth USD {n} M."))
}
