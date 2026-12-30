//! Flitch aktif dan dig block: data project, hitungan di latar, digitasi, edit bentuk, dan ekspor. Panelnya di `ui_dig.rs`.
use crate::bahasa::tr;
use crate::App;
use crate::kamera::P3;
use crate::render3d::Kotak;
use crate::sesi::{Dialog, kunci};
use crate::tampil::{Alat, versi};
use bm_core::digblock::{self, garis_ganda};
use bm_core::ekspor::{Bahan, Bentuk, Hasil, daftar_flitch};
use bm_core::flitch::{self, Isi, Komposit};
use bm_core::model::Model;
use bm_core::pilih::{Atur, Statistik, rgb};
use bm_core::poligon::luas;
use bm_core::sayatan::{Geom, Mode, Slab};
use bm_core::setelan::Setelan;
use bm_core::spasial::potong_ruas;
use bm_core::strdb::{self, Garis};
use bm_core::tonase::{Butir, Cincin, Hitung, Tonase, fmt};
use bm_core::{ekspor, js, projdb, warna, waktu};
use eframe::egui::{Pos2, Rect};
use serde_json::{Value, json};
use std::collections::{BTreeSet, HashMap};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

const PALET: [&str; 8] = ["#e8590c", "#2f9e44", "#1971c2", "#c2255c", "#7048e8", "#0c8599", "#f08c00", "#5c940d"];
/// pengaturan yang disimpan per komputer (nama sama dengan HTML)
pub const STANDAR: &str = "gcex_bm_kelas_std";

pub fn id_baru() -> String {
    static N: AtomicU64 = AtomicU64::new(0);
    format!("g{}{}", waktu::basis36(waktu::sekarang() as u64), waktu::basis36(N.fetch_add(1, Ordering::Relaxed)))
}

/// Sudut-sudut blok, dicari per petak supaya cepat.
#[derive(Default)]
pub struct Sudut {
    s: f64,
    p: HashMap<(i64, i64), Vec<[f64; 2]>>,
}
impl Sudut {
    fn baru(m: &Model, idx: &[u32]) -> Sudut {
        let mut o = Sudut { s: m.s0.max(0.01) * 2.0, p: HashMap::new() };
        let r = m.rot.as_ref().map_or([[1.0, 0.0], [0.0, 1.0]], |r| [r.ex, r.ey]);
        for &i in idx {
            let i = i as usize;
            let (a, b) = (m.sx[i] as f64 / 2.0, m.sy[i] as f64 / 2.0);
            for (x, y) in [(-a, -b), (a, -b), (a, b), (-a, b)] {
                let q = [m.x[i] + x * r[0][0] + y * r[1][0], m.y[i] + x * r[0][1] + y * r[1][1]];
                let l = o.p.entry(o.kunci(q)).or_default();
                if !l.iter().any(|t| (t[0] - q[0]).abs() < 1e-6 && (t[1] - q[1]).abs() < 1e-6) {
                    l.push(q);
                }
            }
        }
        o
    }
    fn kunci(&self, q: [f64; 2]) -> (i64, i64) {
        ((q[0] / self.s).floor() as i64, (q[1] / self.s).floor() as i64)
    }
    /// Sudut terdekat yang jaraknya kurang dari `tol`
    fn dekat(&self, q: [f64; 2], tol: f64) -> Option<[f64; 2]> {
        if self.p.is_empty() {
            return None;
        }
        let r = ((tol / self.s).ceil() as i64).min(200);
        let (x, y) = self.kunci(q);
        let (mut best, mut o) = (tol, None);
        for a in -r..=r {
            for b in -r..=r {
                for t in self.p.get(&(x + a, y + b)).into_iter().flatten() {
                    let d = (t[0] - q[0]).hypot(t[1] - q[1]);
                    if d < best {
                        (best, o) = (d, Some(*t));
                    }
                }
            }
        }
        o
    }
}

/// Kadar komposit tiap kolom XY, untuk keterangan di bawah kursor.
struct Nilai {
    x0: f64,
    y0: f64,
    s: f64,
    w: usize,
    h: usize,
    tebal: Vec<f32>,
    angka: Option<Vec<f32>>,
    kode: Option<Vec<i32>>,
}

#[derive(Clone, PartialEq)]
struct KunciFlitch {
    model: (u64, u64),
    b: [f64; 2],
    komposit: bool,
    off: [f64; 2],
}
/// Block model di flitch aktif.
pub struct Flitch {
    kunci: KunciFlitch,
    pub periksa: flitch::Periksa,
    /// komposit untuk Penampang 2D; `None` = tidak ada blok, atau model terotasi
    pub gambar: Option<(Arc<Vec<Kotak>>, P3)>,
    pub versi: u64,
    pub stat: Option<Statistik>,
    sudut: Sudut,
    nilai: Option<Nilai>,
}
impl Flitch {
    pub fn untuk(&self, b: [f64; 2]) -> bool {
        self.kunci.b == b
    }
}
/// Tonase semua dig block.
pub struct Rekap {
    kunci: ((u64, u64), u64, [f64; 2]),
    pub b: [f64; 2],
    pub butir: Vec<Butir>,
    /// daftar string yang dihitung; nomor di `Butir` menunjuk ke sini
    pub l: Vec<Garis>,
    pub semua: Vec<([f64; 2], Vec<Butir>)>,
    /// elemen laporan; yang pertama = kadar tonase
    pub elemen: Vec<String>,
    pub utama: Option<String>,
}

/// Yang dihapus oleh satu perintah, beserta dig block otomatis yang menggantikannya.
pub struct Urung {
    hapus: Vec<(usize, Garis)>,
    ganti: Vec<Garis>,
    pub n: usize,
}
impl Urung {
    fn baru(lama: Vec<Garis>, kini: &[Garis], n: usize) -> Self {
        let id = |l: &[Garis]| l.iter().map(|g| g.id.clone()).collect::<BTreeSet<_>>();
        let (a, b) = (id(&lama), id(kini));
        Self { hapus: lama.into_iter().enumerate().filter(|(_, g)| !b.contains(&g.id)).collect(), ganti: kini.iter().filter(|g| !a.contains(&g.id)).cloned().collect(), n }
    }
    /// Pekerjaan sesudah penghapusan tetap ada; pengganti yang sudah diubah pengguna juga.
    fn pasang(self, l: &mut Vec<Garis>) {
        let utuh: BTreeSet<&str> = self.ganti.iter().filter(|g| l.contains(g)).map(|g| g.id.as_str()).collect();
        l.retain(|g| !utuh.contains(g.id.as_str()) && g.induk.as_ref().is_none_or(|p| !utuh.contains(p.as_str())));
        // garis ganda yang sudah dibuat ulang sesudah penghapusan tidak dikembalikan lagi
        let berganda: BTreeSet<String> = l.iter().filter_map(|g| g.induk.clone()).collect();
        for (i, g) in self.hapus.into_iter().filter(|(_, g)| g.induk.as_ref().is_none_or(|p| !berganda.contains(p))) {
            l.insert(i.min(l.len()), g);
        }
    }
}
/// String yang sedang didigit.
pub struct Digit {
    /// dimulai sebagai dig block
    pub db: bool,
    /// dimulai sebagai poligon as-mined
    pub am: bool,
    /// dimulai sebagai poligon Solid Vein periode ini
    pub vein: Option<String>,
    pub titik: Vec<P3>,
    /// titik di sumbu Penampang 2D
    pub t2: Vec<[f64; 2]>,
    pub bidang: Value,
    pub label: String,
    geom: Geom,
    pos: f64,
    /// luas dan tonase selama mendigit
    pub jalan: Option<(f64, Option<Tonase>)>,
}
pub type Lalu = Box<dyn FnOnce(&mut App) + Send>;
#[derive(Default)]
pub struct Edit {
    pub id: String,
    /// poligon as-mined yang disunting; garisnya ada di `Dig::sementara`
    pub am: Option<String>,
    /// poligon Solid Vein yang disunting; garisnya juga di `Dig::sementara`
    pub vein: Option<String>,
    /// titik yang sedang ditarik
    pub k: Option<usize>,
    pub riwayat: Vec<Vec<P3>>,
    pub tempel: Option<[f64; 2]>,
}
impl Edit {
    /// Garisnya bukan string dig block
    fn luar(&self) -> bool {
        self.am.is_some() || self.vein.is_some()
    }
}

