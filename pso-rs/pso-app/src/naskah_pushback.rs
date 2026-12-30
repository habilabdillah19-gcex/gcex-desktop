//! Naskah demo langsung & video **Pushback pit**, menekankan UI/UX langkah demi langkah: nama proyek → grid → impor permukaan, bor dan
//! wireframe lewat menu + popup pilih berkas (`dialog_demo.rs`) → estimasi, ekonomi, lereng, jadwal → shell bersarang seluruh area →
//! wilayah pushback didigitasi tangan → peringkat → lapisan 3D → penampang → kepekaan → popup ekspor Surpac → simpan proyek. Setiap angka di kartu dibaca dari hasil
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
    /// nama proyek yang diketik, dan nama folder proyek di popup pilih berkas
    pub nama_proyek: Dwi2, pub folder: String,
    /// "GC" / "EXP": menu bor & wireframe yang dipakai
    pub set: String,
    pub topo: Vec<String>, pub pit: Vec<String>, pub collar: String, pub survey: String, pub assay: String, pub wf: Vec<String>,
    #[serde(default)] pub koridor: Vec<String>,
    /// set bor kedua (mis. eksplorasi di samping GC)
    #[serde(default)] pub bor2: Option<Bor2>,
    /// wireframe set kedua
    #[serde(default)] pub wf2: Vec<String>,
    /// lubang bor ditampilkan (false: dipakai estimasi saja)
    pub bor_tampil: bool,
    /// langkah pengisian per bab: ["grup", nama] · ["isi" | "teks" | "pilih", label, nilai]
    pub bor: Vec<Vec<String>>, pub grid: Vec<Vec<String>>, pub estimasi: Vec<Vec<String>>, pub ekonomi: Vec<Vec<String>>, pub lereng: Vec<Vec<String>>, pub penuh: Vec<Vec<String>>, pub aturan: Vec<Vec<String>>,
    pub kalimat_estimasi: Dwi2, #[serde(default)] pub kalimat_bor2: Dwi2, #[serde(default)] pub kalimat_vein2: Dwi2, pub kalimat_grid: Dwi2, pub kalimat_ekonomi: Dwi2, pub kalimat_bor: Dwi2, pub kalimat_vein: Dwi2,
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
    for (i, s) in l.iter().enumerate() {
        v.push(Op::Ke(if i > 0 { Sasaran::Sebaris((*s).into()) } else { Sasaran::Setinggi((*s).into()) }));
        v.extend([klik(s), Op::Diam(120.0)]);
    }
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
    /// Isi disk latihan untuk popup pilih berkas: folder\\berkas → byte.
    pub fn isi_disk(&mut self, sk: &Skenario, b: &BTreeMap<String, Vec<u8>>) {
        let set2 = sk.bor2.as_ref().map_or("", |q| q.set.as_str());
        let mut l: Vec<(String, &String)> = vec![];
        for (id, v) in [("dtmTopo".to_string(), &sk.topo), ("dtmPit".into(), &sk.pit), ("strKoridor".into(), &sk.koridor), (format!("wf{}", sk.set), &sk.wf), (format!("wf{set2}"), &sk.wf2)] { l.extend(v.iter().map(|n| (id.clone(), n))); }
        for n in [&sk.collar, &sk.survey, &sk.assay].into_iter().chain(sk.bor2.iter().flat_map(|q| [&q.collar, &q.survey, &q.assay])) { l.push(("bor".into(), n)); }
        self.folder_demo = sk.folder.clone();
        self.disk_demo = l.into_iter().map(|(id, n)| (format!("{}\\{n}", dialog_demo::folder_berkas(&id)), b.get(n).unwrap_or_else(|| panic!("berkas skenario tidak ada: {n}")).clone())).collect();
    }
}

/// Popup pilih berkas: klik berkas pertama (banyak berkas: lalu Ctrl+A), klik Buka, dan pastikan berkasnya benar termuat.
fn popup(id: String, l: &[String]) -> Vec<Op> {
    let n = l[0].clone();
    let mut v = vec![Op::Periksa("popup pilih berkas terbuka", |a| a.dialog_demo.is_some()), Op::Diam(260.0), baris_popup(n)];
    if l.len() > 1 { v.extend([Op::Ctrl(Key::A), Op::Diam(260.0)]); }
    let k = l.len();
    v.extend([oke_popup(), Op::Diam(260.0), Op::Rakit(Box::new(move |a| if a.dialog_demo.is_none() && a.s.berkas.get(&id).is_some_and(|b| b.files.len() == k) { vec![] } else { vec![Op::Periksa("berkas dari popup termuat", |_| false)] }))]);
    v
}
fn baris_popup(n: String) -> Op {
    Op::Klik(Sasaran::Hitung(Box::new(move |a| { let d = a.dialog_demo.as_ref()?; let r = d.baris.get(d.isi.iter().position(|q| q.0 == n)?)?; Some(Pos2::new(r.left() + 96.0, r.center().y)) })))
}
fn oke_popup() -> Op { Op::Klik(Sasaran::Hitung(Box::new(|a| a.dialog_demo.as_ref().map(|d| d.oke.center())))) }
/// menu Data ▸ … lalu popup
fn impor(m: &[&str], id: &str, l: &[String]) -> Vec<Op> { let mut v = menu("Data", m); v.extend(popup(id.into(), l)); v }
/// tombol "Pilih berkas…" di panel properti lalu popup
fn impor_panel(label: &str, id: &str, l: &[String]) -> Vec<Op> { let mut v = vec![bawah(label), Op::Diam(160.0)]; v.extend(popup(id.into(), l)); v }