pub struct Dig {
    nomor: Option<u64>,
    pub l: Vec<Garis>,
    pub s: Setelan,
    /// flitch diterapkan
    pub nyala: bool,
    pub versi: u64,
    /// tata letak lembar terakhir diubah
    pub versi_tata: u64,
    kotor: bool,
    pub flitch: Option<Arc<Flitch>>,
    pub rekap: Option<Arc<Rekap>>,
    jalan: [bool; 2],
    pub digit: Option<Digit>,
    /// bentuk poligon as-mined selama disunting
    pub sementara: Option<Garis>,
    pub edit: Option<Edit>,
    /// string yang disorot
    pub sorot: String,
    pub popup: Option<Pos2>,
    pub pilih: BTreeSet<String>,
    pub kotak: Option<[Pos2; 2]>,
    pub urung: Option<Urung>,
    /// kunci lama "no|ket" → id baru untuk string dari HTML yang belum punya id
    ganti_kunci: Vec<(String, String)>,
    pub db_kabar: bool,
    pub pesan: String,
    /// tujuan dan hasil terakhir digitasi manual
    pub tujuan: String,
    pub akhir: String,
    /// isian string bebas
    pub no: i64,
    pub ket: String,
    pub snap_titik: bool,
    pub semua_3d: bool,
    pub periksa: Option<ekspor::Periksa>,
    /// versi string dan jam saat diperiksa
    pub saat_periksa: (u64, i64),
    /// tersimpan ke folder; `gcex_proyek.db` diperbarui begitu rekap selesai
    pub db_perlu: bool,
    pub db_akhir: Option<(PathBuf, Vec<Vec<Value>>)>,
    db_galat: String,
    pub nama_preset: String,
    /// RL atas dan RL bawah untuk dig block serentang RL; kosong = flitch aktif dan sampai ore habis
    pub rentang: [Option<f64>; 2],
    /// kemajuan dig block serentang RL yang sedang dihitung
    pub maju: Option<String>,
    ruas: (String, Vec<([P3; 2], [u8; 3], f32)>),
    sudut_bebas: Option<(u64, Sudut)>,
}
impl Default for Dig {
    fn default() -> Self {
        let m = Model::default();
        Dig {
            db_perlu: false,
            db_akhir: None,
            db_galat: String::new(),
            nomor: None,
            l: vec![],
            s: Setelan::dari(&Atur::bawaan(&m), &m),
            nyala: false,
            versi: versi(),
            versi_tata: 0,
            kotor: false,
            flitch: None,
            rekap: None,
            jalan: [false; 2],
            digit: None,
            sementara: None,
            edit: None,
            sorot: String::new(),
            popup: None,
            pilih: BTreeSet::new(),
            kotak: None,
            urung: None,
            ganti_kunci: vec![],
            db_kabar: false,
            pesan: String::new(),
            rentang: [None; 2],
            maju: None,
            tujuan: String::new(),
            akhir: String::new(),
            no: 1,
            ket: String::new(),
            snap_titik: true,
            semua_3d: true,
            periksa: None,
            saat_periksa: (0, 0),
            nama_preset: String::new(),
            ruas: Default::default(),
            sudut_bebas: None,
        }
    }
}
impl Dig {
    pub fn cari(&self, id: &str) -> Option<usize> {
        self.l.iter().position(|g| g.id == id && !id.is_empty())
    }
    pub fn nomor_baru(&self) -> i64 {
        self.l.iter().map(|g| g.no).max().unwrap_or(0).max(0) + 1
    }
    fn beri_id(&mut self) {
        self.l.iter_mut().filter(|g| g.id.is_empty()).for_each(|g| g.id = id_baru());
    }
    pub fn menghitung(&self) -> bool {
        self.jalan.iter().any(|j| *j)
    }
    pub fn bersihkan_macet(&mut self) {
        self.jalan = [false; 2];
    }
}

fn susun_flitch(k: KunciFlitch, m: &Model, u: &Atur, s: &Setelan, zix: Option<&bm_core::pilih::IndeksZ>) -> Flitch {
    let isi = Isi::baru(m, zix, k.b, k.komposit);
    let sudut = Sudut::baru(m, &isi.idx);
    let z = flitch::tengah(k.b);
    let (mut gambar, mut stat, mut nilai) = (None, None, None);
    if let Some(c) = Komposit::baru(m, u, isi) {
        let (petak, st) = c.petak(u);
        let warna: Vec<[u8; 3]> = (0..u.n_kelas(m)).map(|i| u.info(m, i).1).collect();
        let asal = [c.x0 + c.w as f64 * c.s / 2.0 - k.off[0], c.y0 + c.h as f64 * c.s / 2.0 - k.off[1], z];
        let kotak = petak
            .iter()
            .map(|p| {
                let [x, y, w, h] = p.r;
                let q = warna[p.kelas as usize];
                Kotak { pos: [(x + w / 2.0 - k.off[0] - asal[0]) as f32, (y + h / 2.0 - k.off[1] - asal[1]) as f32, 0.0], ukuran: [w as f32, h as f32, (k.b[0] - k.b[1]) as f32], warna: [q[0], q[1], q[2], 255] }
            })
            .collect();
        gambar = Some((Arc::new(kotak), asal));
        stat = Some(st);
        nilai = Some(Nilai { x0: c.x0, y0: c.y0, s: c.s, w: c.w, h: c.h, tebal: c.ct.clone(), angka: c.angka(&u.attr), kode: c.kategori(&u.attr) });
    }
    Flitch { periksa: flitch::periksa(m, u, s, k.b), gambar, versi: versi(), stat, sudut, nilai, kunci: k }
}
/// Kadar per flitch: ton dan kadar gabungan sebuah daftar dig block
pub fn jumlah(b: &[Butir]) -> (f64, f64) {
    let (mut t, mut m, mut w) = (0.0, 0.0, 0.0);
    for q in b.iter().filter_map(|b| b.ton.as_ref()) {
        let bk = q.ton_berkadar();
        t += q.ton;
        w += bk;
        if bk > 0.0 {
            m += q.kadar * bk;
        }
    }
    (t, if w > 0.0 { m / w } else { f64::NAN })
}
pub fn ton_kadar(t: f64, g: f64) -> String {
    if t > 0.0 { format!("{} t @ {}", js::ribuan(t.round() as usize), if g.is_finite() { js::to_fixed(g, 2) } else { "-".into() }) } else { "0 t".into() }
}

impl App {
    // ---------- project ----------
    /// Setelan dan daftar string dibaca dari project; dipanggil sesudah `v.atur` siap.
    pub fn baca_dig(&mut self) {
        let Some(p) = &self.proyek else { return };
        let kosong = Model::default();
        let m = self.v.blok.as_ref().map_or(&kosong, |b| &*b.m);
        let lain = self.v.atur.lain();
        let nyala = lain.get("fl").and_then(Value::as_bool).unwrap_or(false);
        if self.dig.nomor != Some(self.nomor) {
            self.cetak = Default::default();
            self.dig = Dig { nomor: Some(self.nomor), l: strdb::dari_json(p.work.get("dg")), ..Default::default() };
            for g in self.dig.l.iter_mut().filter(|g| g.id.is_empty()) {
                let lama = g.kunci();
                g.id = id_baru();
                self.dig.ganti_kunci.push((lama, g.id.clone()));
            }
            strdb::samakan_elevasi(&mut self.dig.l);
            self.dig.no = self.dig.nomor_baru();
            self.dig.semua_3d = p.work["ui"]["v"]["dgAll"].as_bool().unwrap_or(true);
        }
        self.dig.s = Setelan::dari(&self.v.atur, m);
        self.cetak.tata = bm_core::lembar::Tata::dari(lain.get("lay"));
        self.pindah_kunci();
        self.dig.nyala = nyala && self.v.blok.is_some();
        self.dig.versi = versi();
        self.pasang_flitch();
    }
    /// Daftar string yang berubah ditulis ke `work.dg`.
    pub fn catat_dig(&mut self) {
        let Some(p) = self.proyek.as_mut().filter(|_| std::mem::take(&mut self.dig.kotor)) else { return };
        Arc::make_mut(&mut p.work)["dg"] = strdb::ke_json(&self.dig.l);
    }
    /// Nama khusus dan tanda cetak string tanpa id memakai kunci "no|ket"; dipindah ke id barunya. Id itu ikut simpanan berikutnya.
    fn pindah_kunci(&mut self) {
        if self.dig.ganti_kunci.is_empty() || self.v.blok.is_none() {
            return;
        }
        (self.dig.kotor, self.v.kotor) = (true, true);
        let s = &mut self.dig.s;
        for (lama, id) in &self.dig.ganti_kunci {
            if let Some(v) = s.nama.get(lama).cloned() {
                s.nama.entry(id.clone()).or_insert(v);
            }
            if let Some(v) = s.cetak.get(lama).copied() {
                s.cetak.entry(id.clone()).or_insert(v);
            }
        }
        for (lama, _) in &self.dig.ganti_kunci {
            s.nama.shift_remove(lama);
            s.cetak.shift_remove(lama);
        }
        self.dig.s.catat(&mut self.v.atur);
    }
    /// Daftar string berubah.
    pub fn string_berubah(&mut self) {
        self.dig.beri_id();
        self.dig.versi = versi();
        self.dig.kotor = true;
        self.tampilan_berubah();
    }
    /// Setelan flitch / dig block berubah.
    pub fn dig_berubah(&mut self) {
        self.dig.versi = versi();
        if self.v.blok.is_some() {
            self.dig.s.catat(&mut self.v.atur);
            let (on, z) = (self.flitch_aktif(), js::r_fixed(flitch::tengah(self.bangku()), 3));
            let o = self.v.atur.lain_mut();
            o.insert("fl".into(), json!(on));
            o.insert("zs".into(), js::nilai(z));
        }
        self.pasang_flitch();
        self.tampilan_berubah();
    }
    pub fn zona(&self) -> String {
        self.proyek.as_ref().map_or(String::new(), |p| p.nama.clone())
    }