fn naskah(sk: &Skenario, b: BTreeMap<String, Vec<u8>>) -> Vec<Op> {
    let (s0, s1) = (sk.clone(), sk.clone());
    let set = sk.set.clone();
    let (pusat, jarak) = (sk.pusat, sk.jarak);
    let satu = |n: &String| vec![n.clone()];
    let mut v = vec![
        // pembuka: permukaan sungguhan dari berkas yang sama, sebelum data dimuat di depan penonton
        jalan(move |a| {
            for (k, v) in [("modeTopo", "dtm"), ("modePit", "dtm")] { a.s.nilai.insert(k.into(), v.into()); }
            for (id, l) in [("dtmTopo", &s0.topo), ("dtmPit", &s0.pit)] { let _ = a.s.set_berkas(id, l.iter().map(|n| (n.clone(), b[n].clone())).collect()); }
            (a.vp, a.presentasi, a.l3_sampel) = (Vp::D3, true, s0.bor_tampil);
            a.isi_disk(&s0, &b);
        }),
        Op::Diam(50.0),
        kam(pusat, -1.1, 0.5, jarak * 0.8, 50.0),
        Op::TungguKamera,
        kam(pusat, -0.45, 0.72, jarak * 0.66, 9_500.0),
        Op::Rakit(Box::new(move |a| vec![Op::Judul(dw(a, &s1.judul), dw(a, &s1.sub), 9_000.0)])),
        jalan(|a| { a.presentasi = false; a.vp = Vp::Bagi; a.baru_proyek(); a.prat = (0, None); }),
    ];
    // ------------------------------------------------------------ proyek
    v.push(k(("1 · PROJECT", "1 · PROYEK"), ("Name the project", "Beri nama proyek"), ("The name becomes the window title, the top of the project tree and the .owproj file name.", "Nama ini menjadi judul jendela, puncak project tree, dan nama berkas .owproj.")));
    v.extend(menu("Berkas", &["Properti proyek…"]));
    let np = sk.nama_proyek.clone();
    v.push(Op::Rakit(Box::new(move |a| { let n = dw(a, &np); vec![bawah("Nama proyek"), Op::Ctrl(Key::A), Op::Ketik(n), Op::Tombol(Key::Enter), Op::Diam(500.0)] })));
    v.push(Op::Periksa("nama proyek terketik", |a| a.s.nama_proyek().contains('·')));
    // ------------------------------------------------------------ grid
    let kg = sk.kalimat_grid.clone();
    v.push(kh(("2 · BLOCK MODEL", "2 · BLOCK MODEL"), ("Set up the grid", "Atur grid"), move |a| dw(a, &kg)));
    v.extend(langkah(&sk.grid));
    // ------------------------------------------------------------ permukaan
    let asal = sk.asal.clone();
    v.push(kh(("3 · SURFACES", "3 · PERMUKAAN"), ("Topography and pit", "Topografi dan pit"), move |a| dw(a, &asal)));
    v.push(klik_di("3D", 0.2, 0.8));
    v.extend(impor(&["Topografi (.str + .dtm)…"], "dtmTopo", &sk.topo));
    v.extend([Op::Periksa("topografi tampil sebelum model dibangun", |a| a.prat.1.is_some()), kam(pusat, -0.45, 0.8, jarak * 0.95, 50.0), Op::TungguKamera, kam(pusat, -0.8, 0.62, jarak * 0.88, 9000.0), Op::Diam(500.0)]);
    v.extend(impor(&["Pit eksisting (.str + .dtm)…"], "dtmPit", &sk.pit));
    v.extend([kam(pusat, -0.7, 0.62, jarak * 0.8, 8000.0), Op::Diam(900.0)]);
    // ------------------------------------------------------------ bor
    let kb = sk.kalimat_bor.clone();
    v.push(kh(("4 · DRILLHOLES", "4 · LUBANG BOR"), ("Collar, survey, assay", "Collar, survey, assay"), move |a| dw(a, &kb)));
    for (m, j, n) in [("Collar (CSV)…", "collar", &sk.collar), ("Survey (CSV)…", "survey", &sk.survey), ("Assay (CSV)…", "assay", &sk.assay)] { v.extend(impor(&[&format!("Bor {set}"), m], &format!("{j}{set}"), &satu(n))); }
    v.extend(langkah(&sk.bor));
    v.extend([Op::Periksa("sampel bor terbaca", |a| a.model_ada() && !a.s.sampel.is_empty()), kam(pusat, 0.1, 0.5, jarak * 0.85, 9000.0), Op::Diam(900.0)]);
    if let Some(q) = &sk.bor2 {
        let kb = sk.kalimat_bor2.clone();
        v.push(kh(("4 · DRILLHOLES", "4 · LUBANG BOR"), ("Add exploration", "Tambah eksplorasi"), move |a| dw(a, &kb)));
        v.extend(impor(&[&format!("Bor {}", q.set), "Collar (CSV)…"], &format!("collar{}", q.set), &satu(&q.collar)));
        for (j, n) in [("survey", &q.survey), ("assay", &q.assay)] { v.extend(impor_panel(&format!("Bor {}: {j} (CSV)", q.set), &format!("{j}{}", q.set), &satu(n))); }
        v.extend([kam(pusat, -0.7, 0.6, jarak * 1.0, 8000.0), Op::Diam(900.0)]);
    }
    // ------------------------------------------------------------ wireframe
    let kv = sk.kalimat_vein.clone();
    v.push(kh(("5 · WIREFRAMES", "5 · WIREFRAME"), ("Load the vein solids", "Muat solid vein"), move |a| dw(a, &kv)));
    v.extend(impor(&["Wireframe", &format!("Wireframe {set} (.str + .dtm)…")], &format!("wf{set}"), &sk.wf));
    v.extend([kam(pusat, -0.3, 0.55, jarak * 0.8, 7000.0), Op::Diam(700.0)]);
    if let (Some(q), false) = (&sk.bor2, sk.wf2.is_empty()) {
        let kv = sk.kalimat_vein2.clone();
        v.push(kh(("5 · WIREFRAMES", "5 · WIREFRAME"), ("Exploration lodes too", "Lode eksplorasi juga"), move |a| dw(a, &kv)));
        v.extend(impor(&["Wireframe", &format!("Wireframe {} (.str + .dtm)…", q.set)], &format!("wf{}", q.set), &sk.wf2));
        v.extend([kam(pusat, 0.35, 0.5, jarak * 0.8, 8000.0), Op::Diam(900.0)]);
    }
    if !sk.koridor.is_empty() { v.extend(impor(&["Koridor vein (polyline STR)…"], "strKoridor", &sk.koridor)); v.push(Op::Diam(300.0)); }
    // ------------------------------------------------------------ parameter
    let kt = sk.kalimat_estimasi.clone();
    v.push(kh(("6 · ESTIMATION", "6 · ESTIMASI"), ("How grades are filled in", "Cara kadar diisi"), move |a| dw(a, &kt)));
    v.extend(langkah(&sk.estimasi));
    let ke = sk.kalimat_ekonomi.clone();
    v.push(kh(("7 · ECONOMICS", "7 · EKONOMI"), ("What makes a block worth mining", "Kapan sebuah blok layak ditambang"), move |a| dw(a, &ke)));
    v.extend(langkah(&sk.ekonomi));
    v.push(k(("8 · SLOPES & SCHEDULE", "8 · LERENG & JADWAL"), ("Walls and capacity", "Dinding dan kapasitas"), ("The overall slope angle limits how steep a wall can be. Capacity and discount rate turn tonnes into NPV.", "Sudut lereng keseluruhan membatasi kecuraman dinding. Kapasitas dan tingkat diskonto mengubah tonase menjadi NPV.")));
    v.extend(langkah(&sk.lereng));
    // ------------------------------------------------------------ shell bersarang seluruh area
    v.push(k(("9 · NESTED SHELLS", "9 · SHELL BERSARANG"), ("First, the whole area", "Pertama, seluruh area"), ("One run, several revenue factors: from a low metal price to a high one. The first shells show where value starts.", "Satu kali hitung, beberapa revenue factor: dari harga logam rendah ke tinggi. Shell pertama menunjukkan di mana nilai dimulai.")));
    v.extend(langkah(&sk.penuh));
    v.push(klik("▶ Jalankan optimasi"));
    v.extend(tunggu_hasil());
    v.extend([
        Op::Periksa("shell bersarang selesai", |a| a.s.hasil.as_ref().is_some_and(|h| h.k.shell.len() >= 3)),
        klik_di("Peta level", 0.2, 0.8),
        k(("9 · NESTED SHELLS", "9 · SHELL BERSARANG"), ("Click a shell, see it on the map", "Klik shell, lihat di peta"), ("Tonnes, grade, strip ratio and value for every shell are in the table. The map follows the row you pick.", "Tonase, kadar, strip ratio dan nilai setiap shell ada di tabel. Peta mengikuti baris yang dipilih.")),
        Op::Rakit(Box::new(|a| {
            let l: Vec<String> = a.s.hasil.as_ref().map(|h| h.k.shell.iter().map(|s| s.label.clone()).collect()).unwrap_or_default();
            let n = l.len();
            let mut p = vec![0, n / 3, 2 * n / 3, n - 1]; p.dedup();
            p.into_iter().flat_map(|i| [klik_di(&l[i], 0.72, 1.0), Op::Diam(650.0)]).collect()
        })),
        klik_di("Grafik shell", 0.2, 0.8),
        Op::Diam(1500.0),
        klik_di("Log", 0.2, 0.8),
        Op::Diam(1100.0),
    ]);
    // ------------------------------------------------------------ aturan pushback
    v.push(k(("10 · PUSHBACK RULES", "10 · ATURAN PUSHBACK"), ("Make it mineable", "Buat bisa ditambang"), ("A new floor at least 25 m wide so the fleet can turn, and a strip ratio below 10 bcm/t. Every RL is tried as the floor.", "Lantai baru selebar minimal 25 m supaya alat bisa bermanuver, dan strip ratio di bawah 10 bcm/t. Setiap RL dicoba sebagai lantai.")));
    v.push(klik_di("Peta level", 0.2, 0.8));
    v.extend(langkah(&sk.aturan));
    v.push(Op::Periksa("aturan pushback sesuai", |a| a.s.s("mode") == "pushback" && a.s.f("lebarLantai") == 25.0 && a.s.f("srMaks") == 10.0 && a.s.f("harga") == 3000.0 && a.s.f("cutoff") == 0.5 && a.s.f("dx") == 5.0));
    // ------------------------------------------------------------ wilayah satu per satu
    for (i, w) in sk.wilayah.iter().enumerate() {
        let h = char::from(b'A' + i as u8);
        let bab = move |a: &App| a.dwi(&format!("11 · KANDIDAT {h}"), &format!("11 · CANDIDATE {h}"));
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
        kh(("12 · DECIDE", "12 · PUTUSKAN"), ("Which wall first?", "Dinding mana yang didahulukan?"), move |a| {
            let mut u: Vec<(usize, f64)> = a.demo_ringkas.iter().map(|r| r.nilai).enumerate().collect();
            u.sort_by(|x, y| y.1.total_cmp(&x.1));
            let l = u.iter().map(|(i, n)| format!("{} {}", dw(a, &nama[*i]), fmt_id(*n, 1))).collect::<Vec<_>>().join(" · ");
            a.dwi(&format!("Nilai pushback, juta USD: {l}. Aturannya sama untuk semua, jadi peringkatnya setara."), &format!("Pushback value, USD M: {l}. Same rules for all, so the ranking is like for like."))
        }),
        Op::Ke(Sasaran::Di("Kandidat lantai pushback".into(), 0.6, 1.0)),
        Op::Diam(1200.0),
        // ------------------------------------------------------------ lapisan 3D
        k(("13 · 3D VIEW", "13 · TAMPILAN 3D"), ("Peel back the layers", "Buka lapisannya"), ("Switch the ground off to see the ore blocks inside the shell, the veins and the holes behind the result.", "Matikan permukaan untuk melihat blok ore di dalam shell, vein, dan lubang bor di balik hasilnya.")),
        klik_di("Topo", 0.2, 0.95),
        klik_di("Pit", 0.2, 0.95),
        kam(akhir.pusat, akhir.yaw[0] - 0.4, 0.45, akhir.jarak * 0.9, 9000.0),
        Op::Diam(1500.0),
        Op::Rakit(Box::new(|a| vec![klik_di(&a.dwi("Bor", "Drillholes"), 0.2, 0.95)])),
        klik_di("Blok: shell", 0.2, 0.95),
        Op::Diam(200.0),
        klik_di("Blok: semua", 0.2, 0.95),
        Op::Periksa("lapisan 3D berganti", |a| !a.l3_topo && !a.l3_pit && !a.l3_sampel && a.blok3 == Blok3::Semua),
        Op::TungguKamera,
        jalan(|a| { (a.l3_topo, a.l3_pit, a.l3_sampel, a.blok3) = (true, true, true, Blok3::Shell); }),
        // ------------------------------------------------------------ periksa (penampang dibuka di dekat pushback)
        jalan(move |a| if let Some(m) = &a.s.model { a.posisi = (((n0 - m.y0) / m.dy) as usize).saturating_sub(m.ny / 12); }),
        k(("14 · SECTION", "14 · PENAMPANG"), ("Cut through the new wall", "Potong dinding barunya"), ("Slide the section through the pushback: the outlined dark area is what gets mined, coloured blocks are ore left below.", "Geser penampang melewati pushback: bidang gelap adalah yang digali, blok berwarna adalah ore yang tersisa di bawahnya.")),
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
        k(("15 · SENSITIVITY", "15 · KEPEKAAN"), ("What could break it?", "Apa yang bisa menggagalkannya?"), ("Each bar shows how a ±20% change moves the NPV. The longest bar is the assumption to test first.", "Setiap batang menunjukkan pengaruh perubahan ±20% terhadap NPV. Batang terpanjang adalah asumsi yang harus diuji lebih dulu.")),
        klik_di("Sensitivitas NPV", 0.2, 0.8),
        Op::Diam(2500.0),
        // ------------------------------------------------------------ ekspor
        k(("16 · EXPORT", "16 · EKSPOR"), ("Ready for Surpac", "Siap untuk Surpac"), ("The shell goes out as STR + DTM. It is a conceptual optimization result, not an Ore Reserve: benches, berms and ramps come next.", "Shell keluar sebagai STR + DTM. Ini hasil optimasi konseptual, bukan Cadangan Bijih: bench, berm dan ramp dikerjakan berikutnya.")),
        klik_di("3D", 0.2, 0.8),
    ]);
    v.extend(menu("Berkas", &["Ekspor", "Permukaan shell (STR + DTM Surpac)"]));
    v.extend([Op::Periksa("popup ekspor terbuka", |a| a.dialog_demo.is_some()), Op::Diam(300.0), baris_popup("Export".into()), Op::Diam(200.0), oke_popup(), Op::Diam(500.0)]);
    let tutup = sk.tutup.clone();
    v.extend([
        Op::Periksa("ekspor STR + DTM disiapkan", |a| a.s.status.0.contains(".str") && a.s.status.0.contains(".dtm")),
        kam(pusat, -0.75, 0.6, jarak * 0.8, 10_000.0),
        k(("17 · SAVE", "17 · SIMPAN"), ("Keep the whole study", "Simpan seluruh kajian"), ("One .owproj file holds the data, parameters, areas and results, so the study can be reopened and rerun.", "Satu berkas .owproj memuat data, parameter, wilayah dan hasil, sehingga kajian bisa dibuka dan dihitung ulang.")),
        klik_di("Simpan", 0.0, 0.3),
        Op::Periksa("popup simpan proyek terbuka", |a| a.dialog_demo.is_some()),
        Op::Diam(700.0),
        oke_popup(),
        Op::Periksa("proyek siap disimpan", |a| a.dialog_demo.is_none() && a.s.status.0.contains(".owproj")),
        Op::Diam(1800.0),
        Op::Rakit(Box::new(move |a| vec![Op::Judul("Pit Shell Optimization".into(), dw(a, &tutup), 7_000.0)])),
    ]);
    v
}

fn kalimat(a: &App, r: Ringkas) -> String {
    let (rl, tot, ore, au, sr, n) = (fmt_id(r.rl, 0), fmt_id(r.tot, 0), fmt_id(r.ore, 0), fmt_id(r.au, 2), fmt_id(r.sr, 1), fmt_id(r.nilai, 1));
    a.dwi(&format!("Lantai terbaik RL {rl}: {ore} kt ore @ {au} g/t Au dari total {tot} kt, SR {sr} bcm/t, nilai USD {n} juta."),
        &format!("Best floor RL {rl}: {ore} kt of ore at {au} g/t Au out of {tot} kt, SR {sr} bcm/t, worth USD {n} M."))
}