    // ---------- flitch ----------
    pub fn bangku(&self) -> [f64; 2] {
        self.dig.s.bangku([self.v.say.pos, self.v.say.tebal])
    }
    /// Flitch diterapkan dan sayatannya masih di tengah flitch itu.
    pub fn flitch_aktif(&self) -> bool {
        let z = flitch::tengah(self.bangku());
        self.dig.nyala && self.v.blok.is_some() && self.v.say.mode == Mode::Datar && (self.v.say.pos - z).abs() < 1e-3
    }
    /// Pemilihan blok mengikuti flitch yang aktif.
    pub fn pasang_flitch(&mut self) {
        let b = self.bangku();
        self.v.flitch = self.flitch_aktif().then(|| {
            let s = |lo, hi| Slab { n: [0.0, 0.0, 1.0], c: [0.0; 3], lo, hi };
            if self.dig.s.komposit { (s(b[1] + 1e-6, b[0] - 1e-6), b) } else { (s(flitch::tengah(b), flitch::tengah(b)), b) }
        });
    }
    /// `lyApply`
    pub fn terapkan_flitch(&mut self) {
        if self.v.blok.is_none() {
            self.kabar("Import block model dulu.", true);
            return;
        }
        self.dig.digit = None;
        self.dig.popup = None;
        let b = self.bangku();
        // RL yang semula mengikuti sayatan ditetapkan, supaya tidak ikut bergeser
        (self.dig.s.atas, self.dig.s.bawah) = (Some(b[0]), Some(b[1]));
        let dua_d = self.v.dua_d && self.v.say.geom(&self.v.area).datar;
        let v = &mut self.v;
        v.say.mode = Mode::Datar;
        v.say.pos = (b[0] + b[1]) / 2.0;
        v.say.tebal = js::r_fixed(b[0] - b[1], 3);
        v.say.potong = true;
        v.draf_pos = None;
        self.dig.nyala = true;
        if !dua_d {
            self.buka_2d(true);
        }
        self.buang_ukur_2d();
        self.dig_berubah();
    }
    pub fn matikan_flitch(&mut self) {
        self.dig.nyala = false;
        self.dig_berubah();
    }
    /// Jadikan `b` flitch aktif dan buka Penampang 2D.
    pub fn buka_flitch(&mut self, b: [f64; 2]) {
        if self.dig.edit.is_some() {
            self.edit_selesai();
        }
        let f = |v: f64| js::r_fixed(v, 3);
        self.dig.s.tinggi = f(b[0] - b[1]);
        self.dig.s.atas = Some(f(b[0]));
        self.dig.s.bawah = Some(f(b[0]) - self.dig.s.tinggi);
        self.dig.pilih.clear();
        self.terapkan_flitch();
    }
    fn pastikan_flitch(&mut self) -> bool {
        if self.v.blok.is_none() {
            self.kabar("Import block model dulu.", true);
            return false;
        }
        if !self.flitch_aktif() {
            self.terapkan_flitch();
        }
        true
    }

    // ---------- hitungan ----------
    /// Tiap frame: hitung ulang di latar bila flitch, block model, atau string berubah.
    pub fn perbarui_dig(&mut self) {
        // sayatan digeser dari flitchnya: pemilihan blok kembali ke sayatan biasa
        if self.v.flitch.is_some() != self.flitch_aktif() {
            self.pasang_flitch();
        }
        let Some((m, z)) = self.v.bahan() else { return };
        let model = self.v.kunci_model();
        let (b, off) = (self.bangku(), self.v.area.off);
        // batas permukaan masih dihitung: menunggu, supaya angka dengan saringan lama tidak tampil atau tertulis ke database
        if self.lp.menunggu_batas() {
            return;
        }
        let perlu = self.flitch_aktif() || self.dig.digit.is_some() || self.dig.edit.is_some() || self.node_terbuka(|n| ["fl", "dig", "am", "reg"].contains(&n.split('.').next().unwrap_or("")));
        let kf = KunciFlitch { model, b, komposit: self.dig.s.komposit, off };
        if perlu && !self.dig.jalan[0] && self.dig.flitch.as_ref().is_none_or(|f| f.kunci != kf) {
            self.dig.jalan[0] = true;
            let (m, z, u, s, nomor) = (m.clone(), z.clone(), self.v.atur.clone(), self.dig.s.clone(), self.nomor);
            self.kerja.terpisah(move |_| {
                let f = susun_flitch(kf, &m, &u, &s, z.as_ref().as_ref());
                Box::new(move |a: &mut App| {
                    if a.nomor == nomor {
                        a.dig.jalan[0] = false;
                        a.dig.flitch = Some(Arc::new(f));
                    }
                })
            });
        }
        let kr = (model, self.dig.versi, b);
        if self.dig.db_perlu && self.demo.is_none() && (self.dig.l.is_empty() || self.dig.rekap.as_ref().is_some_and(|r| r.kunci == kr)) {
            self.dig.db_perlu = false;
            self.sinkron_db();
        }
        if !self.dig.jalan[1] && !self.dig.l.is_empty() && self.dig.rekap.as_ref().is_none_or(|r| r.kunci != kr) {
            self.dig.jalan[1] = true;
            let (u, s, l, zona, nomor) = (self.v.atur.clone(), self.dig.s.clone(), self.dig.l.clone(), self.zona(), self.nomor);
            self.kerja.terpisah(move |_| {
                let bahan = Bahan { m: &m, u: &u, s: &s, zix: z.as_ref().as_ref(), l: &l, off, zona: &zona };
                let h = Hitung::baru(&m, &u, &s, z.as_ref().as_ref(), b);
                let butir = bm_core::tonase::butir(&h, &l, off, &zona);
                let (elemen, utama) = (h.elemen.clone(), h.elemen.first().cloned());
                let semua = bahan.flitch().into_iter().map(|(b, _)| (b, bahan.hitung_flitch(b))).collect();
                let r = Rekap { kunci: kr, b, butir, semua, l, elemen, utama };
                Box::new(move |a: &mut App| {
                    if a.nomor == nomor {
                        a.dig.jalan[1] = false;
                        a.dig.rekap = Some(Arc::new(r));
                    }
                })
            });
        }
    }
    /// `PDB.sync`: tabel dig block ke `gcex_proyek.db`, sesudah project tersimpan ke folder.
    fn sinkron_db(&mut self) {
        let Some(f) = self.folder.clone().filter(|_| !self.tampak.hanya_baca && self.tampak.konflik.is_none()) else { return };
        let t = match &self.dig.rekap {
            Some(r) if !self.dig.l.is_empty() => projdb::tabel_digblock(&r.l, &r.semua, self.v.area.off),
            _ => projdb::tabel_digblock(&[], &[], [0.0; 2]),
        };
        let am = self.dengan_am(|h| projdb::tabel_asmined(&h.semua())).unwrap_or_else(|| projdb::tabel_asmined(&[]));
        let isi = (self.tampak.dir.clone(), t.baris.iter().chain(&am.baris).cloned().collect());
        if self.dig.db_akhir.as_ref() == Some(&isi) {
            return;
        }
        let kunci_db = format!("{}|{}", self.tampak.nama, self.zona());
        let (akar, nama, nomor) = (self.akar.clone(), self.saya().nama, self.nomor);
        self.dig.db_akhir = Some(isi);
        self.kerja.simpan_folder(move || {
            let g = crate::sesi::kunci(&f);
            let r = if g.hanya_baca || g.konflik.is_some() { Ok(false) } else { projdb::ke_folder(&akar, &g.dir, &kunci_db, &nama, env!("CARGO_PKG_VERSION"), &[t, am]).map(|_| true) };
            Box::new(move |a: &mut App| {
                if a.nomor != nomor {
                    return;
                }
                let kabar = std::mem::take(&mut a.dig.db_kabar);
                match r {
                    Ok(true) => {
                        a.dig.db_galat.clear();
                        if kabar {
                            a.kabar("gcex_proyek.db diperbarui.", false);
                        }
                    }
                    // tidak ditulis: isi yang sama dikirim lagi pada kesempatan berikutnya
                    Ok(false) => a.dig.db_akhir = None,
                    Err(e) => {
                    a.dig.db_akhir = None;
                    if a.dig.db_galat != e {
                        a.kabar(format!("gcex_proyek.db tidak diperbarui: {e}. Project-nya sendiri tetap tersimpan."), true);
                        a.dig.db_galat = e;
                    }
                    }
                }
            })
        });
    }
    /// Tabel di `gcex_proyek.db` masih akan ditulis (hitungan tonasenya belum selesai).
    pub fn menunggu_db(&self) -> bool {
        self.dig.db_perlu && self.folder.is_some() && !self.tampak.hanya_baca && self.tampak.konflik.is_none() && self.v.bahan().is_some()
    }
    /// Komposit flitch yang menggantikan gambar blok di Penampang 2D.
    pub fn komposit_2d(&self) -> Option<&Arc<Flitch>> {
        self.dig.flitch.as_ref().filter(|f| self.v.dua_d && self.flitch_aktif() && f.gambar.is_some() && f.kunci.b == self.bangku())
    }
    /// Butir terakhir untuk string `id`.
    pub fn butir(&self, id: &str) -> Option<&Butir> {
        let r = self.dig.rekap.as_ref()?;
        r.butir.iter().find(|b| r.l[b.i].id == id)
    }
    /// Satuan kadar utama, dengan spasi di depannya
    pub fn satuan_utama(&self) -> String {
        self.v.model().map_or(String::new(), |m| bm_core::lembar::berspasi(&self.v.atur.utama(m), &self.v.atur.satuan()))
    }
    pub fn teks_ton(&self, t: Option<&Tonase>) -> String {
        let Some(t) = t.filter(|t| t.ton > 0.0) else { return "-".into() };
        let mut o = format!("{} t @ {}{}", fmt(t.ton), if t.kadar.is_finite() { js::to_fixed(t.kadar, 2) } else { "-".into() }, self.satuan_utama());
        let e = bm_core::tonase::teks_elemen(&self.v.atur, t, " · ");
        if !e.is_empty() {
            o += &format!(" · {e}");
        }
        o
    }
    /// Jalankan `f` dengan hitungan flitch `b`.
    fn dengan_hitung<T>(&mut self, b: [f64; 2], f: impl FnOnce(&Hitung, &mut Vec<Garis>, [f64; 2], &str) -> T) -> Option<T> {
        let (m, z) = self.v.bahan()?;
        let zona = self.zona();
        let h = Hitung::baru(&m, &self.v.atur, &self.dig.s, z.as_ref().as_ref(), b);
        Some(f(&h, &mut self.dig.l, self.v.area.off, &zona))
    }
    /// `dbAuto`
    pub fn dig_otomatis(&mut self) {
        if !self.pastikan_flitch() {
            return;
        }
        let bidang = self.bidang();
        let lama = self.dig.l.clone();
        let r = self.dengan_hitung(self.bangku(), |h, l, off, zona| digblock::otomatis(h, l, off, zona, bidang, &mut id_baru));
        match r {
            Some(Ok(o)) => {
                self.dig.pesan = o.pesan;
                self.dig.pilih.clear();
                let n = lama.iter().filter(|g| g.induk.is_none() && !self.dig.l.iter().any(|q| q.id == g.id)).count();
                self.dig.urung = (n > 0).then(|| Urung::baru(lama, &self.dig.l, n));
                self.string_berubah();
            }
            Some(Err(e)) => self.dig.pesan = e,
            None => {}
        }
    }
    /// Dig block otomatis untuk `dig.rentang`, dihitung di latar. Bila ada dig block otomatis yang akan diganti, tanya dulu.
    pub fn dig_rentang(&mut self) {
        if self.dig.maju.is_some() || !self.pastikan_flitch() {
            return;
        }
        if self.lp.menunggu_batas() {
            self.kabar("Batas topografi / pit masih dihitung. Coba lagi sesudah selesai.", true);
            return;
        }
        let (atas, bawah) = (self.dig.rentang[0].unwrap_or(self.bangku()[0]), self.dig.rentang[1]);
        let n = self.dig.l.iter().filter(|g| g.otomatis && g.induk.is_none() && g.db.is_some_and(|d| d[0] <= atas + 1e-6 && bawah.is_none_or(|b| d[0] > b + 1e-6))).count();
        if n == 0 {
            self.hitung_rentang(atas, bawah);
            return;
        }
        let isi = "Yang didigit tangan tetap. Bisa diurungkan sekali dari daftar dig block.";
        self.dialog = Some(Dialog::Tanya(format!("Ganti {n} dig block otomatis di rentang ini?"), isi.into(), "Ganti".into(), Box::new(move |a| a.hitung_rentang(atas, bawah))));
    }
    fn hitung_rentang(&mut self, atas: f64, bawah: Option<f64>) {
        let Some((m, z)) = self.v.bahan() else { return };
        let (u, s, off, zona) = (self.v.atur.clone(), self.dig.s.clone(), self.v.area.off, self.zona());
        let (lama, dasar, model, setelan) = (self.dig.l.clone(), self.bidang(), self.v.kunci_model(), self.dig.s.clone());
        // bidang digitasi tiap poligon = tengah flitchnya sendiri
        let bidang = move |b: [f64; 2]| {
            let (mut v, z) = (dasar.clone(), js::nilai(flitch::tengah(b)));
            (v["pos"], v["c"][2]) = (z.clone(), z);
            v
        };
        self.dig.pesan.clear();
        self.dig.maju = Some("Menghitung dig block…".into());
        self.kerja.terpisah(move |lapor| {
            let mut l = lama.clone();
            let r = digblock::rentang(&m, &u, &s, z.as_ref().as_ref(), &mut l, off, &zona, atas, bawah, &bidang, &mut id_baru, &mut |i, n| {
                lapor(Box::new(move |a: &mut App| a.dig.maju = Some(format!("Menghitung dig block: flitch {i} dari {n}"))));
            });
            Box::new(move |a: &mut App| {
                a.dig.maju = None;
                match r {
                    Err(e) => a.dig.pesan = e,
                    Ok(_) if a.dig.l != lama || a.v.kunci_model() != model || a.dig.s != setelan => {
                        a.kabar("Dig block, setelan, atau block model berubah selama dihitung, jadi hasilnya tidak dipakai. Jalankan lagi.", true);
                    }
                    Ok(r) => {
                        a.dig.pesan = r.pesan;
                        a.dig.pilih.clear();
                        let n = lama.iter().filter(|g| g.induk.is_none() && !l.iter().any(|q| q.id == g.id)).count();
                        a.dig.l = l;
                        a.dig.urung = (n > 0).then(|| Urung::baru(lama, &a.dig.l, n));
                        a.string_berubah();
                    }
                }
            })
        });
    }
    /// `dbInner`: garis ganda flitch aktif dibuat ulang
    pub fn perbarui_ganda(&mut self) {
        let r = self.dengan_hitung(self.bangku(), |h, l, off, zona| garis_ganda(h, l, off, zona, &mut id_baru));
        if let Some(r) = r {
            self.dig.pesan = format!("{} garis ganda dibuat{}", r.n, if r.sempit > 0 { format!(", {} poligon terlalu sempit", r.sempit) } else { String::new() });
            self.string_berubah();
        }
    }
    /// `dbDelIds`: dig block beserta garis gandanya; bisa diurungkan satu kali
    pub fn hapus_string(&mut self, id: &BTreeSet<String>) {
        let lama = self.dig.l.clone();
        let mut n = 0;
        self.dig.l.retain(|g| {
            let kena = id.contains(&g.id) || g.induk.as_ref().is_some_and(|p| id.contains(p));
            n += (kena && g.induk.is_none()) as usize;
            !kena
        });
        if lama.len() == self.dig.l.len() {
            return;
        }
        self.dig.urung = Some(Urung::baru(lama, &self.dig.l, n));
        self.dig.pilih.retain(|x| !id.contains(x));
        if id.contains(&self.dig.sorot) {
            self.dig.sorot.clear();
            self.dig.popup = None;
        }
        if self.dig.edit.as_ref().is_some_and(|e| id.contains(&e.id)) {
            self.dig.edit = None;
        }
        self.string_berubah();
    }
    pub fn urungkan_hapus(&mut self) {
        if let Some(u) = self.dig.urung.take() {
            u.pasang(&mut self.dig.l);
            self.string_berubah();
        }
    }
    fn tanya_hapus(&mut self, judul: String, isi: &str, id: BTreeSet<String>) {
        self.dialog = Some(Dialog::Tanya(judul, isi.into(), "Hapus".into(), Box::new(move |a| a.hapus_string(&id))));
    }
    pub fn tanya_hapus_string(&mut self, id: &str) {
        let Some(i) = self.dig.cari(id) else { return };
        let g = &self.dig.l[i];
        let apa = if g.db.is_some() { "dig block" } else { "string" };
        self.tanya_hapus(format!("Hapus {apa} #{} {}?", g.no, g.ket), "Garis gandanya ikut terhapus. Bisa diurungkan sekali dari daftar dig block.", BTreeSet::from([id.to_string()]));
    }
    pub fn tanya_hapus_terpilih(&mut self) {
        let b = self.bangku();
        let id: BTreeSet<String> = self.dig.l.iter().filter(|g| g.di_flitch(b) && self.dig.pilih.contains(&g.id)).map(|g| g.id.clone()).collect();
        if !id.is_empty() {
            self.tanya_hapus(format!("Hapus {} dig block terpilih?", id.len()), "Garis gandanya ikut terhapus. Bisa diurungkan sekali dari daftar dig block.", id);
        }
    }
    pub fn tanya_hapus_flitch(&mut self, b: [f64; 2]) {
        let id: BTreeSet<String> = self.dig.l.iter().filter(|g| g.di_flitch(b)).map(|g| g.id.clone()).collect();
        if id.is_empty() {
            self.kabar(format!("Belum ada dig block di flitch RL {} – {}.", fmt(b[0]), fmt(b[1])), true);
        } else {
            self.tanya_hapus(format!("Hapus semua {} dig block?", id.len()), &format!("Semua dig block di flitch RL {} – {} beserta garis gandanya dihapus. Bisa diurungkan sekali dari daftar dig block.", fmt(b[0]), fmt(b[1])), id);
        }
    }

    // ---------- digitasi ----------
    /// `dgPlane`: bidang sayatan yang aktif
    pub fn bidang(&self) -> Value {
        let (s, g) = (&self.v.say, self.v.say.geom(&self.v.area));
        let t = |v: f64| json!(js::angka(v));
        let p: Vec<Value> = s.garis.map_or(vec![json!(""); 4], |g| g.map(t).into());
        json!({"m": if g.datar { "H" } else { "P" }, "pos": js::nilai(s.pos), "c": js::larik(&g.c), "u": js::larik(&g.u), "w": js::larik(&g.w), "n": js::larik(&g.n),
            "az": js::nilai(g.az), "dip": js::nilai(g.dip), "thick": js::nilai(s.tebal), "p": p})
    }
    /// Mulai mendigit di bidang sayatan yang aktif. `db` = dig block di flitch aktif.
    pub fn digit_mulai(&mut self, db: bool) {
        if self.proyek.is_none() || (db && !self.pastikan_flitch()) {
            return;
        }
        if self.dig.edit.is_some() {
            self.edit_selesai();
        }
        if !self.v.dua_d {
            self.buka_2d(true);
        }
        self.v.alat = Alat::Tidak;
        self.dig.popup = None;
        self.dig.pesan.clear();
        let geom = self.v.say.geom(&self.v.area);
        self.dig.digit = Some(Digit { db, am: false, vein: None, titik: vec![], t2: vec![], bidang: self.bidang(), label: self.v.say.label(&self.v.area), pos: self.v.say.pos, geom, jalan: None });
    }
    /// Titik terdekat untuk ditempeli: sudut blok, lalu titik string yang ada.
    fn tempel(&mut self, p: Pos2, blok: f64) -> Option<[f64; 2]> {
        let (l, zx, off) = (self.v.layar, self.v.zx, self.v.area.off);
        let g = self.v.say.geom(&self.v.area);
        let q = self.v.p2.dari_layar(p, l, zx);
        let am = self.dig.digit.as_ref().is_some_and(|d| d.am) || self.dig.edit.as_ref().is_some_and(|e| e.am.is_some());
        if let Some(t) = Some(p).filter(|_| am && g.datar).and_then(|p| self.tempel_pickup(p)) {
            return Some(t);
        }
        let (vd, ve) = (self.dig.digit.as_ref().is_some_and(|d| d.vein.is_some()), self.dig.edit.as_ref().is_some_and(|e| e.vein.is_some()));
        if vd || ve {
            let t = Some(p).filter(|_| g.datar).and_then(|p| self.tempel_atap_vein(p));
            if t.is_some() || ve {
                return t;
            }
        }
        if g.datar && self.dig.s.snap {
            let s0 = self.v.model().map_or(1.0, |m| m.s0);
            let tol = (blok * self.v.p2.mpp).max(if self.flitch_aktif() { s0 * 0.75 } else { 0.0 });
            let t = if self.flitch_aktif() {
                self.dig.flitch.as_ref().and_then(|f| f.sudut.dekat(q, tol))
            } else {
                let h = self.v.hasil.clone().filter(|_| self.v.dua_d && self.v.tampak);
                if let (Some(h), Some(m)) = (h, self.v.model().cloned()) {
                    if self.dig.sudut_bebas.as_ref().is_none_or(|s| s.0 != h.versi) {
                        self.dig.sudut_bebas = Some((h.versi, Sudut::baru(&m, &h.pilihan.idx)));
                    }
                    self.dig.sudut_bebas.as_ref().and_then(|s| s.1.dekat(q, tol))
                } else {
                    None
                }
            };
            if t.is_some() {
                return t;
            }
        }
        if !self.dig.snap_titik || self.dig.edit.is_some() {
            return None;
        }
        let ke = |q: P3| g.ke_2d(off, q);
        let t = self.dig.l.iter().filter(|s| s.tampil).flat_map(|s| s.titik.iter()).map(|t| ke(*t)).map(|t| ((self.v.p2.ke_layar(t, l, zx) - p).length(), t));
        t.filter(|t| t.0 < 9.0).min_by(|a, b| a.0.total_cmp(&b.0)).map(|t| t.1)
    }
    pub fn digit_klik(&mut self, p: Pos2) {
        let (l, zx, off) = (self.v.layar, self.v.zx, self.v.area.off);
        let Some(d) = &self.dig.digit else { return };
        if d.t2.len() >= 3 && (self.v.p2.ke_layar(d.t2[0], l, zx) - p).length() < 10.0 {
            self.digit_selesai(true);
            return;
        }
        let q = self.tempel(p, 14.0).unwrap_or_else(|| self.v.p2.dari_layar(p, l, zx));
        let f = |v: f64| (v * 1000.0).round() / 1000.0;
        let d = self.dig.digit.as_mut().unwrap();
        d.titik.push(d.geom.dari_2d(off, q, d.pos).map(f));
        d.t2.push(q);
        self.hitung_jalan();
    }
    pub fn digit_undo(&mut self) {
        if let Some(d) = &mut self.dig.digit {
            d.titik.pop();
            d.t2.pop();
            self.hitung_jalan();
        }
    }
    /// Luas dan tonase poligon selama didigit
    fn hitung_jalan(&mut self) {
        let Some(d) = self.dig.digit.as_ref().filter(|d| d.t2.len() >= 3 && d.geom.datar) else {
            if let Some(d) = &mut self.dig.digit {
                d.jalan = None;
            }
            return;
        };
        let p = d.t2.clone();
        let a = luas(&p);
        let t = if self.flitch_aktif() { self.dengan_hitung(self.bangku(), |h, _, _, _| h.poligon(&Cincin::baru(p), &[])).flatten() } else { None };
        self.dig.digit.as_mut().unwrap().jalan = Some((a, t));
    }
    /// `dgFinish`: string disimpan. Poligon tertutup selagi flitch aktif langsung menjadi dig block.
    pub fn digit_selesai(&mut self, tutup: bool) {
        let Some(d) = &self.dig.digit else { return };
        // poligon as-mined selalu tertutup
        let poligon = d.am || d.vein.is_some();
        let tutup = tutup || (poligon && d.titik.len() >= 3);
        if poligon && !tutup {
            self.kabar(if d.am { "Poligon as-mined butuh minimal 3 titik." } else { "Poligon vein butuh minimal 3 titik." }, true);
            return;
        }
        if d.titik.len() < if tutup { 3 } else { 2 } {
            self.kabar(if tutup { "String tertutup butuh minimal 3 titik." } else { "String butuh minimal 2 titik." }, true);
            return;
        }
        let d = self.dig.digit.take().unwrap();
        if d.am {
            return self.simpan_digit(d);
        }
        if d.vein.is_some() {
            return self.simpan_digit_vein(d);
        }
        let ket = if d.db { self.dig.s.bahan.clone() } else { self.dig.ket.trim().to_string() };
        let warna = PALET[self.dig.l.len() % PALET.len()].to_string();
        let datar = d.geom.datar;
        let mut g = Garis::baru(self.dig.no.max(1), ket, tutup, d.titik, warna, id_baru(), d.bidang);
        if tutup && datar && (d.db || self.flitch_aktif()) {
            self.jadikan_db(&mut g);
        } else {
            g.rapikan();
            self.dig.no = self.dig.no.max(1) + 1;
        }
        self.dig.l.push(g);
        self.ganda_bila_perlu();
        self.string_berubah();
    }
    fn jadikan_db(&mut self, g: &mut Garis) {
        g.rapikan();
        if g.ket.is_empty() {
            g.ket = if self.dig.s.bahan.is_empty() { "ORE".into() } else { self.dig.s.bahan.clone() };
        }
        (g.no, g.warna) = self.dig.s.nomor_warna(&g.ket);
        g.manual = true;
        g.tujuan = self.dig.tujuan.clone();
        g.tandai(self.bangku());
        self.dig.akhir = g.id.clone();
    }
    fn ganda_bila_perlu(&mut self) {
        if self.dig.s.ganda && self.flitch_aktif() {
            self.dengan_hitung(self.bangku(), |h, l, off, zona| garis_ganda(h, l, off, zona, &mut id_baru));
        }
    }
    /// `dgmToDb`: string tertutup menjadi dig block flitch aktif
    pub fn string_ke_db(&mut self, id: &str) {
        let Some(i) = self.dig.cari(id) else { return };
        if !self.flitch_aktif() {
            self.kabar("Terapkan flitch dulu di Flitch Aktif, lalu buka Penampang 2D.", true);
            return;
        }
        let (b, z) = (self.bangku(), self.dig.l[i].titik.first().map_or(f64::NAN, |q| q[2]));
        let id = id.to_string();
        let jadi = move |a: &mut App| {
            let Some(i) = a.dig.cari(&id) else { return };
            let mut g = a.dig.l[i].clone();
            a.jadikan_db(&mut g);
            a.dig.l[i] = g;
            a.ganda_bila_perlu();
            a.string_berubah();
        };
        if z >= b[1] - 1e-6 && z <= b[0] + 1e-6 {
            jadi(self);
        } else {
            self.dialog = Some(Dialog::Tanya("Jadikan dig block flitch aktif?".into(), format!("String ini berada di Z {}, di luar flitch aktif (RL {} – {}). Bila dilanjutkan, titiknya dipindah ke RL bawah flitch aktif.", fmt(z), fmt(b[0]), fmt(b[1])), "Jadikan dig block".into(), Box::new(jadi)));
        }
    }
    /// `mdStrToDig`: string rujukan disalin ke daftar digitasi
    pub fn tali_ke_dig(&mut self, i: usize) {
        let Some(t) = self.sp.ruj.tali.get(i).cloned() else { return };
        let (b, off, bidang, aktif) = (self.bangku(), self.v.area.off, self.bidang(), self.dig.nyala && self.v.blok.is_some());
        let mut n = 0;
        for r in t.g.iter().filter(|r| r.p.len() >= 3) {
            let mut p = r.p.clone();
            let (a, z) = (p[0], p[p.len() - 1]);
            let tutup = (a[0] - z[0]).hypot(a[1] - z[1]) < 0.05;
            if tutup {
                p.pop();
            }
            let no = r.sn.filter(|n| *n > 0.0).map_or_else(|| self.dig.s.nomor_warna("ORE").0, |n| n as i64);
            let k = self.dig.s.bahan_semua().into_iter().find(|k| k.1 == no);
            let nama = t.nama.rsplit_once('.').map_or(t.nama.as_str(), |x| x.0).to_string();
            let (ket, w) = match k {
                Some(k) => (k.0, k.2),
                None if no == 17 || no == 14 => {
                    let k = if no == 17 { "HG" } else { "LG" };
                    (k.into(), self.dig.s.nomor_warna(k).1)
                }
                None => (nama, bm_core::pilih::hex(t.warna)),
            };
            let di = aktif && tutup && p.iter().all(|q| q[2] >= b[1] - 1e-3 && q[2] <= b[0] + 1e-3);
            let mut g = Garis::baru(no, ket, tutup, p.iter().map(|q| [q[0] - off[0], q[1] - off[1], q[2]]).collect(), w, id_baru(), bidang.clone());
            if di {
                g.tandai(b);
            }
            self.dig.l.push(g);
            n += 1;
        }
        if n == 0 {
            self.kabar("Tidak ada string dengan minimal 3 titik di file ini.", true);
            return;
        }
        self.string_berubah();
        self.kabar(format!("{n} string disalin ke Dig Block › Rekap & edit string{}.", if aktif { "; yang berada di flitch aktif ikut dihitung sebagai dig block" } else { "" }), false);
    }
    /// `dgQtImport`: string buatan penampil 3D Qt di folder proyek
    pub fn impor_qt(&mut self) {
        let Some(f) = self.folder.as_ref().map(|_| self.tampak.dir.join(strdb::BERKAS_QT)) else {
            self.kabar("Belum ada folder proyek yang terhubung.", true);
            return;
        };
        self.latar(format!("Membaca {}…", strdb::BERKAS_QT), move || {
            let r = std::fs::read_to_string(&f).map_err(|_| format!("Tidak ada {} di folder proyek ini (penampil Qt belum pernah menyimpan string di sini).", strdb::BERKAS_QT)).and_then(|t| strdb::baca_qt(&t));
            Box::new(move |a: &mut App| match r {
                Err(e) => a.kabar(e, true),
                Ok(q) => {
                    let h = strdb::gabung_qt(&mut a.dig.l, &q, a.v.area.off, &PALET, &mut id_baru);
                    if h.tambah > 0 {
                        a.string_berubah();
                    }
                    a.kabar(h.teks(&q), false);
                }
            })
        });
    }
    /// `dgGo`: buka bidang tempat string didigit
    pub fn buka_bidang(&mut self, id: &str) {
        let Some(g) = self.dig.cari(id).map(|i| self.dig.l[i].clone()) else { return };
        if let Some(b) = g.db {
            self.dig.sorot = g.id;
            self.buka_flitch(b);
            return;
        }
        let (p, area) = (&g.bidang, self.v.area);
        let Some(pos) = p["pos"].as_f64() else { return };
        if g.datar() {
            self.v.say.mode = Mode::Datar;
        } else {
            let a = |k: usize| p["p"][k].as_f64().or_else(|| p["p"][k].as_str().map(js::parse_float)).filter(|v| v.is_finite());
            let v3 = |k: &str| std::array::from_fn::<f64, 3, _>(|i| p[k][i].as_f64().unwrap_or(0.0));
            let (c, u) = (v3("c"), v3("u"));
            // bidang slicer tidak punya garis P1–P2: dibuat dari pusat dan arah strike-nya
            let sama = |g: [f64; 4]| {
                let d = [g[2] - g[0], g[3] - g[1]];
                (d[0] * u[1] - d[1] * u[0]).abs() < 1e-3 * d[0].hypot(d[1]) && d[0] * u[0] + d[1] * u[1] > 0.0 && (g[0] - area.off[0] - c[0]).hypot(g[1] - area.off[1] - c[1]) < 0.1
            };
            let garis = match (a(0), a(1), a(2), a(3)) {
                (Some(x), Some(y), Some(z), Some(w)) if sama([x, y, z, w]) => [x, y, z, w],
                _ => [c[0] + area.off[0], c[1] + area.off[1], c[0] + area.off[0] + u[0] * 100.0, c[1] + area.off[1] + u[1] * 100.0],
            };
            self.v.say.setel_garis(&area, garis, p["dip"].as_f64().unwrap_or(90.0));
        }
        self.v.say.pos = pos;
        if let Some(t) = p["thick"].as_f64().filter(|t| *t > 0.0) {
            self.v.say.tebal = t;
        }
        self.dig.sorot = g.id;
        self.buka_2d(true);
        self.sayatan_berubah(true);
    }

    // ---------- edit bentuk ----------
    pub fn edit_mulai(&mut self, id: &str) {
        let Some(i) = self.dig.cari(id) else { return };
        self.dig.digit = None;
        self.dig.popup = None;
        self.v.alat = Alat::Tidak;
        let g = self.dig.l[i].clone();
        if !g.datar() {
            self.kabar("Bentuk hanya bisa diedit untuk string mendatar.", true);
            return;
        }
        match g.db {
            Some(b) if !(self.flitch_aktif() && strdb::sama(b, self.bangku())) => self.buka_flitch(b),
            None if !self.v.dua_d || !self.v.say.geom(&self.v.area).datar => self.buka_bidang(id),
            _ if !self.v.dua_d => self.buka_2d(true),
            _ => {}
        }
        self.dig.s.snap = true;
        self.dig.sorot = id.into();
        self.dig.edit = Some(Edit { id: id.into(), ..Default::default() });
    }
    pub fn garis_edit(&self) -> Option<&Garis> {
        let e = self.dig.edit.as_ref()?;
        if e.luar() { self.dig.sementara.as_ref() } else { self.dig.cari(&e.id).map(|i| &self.dig.l[i]) }
    }
    fn garis_edit_mut(&mut self) -> Option<&mut Garis> {
        let e = self.dig.edit.as_ref()?;
        if e.luar() { self.dig.sementara.as_mut() } else { self.dig.cari(&e.id).map(|i| &mut self.dig.l[i]) }
    }
    fn edit_berubah(&mut self) {
        if self.dig.edit.as_ref().is_some_and(|e| !e.luar()) {
            self.string_berubah();
        }
    }
    fn titik_edit(&self) -> Option<Vec<Pos2>> {
        let off = self.v.area.off;
        Some(self.garis_edit()?.titik.iter().map(|q| self.v.p2.ke_layar([q[0] + off[0], q[1] + off[1]], self.v.layar, self.v.zx)).collect())
    }
    /// Titik (`Ok`) atau titik tengah garis (`Err`) di bawah kursor
    pub fn kena_edit(&self, p: Pos2) -> Option<Result<usize, usize>> {
        let t = self.titik_edit()?;
        let d = |q: Pos2| (q - p).length();
        if let Some(k) = (0..t.len()).filter(|&k| d(t[k]) < 9.0).min_by(|a, b| d(t[*a]).total_cmp(&d(t[*b]))) {
            return Some(Ok(k));
        }
        let n = if self.garis_edit()?.tutup { t.len() } else { t.len().saturating_sub(1) };
        (0..n).find(|&k| d(t[k] + (t[(k + 1) % t.len()] - t[k]) / 2.0) < 8.0).map(Err)
    }
    fn catat_riwayat(&mut self) {
        let Some(t) = self.garis_edit().map(|g| g.titik.clone()) else { return };
        let e = self.dig.edit.as_mut().unwrap();
        e.riwayat.push(t);
        if e.riwayat.len() > 50 {
            e.riwayat.remove(0);
        }
    }
    /// Mulai menarik titik; `true` = kursor memegang titik.
    pub fn edit_tekan(&mut self, p: Pos2) -> bool {
        let Some(k) = self.kena_edit(p) else { return false };
        self.catat_riwayat();
        let k = match k {
            Ok(k) => k,
            Err(k) => {
                let Some(g) = self.garis_edit_mut() else { return false };
                let t = &mut g.titik;
                let (a, b) = (t[k], t[(k + 1) % t.len()]);
                t.insert(k + 1, [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0, a[2]]);
                k + 1
            }
        };
        self.dig.edit.as_mut().unwrap().k = Some(k);
        true
    }
    pub fn edit_geser(&mut self, p: Pos2) {
        let Some(k) = self.dig.edit.as_ref().and_then(|e| e.k) else { return };
        let s = self.tempel(p, 14.0);
        let q = s.unwrap_or_else(|| self.v.p2.dari_layar(p, self.v.layar, self.v.zx));
        let off = self.v.area.off;
        let f = |v: f64| (v * 1000.0).round() / 1000.0;
        let Some(t) = self.garis_edit_mut().and_then(|g| g.titik.get_mut(k)) else { return };
        (t[0], t[1]) = (f(q[0] - off[0]), f(q[1] - off[1]));
        self.dig.edit.as_mut().unwrap().tempel = s;
    }
    pub fn edit_lepas(&mut self) {
        let Some(e) = self.dig.edit.as_mut().filter(|e| e.k.is_some()) else { return };
        (e.k, e.tempel) = (None, None);
        if let Some(g) = self.garis_edit_mut() {
            g.rapikan();
        }
        self.edit_berubah();
    }
    /// Shift+klik pada titik: titik dihapus (minimal tersisa 3)
    pub fn edit_hapus_titik(&mut self, p: Pos2) {
        if let (Some(Ok(k)), Some((n, tutup))) = (self.kena_edit(p), self.garis_edit().map(|g| (g.titik.len(), g.tutup)))
            && n > if tutup { 3 } else { 2 }
        {
            self.catat_riwayat();
            if let Some(g) = self.garis_edit_mut() {
                g.titik.remove(k);
            }
            self.edit_berubah();
        }
    }
    pub fn edit_undo(&mut self) {
        let Some(t) = self.dig.edit.as_mut().and_then(|e| e.riwayat.pop()) else { return };
        if let Some(g) = self.garis_edit_mut() {
            g.titik = t;
        }
        self.edit_berubah();
    }
    pub fn edit_selesai(&mut self) {
        self.edit_lepas();
        let Some(e) = self.dig.edit.take() else { return };
        self.dig.sorot.clear();
        if let Some(id) = &e.vein {
            if let Some(g) = self.dig.sementara.take().filter(|_| !e.riwayat.is_empty()) {
                self.simpan_bentuk_vein(id, &g);
            }
            return;
        }
        if let Some(id) = &e.am {
            if let Some(g) = self.dig.sementara.take().filter(|_| !e.riwayat.is_empty()) {
                self.simpan_bentuk(id, &g);
            }
            return;
        }
        if !e.riwayat.is_empty() && self.dig.cari(&e.id).is_some() {
            if self.dig.l.iter().any(|g| g.induk.as_ref() == Some(&e.id)) || self.dig.s.ganda {
                // flitch milik stringnya: RL di panel bisa sudah diganti selama bentuknya disunting
                let b = self.dig.cari(&e.id).and_then(|i| self.dig.l[i].db).unwrap_or(self.bangku());
                self.dengan_hitung(b, |h, l, off, zona| garis_ganda(h, l, off, zona, &mut id_baru));
            }
            self.string_berubah();
        }
    }

    // ---------- pilih di Penampang 2D ----------
    fn bisa_pilih(&self) -> bool {
        self.v.dua_d && self.dig.digit.is_none() && self.dig.edit.is_none() && self.v.alat == Alat::Tidak && self.v.say.geom(&self.v.area).datar
    }
    /// `dbPick`: dig block yang garisnya paling dekat (9 px)
    pub fn string_di(&self, p: Pos2) -> Option<String> {
        if !self.bisa_pilih() {
            return None;
        }
        let (b, off) = (self.bangku(), self.v.area.off);
        let mut baik = (9.0f32, None);
        for g in self.dig.l.iter().filter(|g| g.tampil && g.di_flitch(b)) {
            let t: Vec<Pos2> = g.titik.iter().map(|q| self.v.p2.ke_layar([q[0] + off[0], q[1] + off[1]], self.v.layar, self.v.zx)).collect();
            for k in 0..t.len() {
                let (a, d) = (t[k], t[(k + 1) % t.len()] - t[k]);
                let u = if d.length_sq() > 0.0 { ((p - a).dot(d) / d.length_sq()).clamp(0.0, 1.0) } else { 0.0 };
                let j = (p - a - d * u).length();
                if j < baik.0 {
                    baik = (j, Some(g.id.clone()));
                }
            }
        }
        baik.1
    }
    /// Klik di Penampang 2D selagi tidak ada alat lain; `true` = klik sudah dipakai.
    pub fn klik_dig(&mut self, p: Pos2, ctrl: bool, shift: bool) -> bool {
        if self.dig.digit.is_some() {
            self.digit_klik(p);
            return true;
        }
        if self.dig.edit.is_some() {
            if shift {
                self.edit_hapus_titik(p);
            }
            return true;
        }
        let k = self.string_di(p);
        match k {
            Some(id) if ctrl => {
                if !self.dig.pilih.remove(&id) {
                    self.dig.pilih.insert(id);
                }
            }
            Some(id) => {
                self.dig.sorot = id;
                self.dig.popup = Some(p);
            }
            None => {
                let ada = self.dig.popup.take().is_some();
                if ada {
                    self.dig.sorot.clear();
                }
                return ada;
            }
        }
        true
    }
    pub fn kotak_mulai(&mut self, p: Pos2) -> bool {
        let ya = self.bisa_pilih();
        self.dig.kotak = ya.then_some([p, p]);
        ya
    }
    pub fn kotak_selesai(&mut self) {
        let Some([a, b]) = self.dig.kotak.take() else { return };
        let r = Rect::from_two_pos(a, b);
        if r.width() <= 3.0 && r.height() <= 3.0 {
            return;
        }
        let (f, off) = (self.bangku(), self.v.area.off);
        for g in self.dig.l.iter().filter(|g| g.tampil && g.di_flitch(f)) {
            if g.titik.iter().any(|q| r.contains(self.v.p2.ke_layar([q[0] + off[0], q[1] + off[1]], self.v.layar, self.v.zx))) {
                self.dig.pilih.insert(g.id.clone());
            }
        }
    }

    // ---------- gambar ----------
    /// Garis string di tampilan sekarang (`dgTraces`): dig block flitch lain tidak ikut di Penampang 2D mendatar.
    pub fn perbarui_garis_dig(&mut self) {
        let v = &self.v;
        let slab = v.say.slab(&v.area);
        let potong = v.dua_d || v.say.potong;
        let datar = v.say.geom(&v.area).datar;
        let k = format!("{}|{potong}|{}|{}|{slab:?}|{:?}", self.dig.versi, v.dua_d, self.dig.semua_3d, self.dig.edit.as_ref().map(|e| &e.id));
        if self.dig.ruas.0 == k {
            return;
        }
        let (lo, hi) = (v.say.pos - v.say.tebal / 2.0, v.say.pos + v.say.tebal / 2.0);
        let mut o = vec![];
        for g in self.dig.l.iter().filter(|g| g.tampil && g.titik.len() > 1 && (potong || self.dig.semua_3d) && self.dig.edit.as_ref().is_none_or(|e| e.id != g.id || !v.dua_d)) {
            let mut p = g.titik.clone();
            let mut potong = potong;
            if let Some(b) = g.db.filter(|_| potong && datar) {
                if !(b[0] > lo + 1e-6 && b[1] < hi - 1e-6) {
                    continue;
                }
                p.iter_mut().for_each(|q| q[2] = v.say.pos);
                potong = false;
            }
            if g.tutup {
                p.push(p[0]);
            }
            let w = rgb(&g.warna);
            for q in p.windows(2) {
                let s = if potong { potong_ruas(q[0], q[1], &slab) } else { Some([q[0], q[1]]) };
                if let Some(s) = s {
                    if v.dua_d {
                        o.push((s, [20, 22, 26], 4.6));
                    }
                    o.push((s, w, 2.6));
                }
            }
            if !g.otomatis && g.induk.is_none() && g.titik.len() <= 400 {
                o.extend(g.titik.iter().filter(|q| !potong || slab.iter().all(|s| (s.lo..=s.hi).contains(&s.jarak(**q)))).map(|q| ([*q, *q], w, 5.0)));
            }
        }
        if v.dua_d {
            // tepi gelap di bawah semua garis
            o.sort_by_key(|r| r.1 != [20, 22, 26] || r.2 != 4.6);
        }
        self.dig.ruas = (k, o);
    }
    pub fn ruas_dig(&self, asal: P3) -> impl Iterator<Item = crate::render3d::Ruas> + '_ {
        let t = move |p: P3| -> [f32; 3] { std::array::from_fn(|k| (p[k] - asal[k]) as f32) };
        self.dig.ruas.1.iter().map(move |(s, w, l)| crate::render3d::Ruas { a: t(s[0]), b: t(s[1]), warna: [w[0], w[1], w[2], 255], tebal: *l })
    }
    /// Kadar komposit di bawah kursor Penampang 2D; `q` = E N lapangan
    pub fn keterangan_komposit(&self, q: [f64; 2]) -> Option<String> {
        let n = self.komposit_2d()?.nilai.as_ref()?;
        let (c, r) = ((q[0] - n.x0) / n.s, (q[1] - n.y0) / n.s);
        if c < 0.0 || r < 0.0 || c >= n.w as f64 || r >= n.h as f64 {
            return None;
        }
        let i = r as usize * n.w + c as usize;
        if n.tebal[i] <= 0.0 {
            return None;
        }
        let (a, m) = (&self.v.atur.attr, self.v.model()?);
        let v = match (&n.angka, &n.kode) {
            (Some(v), _) => if v[i].is_nan() { "-".into() } else { js::angka(js::r_fixed(v[i] as f64, 3)) },
            (_, Some(k)) => m.kat.get(a).and_then(|c| c.kamus.get(usize::try_from(k[i]).ok()?)).cloned().unwrap_or("-".into()),
            _ => "-".into(),
        };
        let b = self.bangku();
        Some(format!("{a}: {v}\nKomposit flitch RL {} – {}\nTebal blok di flitch {} m\nE {} · N {}", fmt(b[0]), fmt(b[1]), js::angka(js::r_fixed(n.tebal[i] as f64, 2)), js::to_fixed(q[0], 2), js::to_fixed(q[1], 2)))
    }

    // ---------- ekspor ----------
    pub fn dengan_bahan<T>(&self, f: impl FnOnce(&Bahan) -> T) -> Option<T> {
        let kosong = Arc::new(Model::default());
        let (m, z) = self.v.bahan().unwrap_or((kosong, Arc::new(None)));
        let zona = self.zona();
        self.proyek.as_ref()?;
        Some(f(&Bahan { m: &m, u: &self.v.atur, s: &self.dig.s, zix: z.as_ref().as_ref(), l: &self.dig.l, off: self.v.area.off, zona: &zona }))
    }
    /// `dbExport` / `dgExport`: nomor string yang dipakai lebih dari satu warna ditanyakan dulu.
    pub fn ekspor_string(&mut self, x: Bentuk, dig: bool) {
        if dig && self.tolak_selagi_menyaring() {
            return;
        }
        strdb::samakan_elevasi(&mut self.dig.l);
        let b = self.bangku();
        let pakai: Vec<usize> = if dig { self.dengan_bahan(|h| h.string_dig(b)).unwrap_or_default() } else { (0..self.dig.l.len()).filter(|&i| self.dig.l[i].tampil).collect() };
        if pakai.is_empty() {
            self.kabar(if dig { "Belum ada dig block yang dicentang di flitch ini." } else { "Belum ada string yang tampil." }, true);
            return;
        }
        let kerjakan = move |a: &mut App| {
            let h = a.dengan_bahan(|h| if dig { h.dig(b, x, waktu::sekarang()) } else { h.string(x, waktu::sekarang()) }).unwrap_or_default();
            a.simpan_hasil(h);
        };
        let c = warna::bentrok(&self.dig.l, &pakai);
        if c.is_empty() {
            return kerjakan(self);
        }
        let t: Vec<String> = c.iter().map(|(n, w)| format!("String {n}: {}", w.iter().map(|(c, n)| format!("{c} ({n})")).collect::<Vec<_>>().join(", "))).collect();
        self.dialog = Some(Dialog::Pilih(
            "Satu nomor string dipakai lebih dari satu warna".into(),
            format!("Surpac mewarnai string menurut nomornya, jadi warnanya akan sama di sana.\n\n{}\n\nNomor baru diambil dari nomor yang sudah terdaftar untuk warna itu; bila belum ada, dari gaya Surpac yang warnanya paling mirip.", t.join("\n")),
            vec![
                ("Beri nomor baru, lalu ekspor".into(), Box::new(move |a: &mut App| {
                    let n = warna::perbaiki(&mut a.dig.s, &mut a.dig.l, &pakai);
                    a.dig_berubah();
                    a.string_berubah();
                    a.kabar(format!("{n} string diberi nomor baru agar warnanya sama di Surpac."), false);
                    kerjakan(a);
                })),
                ("Ekspor apa adanya".into(), Box::new(kerjakan)),
            ],
        ));
    }
    /// Pilih letak file, lalu tulis semua hasil di folder itu.
    pub fn simpan_hasil(&mut self, h: Vec<Hasil>) {
        self.simpan_hasil_lalu(h, Box::new(|_| ()));
    }
    /// `lalu` dijalankan hanya bila berkasnya benar tersimpan.
    pub fn simpan_hasil_lalu(&mut self, h: Vec<Hasil>, lalu: Lalu) {
        let Some((n, _)) = h.first() else { return };
        let ext = n.rsplit('.').next().unwrap_or("").to_string();
        let mut d = rfd::FileDialog::new().set_title(tr("Simpan hasil ekspor")).add_filter(ext.to_uppercase(), &[&ext]).set_file_name(n);
        let akhir = kunci(&self.pref).teks("folder_ekspor").to_string();
        if !akhir.is_empty() {
            d = d.set_directory(akhir);
        }
        if let Some(f) = d.save_file() {
            self.tulis_hasil(f, h, lalu);
        }
    }
    /// File kedua dan seterusnya (mis. `.ssi`) ditulis di sebelah file pertama dengan namanya sendiri.
    pub fn tulis_hasil(&mut self, f: PathBuf, h: Vec<Hasil>, lalu: Lalu) {
        let dir = f.parent().map(PathBuf::from).unwrap_or_default();
        kunci(&self.pref).setel("folder_ekspor", json!(dir.to_string_lossy()));
        let folder = self.folder.clone();
        self.latar("Menyimpan hasil ekspor…".into(), move || {
            let (mut nama, mut galat, mut salin) = (vec![], None, None);
            for (i, (n, isi)) in h.iter().enumerate() {
                let p = if i == 0 { f.clone() } else { dir.join(n) };
                match bm_core::folder::tulis_aman(&p, isi) {
                    Ok(_) => nama.push(p.file_name().unwrap_or_default().to_string_lossy().into_owned()),
                    Err(e) => galat = Some(format!("{}: {e}", p.display())),
                }
            }
            let utuh = galat.is_none();
            if let Some(f) = folder.filter(|_| utuh) {
                let f = kunci(&f);
                for (n, isi) in &h {
                    match f.salin_ekspor(n, isi) {
                        Ok(p) => salin = p.or(salin),
                        Err(e) => galat = Some(format!("Salinan ke folder proyek gagal: {e}")),
                    }
                }
            }
            Box::new(move |a: &mut App| {
                if !nama.is_empty() {
                    a.kabar(format!("{} tersimpan di {}{}.", nama.join(" dan "), dir.display(), salin.map_or(String::new(), |s| format!("; salinannya di folder proyek: {s}"))), false);
                }
                if let Some(e) = galat {
                    a.kabar(e, true);
                }
                if utuh {
                    lalu(a);
                }
            })
        });
    }
    /// `true` = saringan blok masih dihitung, jadi angka dig block belum boleh keluar
    pub fn tolak_selagi_menyaring(&mut self) -> bool {
        let ya = self.lp.menunggu_batas();
        if ya {
            self.kabar("Batas permukaan blok masih dihitung. Tunggu selesai, lalu ulangi.", true);
        }
        ya
    }
    pub fn ekspor_csv(&mut self, f: impl FnOnce(&Bahan) -> Option<Hasil>) {
        if self.tolak_selagi_menyaring() {
            return;
        }
        match self.dengan_bahan(f).flatten() {
            Some(h) => self.simpan_hasil(vec![h]),
            None => self.kabar("Belum ada dig block untuk diekspor.", true),
        }
    }
    pub fn periksa_dig(&mut self, semua: bool) {
        self.pilih = "dig.qc".into();
        let b = self.bangku();
        self.dig.periksa = self.dengan_bahan(|h| h.periksa((!semua).then_some(b)));
        self.dig.saat_periksa = (self.dig.versi, waktu::sekarang());
    }
    /// Dig block atau setelannya berubah sesudah pemeriksaan terakhir.
    pub fn periksa_basi(&self) -> bool {
        self.dig.periksa.is_some() && self.dig.saat_periksa.0 != self.dig.versi
    }
    /// `imporSitus`: gaya string Surpac situs
    pub fn impor_ssi(&mut self, p: PathBuf) {
        let nama = p.file_name().unwrap_or_default().to_string_lossy().into_owned();
        let r = std::fs::read(&p).map_err(|e| bm_core::folder::galat_io(&e)).and_then(|b| self.dig.s.impor_situs(nama.clone(), String::from_utf8_lossy(&b).into_owned(), &mut self.dig.l));
        match r {
            Ok(n) => {
                self.dig_berubah();
                self.string_berubah();
                self.kabar(format!("Gaya string {nama} dipakai: {n} warna disesuaikan dengan nomor stringnya."), false);
            }
            Err(e) => self.kabar(format!("{nama}: {e}"), true),
        }
    }

    // ---------- standar & preset ----------
    pub fn standar(&self) -> Option<Value> {
        let t = kunci(&self.pref).teks(STANDAR).to_string();
        serde_json::from_str::<Value>(&t).ok().filter(|v| v["rules"].as_array().is_some_and(|r| !r.is_empty()))
    }
    pub fn simpan_standar(&mut self) {
        let v = self.dig.s.ke_standar(&waktu::tanggal(waktu::sekarang()));
        kunci(&self.pref).setel(STANDAR, json!(v.to_string()));
        self.kabar("Tabel kelas disimpan sebagai standar komputer ini. Di proyek lain: Dig Block › Otomatis › Pakai standar.", false);
    }
    pub fn pakai_standar(&mut self) {
        let Some(v) = self.standar() else { return };
        self.dialog = Some(Dialog::Tanya(
            "Pakai standar kelas?".into(),
            format!("Tabel kelas kadar dan warna material proyek ini diganti dengan standar komputer ini ({} kelas, disimpan {}).", v["rules"].as_array().map_or(0, Vec::len), v["t"].as_str().unwrap_or("-")),
            "Pakai standar".into(),
            Box::new(move |a| {
                a.dig.s.pakai_standar(&v);
                a.dig_berubah();
            }),
        ));
    }
    /// Preset tersimpan: nama, tanggal, isi
    pub fn preset(&self) -> Vec<(String, String, Value)> {
        let t = |v: &Value, k: &str| v[k].as_str().unwrap_or("").to_string();
        self.v.atur.lain().get("pst").and_then(Value::as_array).into_iter().flatten().map(|p| (t(p, "name"), t(p, "tgl"), p["p"].clone())).collect()
    }
    fn setel_preset(&mut self, l: Vec<(String, String, Value)>) {
        let v: Vec<Value> = l.into_iter().map(|(n, t, p)| json!({"name": n, "tgl": t, "p": p})).collect();
        self.v.atur.lain_mut().insert("pst".into(), json!(v));
        self.dig_berubah();
    }
    pub fn simpan_preset(&mut self) {
        let n = self.dig.nama_preset.trim().to_string();
        if n.is_empty() || self.v.blok.is_none() {
            return;
        }
        let mut l = self.preset();
        let isi = (n.clone(), waktu::tampil(waktu::sekarang()), self.dig.s.ke_preset());
        match l.iter_mut().find(|p| p.0 == n) {
            Some(p) => *p = isi,
            None => l.push(isi),
        }
        self.setel_preset(l);
        self.dig.nama_preset.clear();
        self.kabar(format!("Preset \"{n}\" disimpan dan berlaku sekarang."), false);
    }
    pub fn pakai_preset(&mut self, n: &str) {
        let Some((n, _, p)) = self.preset().into_iter().find(|p| p.0 == n) else { return };
        self.dialog = Some(Dialog::Tanya(
            format!("Pakai preset \"{n}\"?"),
            "Kelas kadar, aturan tujuan, lebar minimum, dan garis ganda diganti dengan isi preset. Dig block yang sudah dibuat tidak berubah.".into(),
            "Pakai preset".into(),
            Box::new(move |a| {
                let Some(m) = a.v.model().cloned() else { return };
                a.dig.s.pakai_preset(&a.v.atur, &m, &p);
                a.dig_berubah();
                a.kabar(format!("Preset \"{n}\" berlaku."), false);
            }),
        ));
    }
    pub fn hapus_preset(&mut self, n: &str) {
        let n = n.to_string();
        self.dialog = Some(Dialog::Tanya(
            format!("Hapus preset \"{n}\"?"),
            "Pengaturan yang sedang dipakai tidak berubah.".into(),
            "Hapus".into(),
            Box::new(move |a| {
                let l = a.preset().into_iter().filter(|p| p.0 != n).collect();
                a.pilih = "dig.pst".into();
                a.setel_preset(l);
            }),
        ));
    }
    pub fn flitch_semua(&self) -> Vec<([f64; 2], Vec<usize>)> {
        daftar_flitch(&self.dig.l)
    }
}
