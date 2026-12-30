//! As-Mined: poligon aktual, titik pick-up, hitungan di latar, gambar 2D / 3D, kunci laporan, dan ekspor. Panelnya di `ui_tambang.rs`.
use crate::bahasa::tr;
use crate::App;
use crate::dig::{Digit, Edit, id_baru};
use crate::kamera::P3;
use crate::render3d::{Isi as IsiLapis, Ruas, Titik as TitikGpu};
use crate::sesi::{Dialog, kunci};
use crate::tampil::versi;
use crate::ui_spasial::{baca, nama, pilih};
use bm_core::asmined::hitung::{self, Bahan, Hasil, Kisi};
use bm_core::asmined::kunci::{Periode, Saring};
use bm_core::asmined::register::{self, Info, Konteks, Rekap};
use bm_core::asmined::sampel::{self, Isi, Sampel};
use bm_core::asmined::{AsMined, Bawaan, Poligon, blok3d, cetak, impor, periode};
use bm_core::ekspor;
use bm_core::mesh::Mesh;
use bm_core::model::Model;
use bm_core::pilih::{Atur, IndeksZ, Kelas, rgb};
use bm_core::poligon::{P2, dalam, luas};
use bm_core::setelan::Setelan;
use bm_core::strdb::{Garis, sama};
use bm_core::tonase::{Gabung, fmt, rl_nama};
use bm_core::{js, lembar, waktu, xlsx};
use eframe::egui::{Color32, Pos2};
use serde_json::{Value, json};
use std::collections::{BTreeSet, HashMap};
use std::path::PathBuf;
use std::sync::Arc;

/// tepi sub-blok digambar bila banyaknya tidak lebih dari ini
const BATAS_TEPI: usize = 20_000;
const MODEL_3D: &str = "Block model as-mined";

/// Register satu poligon yang sudah dihitung, lepas dari data asalnya.
#[derive(Debug, Clone, Default)]
pub struct Rinci {
    pub id: String,
    pub b: [f64; 2],
    pub kode: String,
    pub ore: String,
    pub ore_otomatis: String,
    pub jenis: String,
    pub tujuan: String,
    pub lokasi: String,
    pub jenis_lokasi: String,
    pub no: i64,
    pub warna: String,
    pub luas: f64,
    pub bcm: f64,
    pub ton: f64,
    pub dens: f64,
    pub sg: f64,
    pub ga: f64,
    pub go: f64,
    pub ag: f64,
    pub sx: f64,
    pub pct: f64,
    /// banyaknya sub-blok
    pub n: usize,
    pub el: Vec<(String, f64)>,
    pub aktif: bool,
    /// sudah dihitung
    pub ada: bool,
    pub kembar: bool,
    pub lama: bool,
    pub terkunci: bool,
    pub susulan: bool,
    pub nominal: bool,
}
impl Rinci {
    fn dari(i: &Info) -> Rinci {
        Rinci {
            id: i.x.id.clone(),
            b: i.x.b,
            kode: i.kode.clone(),
            ore: i.ore.clone(),
            ore_otomatis: i.ore_otomatis.clone(),
            jenis: i.jenis.clone(),
            tujuan: i.tujuan.clone(),
            lokasi: i.lokasi.clone(),
            jenis_lokasi: i.jenis_lokasi.clone(),
            no: i.no,
            warna: i.warna.clone(),
            luas: i.luas,
            bcm: i.bcm,
            ton: i.ton,
            dens: i.dens,
            sg: i.sg,
            ga: i.ga,
            go: i.go,
            ag: i.ag,
            sx: i.sx,
            pct: i.pct,
            n: i.st().map_or(0, |s| s.n),
            el: i.elemen().iter().map(|e| (e.clone(), i.el(e))).collect(),
            aktif: i.x.aktif,
            ada: i.st().is_some(),
            kembar: i.kembar,
            lama: i.lama,
            terkunci: i.terkunci,
            susulan: i.susulan,
            nominal: i.nominal(),
        }
    }
}
/// Ton dan kadar rata-rata poligon aktif yang sudah dihitung
pub fn jumlah<'a>(l: impl IntoIterator<Item = &'a Rinci>) -> (usize, f64, f64) {
    let (mut n, mut t, mut m) = (0, 0.0, 0.0);
    for r in l.into_iter().filter(|r| r.ada && r.aktif) {
        n += 1;
        t += r.ton;
        if r.ga.is_finite() {
            m += r.ga * r.ton;
        }
    }
    (n, t, if t > 0.0 { m / t } else { f64::NAN })
}

/// "3D hasil kerja"
pub struct TigaD {
    pub on: bool,
    pub db: bool,
    pub am: bool,
    /// block model as-mined, dipotong di garis poligon
    pub dalam: bool,
    /// sub-blok utuh berwarna kelas block model
    pub sel: bool,
    /// block model GC sebagai konteks
    pub gc: bool,
    /// "blok tampil" dan "potong 3D" sebelum tampilan ini dibuka
    pub semula: Option<[bool; 2]>,
}
impl Default for TigaD {
    fn default() -> Self {
        TigaD { on: false, db: true, am: true, dalam: true, sel: false, gc: false, semula: None }
    }
}

/// Gambar yang disusun di latar: sub-blok sebagai permukaan, garis poligon, dan legendanya.
#[derive(Default)]
pub struct Gambar {
    kunci: String,
    pub muka: Vec<(u64, Arc<IsiLapis>, f32)>,
    pub ruas: Vec<([P3; 2], [u8; 4], f32)>,
    pub legenda: Vec<(String, [u8; 3])>,
}
/// Titik pick-up yang tampil di flitch aktif
pub struct Penanda {
    pub p: P2,
    pub z: f64,
    pub warna: Color32,
    pub atap: bool,
    pub label: String,
    pub ket: String,
}
#[derive(Default)]
pub struct Excel {
    pub rencana: Option<xlsx::Rencana>,
    pub galat: String,
    pub sibuk: bool,
    pub selesai: bool,
}

pub struct Tambang {
    kunci: Option<(u64, u64)>,
    pub am: AsMined,
    pub kisi: Kisi,
    pub sampel: Arc<Sampel>,
    pub hasil: Vec<Hasil>,
    pub versi: u64,
    versi_hasil: u64,
    pub kunci_rinci: String,
    pub rinci: Vec<Rinci>,
    pub rekap: Vec<Rekap>,
    pub contoh: String,
    /// flitch yang menunggu dihitung
    antre: Vec<[f64; 2]>,
    jalan: Option<[f64; 2]>,
    /// "hitung semua flitch": banyaknya dan jam mulainya
    semua: Option<(usize, i64)>,
    pub tampil: bool,
    pub tiga_d: TigaD,
    pub gambar: Gambar,
    menggambar: bool,
    titik: (String, Vec<Penanda>),
    pub pesan: String,
    pub pesan_poligon: String,
    pub pesan_awas: bool,
    /// poligon yang rinciannya terbuka di register
    pub sorot: String,
    pub saring: Saring,
    pub jendela_periode: bool,
    pub periode: periode::Atur,
    pub laporan: Option<(String, periode::Laporan)>,
    /// isi panel register: kunci, tabel laporan harian, dan banyak poligon yang siap dilaporkan
    pub harian: Option<(String, Arc<crate::ui_tambang::Tabel>, usize)>,
    pub xl: Excel,
    /// panel terakhir tiap mode kerja: dig block, as-mined
    pub ingat: [String; 2],
    pub ingat_tampil: bool,
    /// tampilan dikosongkan ("Nol & simpan")
    pub nol: bool,
    /// Teks yang menunggu ditaruh di papan klip (dari menu, yang tidak memegang jendela)
    pub papan: Option<String>,
}
impl Default for Tambang {
    fn default() -> Self {
        let m = Model::default();
        Tambang {
            kunci: None,
            am: AsMined::dari(&Atur::bawaan(&m), &m, "", ""),
            kisi: Kisi::baru(&m),
            sampel: Default::default(),
            hasil: vec![],
            versi: versi(),
            versi_hasil: versi(),
            kunci_rinci: String::new(),
            rinci: vec![],
            rekap: vec![],
            contoh: String::new(),
            antre: vec![],
            jalan: None,
            semua: None,
            tampil: true,
            tiga_d: TigaD::default(),
            gambar: Gambar::default(),
            menggambar: false,
            titik: Default::default(),
            pesan: String::new(),
            pesan_poligon: String::new(),
            pesan_awas: false,
            sorot: String::new(),
            saring: Saring::default(),
            jendela_periode: false,
            periode: Default::default(),
            laporan: None,
            harian: None,
            xl: Excel::default(),
            ingat: Default::default(),
            ingat_tampil: true,
            nol: false,
            papan: None,
        }
    }
}
impl Tambang {
    pub fn menghitung(&self) -> bool {
        self.jalan.is_some() || !self.antre.is_empty() || self.menggambar
    }
    pub fn hitung_jalan(&self) -> Option<[f64; 2]> {
        self.jalan
    }
    pub fn bersihkan_macet(&mut self) {
        (self.jalan, self.semua, self.menggambar) = (None, None, false);
        self.antre.clear();
        self.xl.sibuk = false;
    }
    pub fn cari(&self, id: &str) -> Option<usize> {
        self.am.data.poligon.iter().position(|x| x.id == id)
    }
    pub fn rinci(&self, id: &str) -> Option<&Rinci> {
        self.rinci.iter().find(|r| r.id == id)
    }
    /// Flitch yang punya poligon aktif, dan banyaknya
    pub fn flitch_aktif(&self) -> Vec<([f64; 2], usize)> {
        let d = &self.am.data;
        d.flitch().into_iter().map(|b| (b, d.di_flitch(b).filter(|x| x.aktif).count())).filter(|f| f.1 > 0).collect()
    }
    pub fn hasil_di(&self, b: [f64; 2]) -> Option<&Hasil> {
        self.hasil.iter().find(|h| sama(h.b, b))
    }
    fn pasang(&mut self, r: Hasil) {
        match self.hasil.iter_mut().find(|h| sama(h.b, r.b)) {
            Some(h) => *h = r,
            None => self.hasil.push(r),
        }
        self.versi_hasil = versi();
    }
    pub fn titik_tampil(&self) -> &[Penanda] {
        &self.titik.1
    }
}
fn kelas_sel(l: &[Kelas], v: f64) -> Option<&Kelas> {
    l.iter().find(|k| k.memuat(v))
}

impl App {
    // ---------- project ----------
    /// Dibaca sesudah `v.atur` dan setelan dig block siap. Datanya dipindah ke sini dan ditulis balik saat project disimpan.
    pub fn baca_tambang(&mut self) {
        let k = self.v.blok.as_ref().map(|_| (self.nomor, self.v.kunci_model().0));
        let ada = self.tb.kunci == k && k.is_some();
        let ganti = !ada && k.is_some() && self.tb.kunci.is_some_and(|q| q.0 == self.nomor);
        if !ada {
            let (ingat, tampil) = (std::mem::take(&mut self.tb.ingat), self.tb.ingat_tampil);
            self.tb = Tambang { ingat, ingat_tampil: tampil, kunci: k, ..Default::default() };
            if let Some(m) = self.v.model().cloned() {
                let t = &mut self.tb;
                t.am = AsMined::dari(&self.v.atur, &m, self.v.atur.lain().get("sxsAttr").and_then(Value::as_str).unwrap_or(""), &waktu::tanggal(waktu::sekarang()));
                t.kisi = Kisi::baru(&m);
                t.sampel = Arc::new(sampel::susun(&mut t.am.data, &t.am.par));
                let n = t.am.data.poligon.iter().filter(|x| x.st.is_some()).count();
                t.saring.tanggal = t.am.data.poligon.iter().map(|x| x.tanggal.clone()).max().unwrap_or_default();
                if ganti && n > 0 {
                    self.kabar(format!("Block model diganti. Angka {n} poligon as-mined masih berasal dari block model yang lama; pakai Hitung semua flitch di Register untuk memperbaruinya."), true);
                }
            }
        } else if self.tb.tiga_d.semula.is_some() {
            // setelan tampilan baru dibaca ulang selagi 3D hasil kerja terbuka
            self.tb.tiga_d.semula = Some([self.v.tampak, self.v.say.potong]);
            (self.v.tampak, self.v.say.potong) = (self.tb.tiga_d.gc, false);
        }
        // data sampel bisa besar: tidak ikut disalin setiap kali setelan block model dipakai di latar
        for k in ["am", "amData"] {
            self.v.atur.lain_mut().shift_remove(k);
        }
    }
    /// Setelan block model yang ditulis ke project, lengkap dengan data as-mined.
    pub fn atur_lengkap(&self) -> Value {
        let mut u = self.v.atur.clone();
        if self.tb.kunci.is_some() {
            self.tb.am.catat(&mut u);
        }
        self.catat_vein(&mut u);
        u.ke_json()
    }
    /// Block model dihapus: poligon, titik, dan data sampel tetap tersimpan di project
    pub fn sisa_tambang(&self) -> Option<Value> {
        let d = &self.tb.am.data;
        let ada = !(d.poligon.is_empty() && d.lantai.is_empty() && d.atap.is_empty() && self.tb.sampel.lubang.is_empty());
        let mut o = serde_json::Map::new();
        let mut ambil = |v: &Value, l: &[&str]| l.iter().filter(|k| !v[**k].is_null()).for_each(|k| drop(o.insert((*k).into(), v[*k].clone())));
        if self.tb.kunci.is_none() {
            // block model belum / tidak termuat: datanya masih di isi project
            let w = &self.proyek.as_ref()?.work["bxui"];
            if w["amData"].is_object() {
                ambil(w, &["am", "amData"]);
            }
            ambil(w, &["sv"]);
        } else {
            let mut u = self.v.atur.clone();
            self.tb.am.catat(&mut u);
            self.catat_vein(&mut u);
            let l = Value::Object(u.lain().clone());
            if ada {
                ambil(&l, &["am", "amData"]);
            }
            ambil(&l, &["sv"]);
        }
        (!o.is_empty()).then_some(Value::Object(o))
    }
    pub fn tambang_berubah(&mut self) {
        self.tb.versi = versi();
        self.tampilan_berubah();
    }
    fn mesh(&self) -> Vec<Arc<Mesh>> {
        self.sp.ruj.muka.iter().map(|m| m.m.clone()).collect()
    }
    /// Jalankan `f` dengan seluruh keadaan as-mined; `None` = belum ada block model.
    pub fn dengan_am<T>(&self, f: impl FnOnce(&Konteks) -> T) -> Option<T> {
        let m = self.v.model()?;
        let (mesh, zona) = (self.mesh(), self.zona());
        let t = &self.tb;
        Some(f(&Konteks { am: &t.am, m, u: &self.v.atur, s: &self.dig.s, zona: &zona, mesh: &mesh, hasil: &t.hasil, sampel: &t.sampel, kisi: t.kisi, jam: waktu::sekarang() }))
    }

    // ---------- tiap frame ----------
    pub fn perbarui_tambang(&mut self) {
        let Some((m, z)) = self.v.bahan() else { return };
        self.mulai_hitung(&m, &z);
        let model = self.v.kunci_model();
        let k = format!("{}|{}|{model:?}|{}|{}", self.tb.versi, self.tb.versi_hasil, self.dig.versi, self.sp.versi_ruj);
        if self.tb.kunci_rinci != k {
            self.bekukan_terkunci();
            let r = self.dengan_am(|h| (h.semua().iter().map(Rinci::dari).collect(), h.rekap(), h.contoh_kode()));
            if let Some(r) = r {
                (self.tb.rinci, self.tb.rekap, self.tb.contoh) = r;
            }
            self.tb.kunci_rinci = k;
            self.tb.laporan = None;
        }
        self.perbarui_titik();
        self.perbarui_gambar(&m);
        self.perbarui_periode();
    }
    /// Kode, ore, dan tujuan poligon terkunci dibekukan: saat dikunci, atau saat project lama pertama dibuka
    fn bekukan_terkunci(&mut self) {
        let l = self.dengan_am(|h| h.perlu_beku()).unwrap_or_default();
        self.tb.am.bekukan(l);
    }
    fn mulai_hitung(&mut self, m: &Arc<Model>, z: &Arc<Option<IndeksZ>>) {
        if self.tb.jalan.is_some() || self.tb.antre.is_empty() {
            return;
        }
        let b = self.tb.antre.remove(0);
        self.tb.jalan = Some(b);
        let t = &self.tb;
        let (mut am, sampel, kisi, lama, surpac, mesh) = (t.am.clone(), t.sampel.clone(), t.kisi, t.hasil_di(b).cloned(), self.dig.s.surpac, self.mesh());
        let (m, z, u) = (m.clone(), z.clone(), self.v.atur.clone());
        let (kini, nomor) = ((t.versi, self.v.kunci_model(), surpac), self.nomor);
        self.kerja.terpisah(move |_| {
            let awal = waktu::sekarang();
            let r = hitung::hitung(&mut am, &Bahan { m: &m, u: &u, zix: z.as_ref().as_ref(), kisi, sampel: &sampel, surpac, mesh: &mesh }, b, lama.as_ref(), awal);
            let detik = (waktu::sekarang() - awal) as f64 / 1000.0;
            let st: Vec<Poligon> = am.data.poligon.into_iter().filter(|x| x.di_flitch(b)).collect();
            Box::new(move |a: &mut App| {
                if a.nomor != nomor || a.tb.jalan != Some(b) {
                    return;
                }
                a.tb.jalan = None;
                if (a.tb.versi, a.v.kunci_model(), a.dig.s.surpac) != kini {
                    // isinya sudah berubah selagi dihitung: hasil ini tidak dipakai, dihitung ulang dengan keadaan terbaru
                    if a.tb.am.data.di_flitch(b).any(|x| x.aktif) {
                        a.hitung_flitch(b);
                    }
                    return;
                }
                match r {
                    Err(e) => {
                        (a.tb.pesan, a.tb.pesan_awas, a.tb.semua) = (e, true, None);
                        a.tb.antre.clear();
                    }
                    Ok(r) => {
                        for q in st {
                            if let Some(x) = a.tb.am.data.poligon.iter_mut().find(|x| x.id == q.id) {
                                x.st = q.st;
                            }
                        }
                        (a.tb.pesan, a.tb.pesan_awas) = (a.pesan_hasil(&r, detik), false);
                        a.tb.pasang(r);
                        a.tambang_berubah();
                        if let Some((n, mulai)) = a.tb.semua.filter(|_| a.tb.antre.is_empty()) {
                            a.tb.semua = None;
                            a.tb.pesan = format!("{n} flitch dihitung ulang ({} detik).", js::to_fixed((waktu::sekarang() - mulai) as f64 / 1000.0, 1));
                        }
                    }
                }
            })
        });
    }
    fn pesan_hasil(&self, r: &Hasil, detik: f64) -> String {
        let Some(m) = self.v.model() else { return String::new() };
        let n = |v: usize| js::ribuan(v);
        let mut o = format!(
            "{} poligon dihitung ({}, {}) di flitch RL {} – {}: {} sub-blok, {} {}",
            r.poligon.len(),
            register::cara_teks(r.surpac),
            hitung::sg_teks(&self.v.atur, m),
            fmt(r.b[0]),
            fmt(r.b[1]),
            n(r.sel.len()),
            n(r.jum.ne),
            if r.penuh { "terestimasi" } else { "diperbarui data baru" }
        );
        o += &if self.tb.sampel.komposit.is_empty() { ", belum ada data sampel: kadar = model GC".to_string() } else { format!(", {} mewarisi model GC", n(r.jum.nf)) };
        if r.di_luar > 0 {
            o += &format!(" · {} komposit di luar block model", n(r.di_luar));
        }
        o += &format!(" · {} detik.", js::to_fixed(detik, 1));
        if let Some((k, d)) = r.kunci {
            o += &format!(" {k} poligon terkunci tidak dihitung ulang: angka yang sudah dilaporkan tetap dipakai di register, rekap, dan laporan.");
            if d.abs() > 0.5 {
                o += &format!(" Bila dihitung ulang sekarang, tonasenya berselisih {}{} t.", if d > 0.0 { "+" } else { "" }, js::to_fixed(d, 1));
            }
        }
        o
    }

    // ---------- hitungan ----------
    pub fn hitung_flitch(&mut self, b: [f64; 2]) {
        if self.v.blok.is_some() && !self.tb.antre.iter().any(|q| sama(*q, b)) {
            self.tb.antre.push(b);
        }
    }
    /// `am3RunAll`
    pub fn hitung_semua(&mut self) {
        let l = self.tb.flitch_aktif();
        if l.is_empty() {
            self.kabar("Belum ada poligon as-mined.", true);
            return;
        }
        self.tb.semua = Some((l.len(), waktu::sekarang()));
        self.tb.antre.clear();
        l.into_iter().for_each(|(b, _)| self.hitung_flitch(b));
    }
    /// `amAuto`: poligon atau lantai / atap flitch `b` berubah
    pub fn hitung_otomatis(&mut self, b: [f64; 2]) {
        if !self.tb.am.reg.otomatis {
            return;
        }
        if self.tb.am.data.di_flitch(b).any(|x| x.aktif) {
            self.hitung_flitch(b);
        } else {
            self.buang_hasil(Some(b));
        }
    }
    /// `amClearRes`: banyaknya sub-blok yang dibuang dan yang dipertahankan karena poligonnya terkunci
    pub fn buang_hasil(&mut self, b: Option<[f64; 2]>) -> (usize, usize) {
        let (mut n, mut tetap) = (0, 0);
        let t = &mut self.tb;
        let am = &t.am;
        t.hasil.retain_mut(|h| {
            if b.is_some_and(|b| !sama(b, h.b)) {
                return true;
            }
            n += hitung::buang(am, h);
            tetap += h.sel.len();
            !h.sel.is_empty()
        });
        t.versi_hasil = versi();
        (n, tetap)
    }
    pub fn tanya_buang_hasil(&mut self, b: Option<[f64; 2]>) {
        let apa = b.map_or("semua flitch".to_string(), |b| format!("flitch RL {} – {}", fmt(b[0]), fmt(b[1])));
        self.dialog = Some(Dialog::Tanya(
            format!("Hapus hasil hitung {apa}?"),
            "Hanya sub-blok hasil hitungnya yang dihapus. Poligon dan angka di register tidak ikut terhapus.".into(),
            "Hapus hasil hitung".into(),
            Box::new(move |a| {
                let (n, k) = a.buang_hasil(b);
                a.tb.pesan = if n > 0 { format!("Hasil hitung {apa} dihapus ({} sub-blok). Poligon tetap ada; tekan Hitung untuk menghitung ulang.", js::ribuan(n)) } else { "Tidak ada hasil hitung yang bisa dihapus.".into() };
                if k > 0 {
                    a.tb.pesan += &format!(" {} sub-blok poligon terkunci dipertahankan.", js::ribuan(k));
                }
            }),
        ));
    }

    // ---------- poligon ----------
    /// Poligon baru sudah ada di daftar: hitung flitch-nya, lalu periksa tampalannya dengan poligon terkunci.
    fn poligon_baru(&mut self, id: Vec<String>) {
        let mut l: Vec<[f64; 2]> = vec![];
        for x in id.iter().filter_map(|i| self.tb.cari(i)).map(|i| self.tb.am.data.poligon[i].b) {
            if !l.iter().any(|b| sama(*b, x)) {
                l.push(x);
            }
        }
        self.tb.tampil = true;
        self.tambang_berubah();
        l.into_iter().for_each(|b| self.hitung_otomatis(b));
        self.periksa_tampal(id, None);
    }
    /// `AMK.cekTampal`: satu per satu, poligon yang menimpa poligon terkunci ditanyakan. `lama` = poligon sebelum
    /// bentuknya diedit; `None` = poligon baru.
    fn periksa_tampal(&mut self, mut id: Vec<String>, lama: Option<Poligon>) {
        while !id.is_empty() {
            let x = id.remove(0);
            let Some(i) = self.tb.cari(&x) else { continue };
            let l = self.tb.am.tampalan(i);
            if l.is_empty() {
                continue;
            }
            let luas: f64 = l.iter().map(|q| q.1).sum();
            let nama: Vec<String> = l.iter().map(|q| self.tb.rinci(&self.tb.am.data.poligon[q.0].id).map_or_else(|| self.tb.am.data.poligon[q.0].nama.clone(), |r| r.kode.clone())).collect();
            let oleh: Vec<String> = l.iter().map(|q| self.tb.am.data.poligon[q.0].id.clone()).collect();
            let (x1, id1, id2) = (x.clone(), id.clone(), id);
            self.dialog = Some(Dialog::Pilih(
                if lama.is_some() { "Poligon ini bertampalan dengan poligon terkunci" } else { "Poligon baru bertampalan dengan poligon terkunci" }.into(),
                format!("Poligon ini menimpa {} m² milik poligon yang sudah dilaporkan: {}. Bila dibiarkan, tonase di area itu terhitung dua kali.", js::to_fixed(luas, 1), nama.join(", ")),
                vec![
                    ("Kurangi area tampalan".into(), Box::new(move |a: &mut App| {
                        a.kurangi_tampal(&x1, &oleh, luas, lama);
                        a.periksa_tampal(id1, None);
                    })),
                    ("Biarkan".into(), Box::new(move |b: &mut App| {
                        b.tandai_tampal(&x, luas);
                        b.periksa_tampal(id2, None);
                    })),
                ],
            ));
            return;
        }
    }
    fn tandai_tampal(&mut self, id: &str, luas: f64) {
        if let Some(i) = self.tb.cari(id) {
            self.tb.am.data.poligon[i].tampal = format!("{} m² dengan poligon terkunci", js::to_fixed(luas, 1));
            self.tambang_berubah();
        }
    }
    fn kurangi_tampal(&mut self, id: &str, oleh: &[String], luas: f64, lama: Option<Poligon>) {
        let Some(i) = self.tb.cari(id) else { return };
        let b = self.tb.am.data.poligon[i].b;
        let oleh: Vec<usize> = oleh.iter().filter_map(|q| self.tb.cari(q)).collect();
        let (t, awas) = match self.tb.am.kurangi(i, &oleh, &mut id_baru) {
            None => {
                self.tandai_tampal(id, luas);
                ("Tampalan tidak bisa dikurangkan otomatis (bentuknya akan berlubang atau rumit). Poligon dibiarkan; perbaiki dengan edit titik.".to_string(), true)
            }
            Some(0) if lama.is_some() => {
                self.tb.am.data.poligon.insert(i, lama.unwrap());
                ("Bentuk baru seluruhnya berada di dalam poligon terkunci, jadi dikembalikan ke bentuk semula.".into(), true)
            }
            Some(0) => ("Poligon baru seluruhnya berada di dalam poligon terkunci, jadi tidak ditambahkan.".into(), true),
            Some(n) => (format!("Area tampalan dikurangkan{}.", if n > 1 { format!(", poligon terbagi menjadi {n} bagian") } else { String::new() }), false),
        };
        (self.tb.pesan_poligon, self.tb.pesan_awas) = (t.clone(), awas);
        self.kabar(t, awas);
        self.tambang_berubah();
        self.hitung_otomatis(b);
    }
    /// `true` = poligon terkunci, perubahan ditolak dan alasannya dikabarkan
    pub fn tolak_terkunci(&mut self, id: &str) -> bool {
        let Some(i) = self.tb.cari(id) else { return true };
        let x = &self.tb.am.data.poligon[i];
        let ya = self.tb.am.data.terkunci(x);
        if ya {
            let t = format!("Poligon ini terkunci karena laporan {} {} sudah keluar. Buka kuncinya dulu di Register untuk database.", register::tanggal_teks(&x.tanggal), x.shift);
            self.kabar(t, true);
        }
        ya
    }
    /// Ubah isian register poligon. `bebas` = tidak mengubah angka yang dilaporkan (warna, cetak, nomor string).
    pub fn ubah_poligon(&mut self, id: &str, bebas: bool, f: impl FnOnce(&mut Poligon)) {
        if !bebas && self.tolak_terkunci(id) {
            return;
        }
        if let Some(i) = self.tb.cari(id) {
            f(&mut self.tb.am.data.poligon[i]);
            self.tambang_berubah();
        }
    }
    pub fn aktifkan_poligon(&mut self, id: &str, on: bool) {
        if self.tolak_terkunci(id) {
            return;
        }
        let Some(i) = self.tb.cari(id) else { return };
        self.tb.am.data.poligon[i].aktif = on;
        let b = self.tb.am.data.poligon[i].b;
        self.tambang_berubah();
        self.hitung_otomatis(b);
    }
    pub fn tanya_hapus_poligon(&mut self, id: &str) {
        if self.tolak_terkunci(id) {
            return;
        }
        let (n, id) = (self.tb.rinci(id).map_or(String::new(), |r| r.kode.clone()), id.to_string());
        self.dialog = Some(Dialog::Tanya(format!("Hapus poligon as-mined {n}?"), "Poligon dan angkanya di register dihapus. Tidak bisa diurungkan.".into(), "Hapus poligon".into(), Box::new(move |a| a.hapus_poligon(&BTreeSet::from([id])))));
    }
    pub fn tanya_hapus_poligon_flitch(&mut self, b: [f64; 2]) {
        let d = &self.tb.am.data;
        let (kunci, bebas): (Vec<&Poligon>, Vec<&Poligon>) = d.di_flitch(b).partition(|x| d.terkunci(x));
        let label = format!("flitch RL {} – {}", fmt(b[0]), fmt(b[1]));
        if bebas.is_empty() {
            let t = if kunci.is_empty() { format!("Tidak ada poligon as-mined di {label}.") } else { format!("Semua poligon {label} terkunci (sudah dilaporkan). Buka kuncinya dulu.") };
            self.kabar(t, true);
            return;
        }
        let id: BTreeSet<String> = bebas.iter().map(|x| x.id.clone()).collect();
        let isi = if kunci.is_empty() { "Tidak bisa diurungkan.".into() } else { format!("{} poligon terkunci tidak ikut dihapus. Tidak bisa diurungkan.", kunci.len()) };
        self.dialog = Some(Dialog::Tanya(format!("Hapus {} poligon as-mined di {label}?", id.len()), isi, "Hapus poligon".into(), Box::new(move |a| a.hapus_poligon(&id))));
    }
    pub fn hapus_poligon(&mut self, id: &BTreeSet<String>) {
        let mut l: Vec<[f64; 2]> = vec![];
        let d = &mut self.tb.am.data;
        let kunci: BTreeSet<String> = d.poligon.iter().filter(|x| d.terkunci(x)).map(|x| x.id.clone()).collect();
        d.poligon.retain(|x| {
            let kena = id.contains(&x.id) && !kunci.contains(&x.id);
            if kena && !l.iter().any(|b| sama(*b, x.b)) {
                l.push(x.b);
            }
            !kena
        });
        if self.dig.edit.as_ref().and_then(|e| e.am.as_ref()).is_some_and(|i| self.tb.cari(i).is_none()) {
            (self.dig.edit, self.dig.sementara) = (None, None);
        }
        self.tambang_berubah();
        l.into_iter().for_each(|b| self.hitung_otomatis(b));
    }
    /// "Terapkan ke flitch ini": pit, tanggal, dan shift bawaan
    pub fn terapkan_bawaan(&mut self) {
        let (b, r) = (self.bangku(), self.tb.am.reg.clone());
        let d = &mut self.tb.am.data;
        let kunci: BTreeSet<String> = d.poligon.iter().filter(|x| d.terkunci(x)).map(|x| x.id.clone()).collect();
        let (mut n, mut k) = (0, 0);
        for x in d.poligon.iter_mut().filter(|x| x.di_flitch(b)) {
            if kunci.contains(&x.id) {
                k += 1;
                continue;
            }
            (x.pit, x.tanggal, x.shift) = (r.pit.clone(), r.tanggal.clone(), r.shift.clone());
            n += 1;
        }
        self.tambang_berubah();
        self.kabar(format!("{n} poligon di flitch ini memakai pit / tanggal / shift default.{}", if k > 0 { format!(" {k} poligon terkunci tidak diubah.") } else { String::new() }), n == 0);
    }

    // ---------- digitasi & bentuk ----------
    pub fn digit_poligon(&mut self) {
        self.tb.tampil = true;
        self.digit_mulai(true);
        if let Some(d) = &mut self.dig.digit {
            d.am = true;
        }
    }
    /// Titik pick-up yang sedang tampil, untuk ditempeli (12 poin layar)
    pub fn tempel_pickup(&self, p: Pos2) -> Option<P2> {
        if !self.tb.am.data.snap || !self.tb.tampil {
            return None;
        }
        let v = &self.v;
        let t = self.tb.titik.1.iter().map(|q| ((v.p2.ke_layar(q.p, v.layar, v.zx) - p).length(), q.p));
        t.filter(|t| t.0 < 12.0).min_by(|a, b| a.0.total_cmp(&b.0)).map(|t| t.1)
    }
    /// Digitasi as-mined selesai
    pub fn simpan_digit(&mut self, d: Digit) {
        let (b, off) = (self.bangku(), self.v.area.off);
        let p: Vec<[f64; 3]> = d.titik.iter().map(|q| [js::r_fixed(q[0] + off[0], 3), js::r_fixed(q[1] + off[1], 3), q[2]]).collect();
        let n = format!("Digit boundary {}", self.tb.am.data.poligon.len() + 1);
        let id = id_baru();
        match self.tb.am.tambah(&p, &n, &Bawaan { b: Some(b), sumber: "digit".into(), ..Default::default() }, b, id.clone()) {
            Some(_) => {
                (self.tb.pesan_poligon, self.tb.pesan_awas) = (format!("{n} ditambahkan ke flitch RL {} – {}.", fmt(b[0]), fmt(b[1])), false);
                self.poligon_baru(vec![id]);
            }
            None => {
                let t = "Poligon yang sama persis sudah ada di flitch ini, tidak ditambahkan dua kali.";
                (self.tb.pesan_poligon, self.tb.pesan_awas) = (t.into(), true);
                self.kabar(t, true);
            }
        }
    }
    /// `amEdShape`: bentuk poligon disunting dengan alat yang sama dengan dig block
    pub fn edit_poligon(&mut self, id: &str) {
        if self.dig.edit.is_some() {
            self.edit_selesai();
        }
        if self.tolak_terkunci(id) {
            return;
        }
        let Some(i) = self.tb.cari(id) else { return };
        let b = self.tb.am.data.poligon[i].b;
        if !(self.flitch_aktif() && sama(b, self.bangku())) {
            self.buka_flitch(b);
        } else if !self.v.dua_d {
            self.buka_2d(true);
        }
        let (x, off, z) = (&self.tb.am.data.poligon[i], self.v.area.off, bm_core::flitch::tengah(b));
        let r = self.tb.rinci(id);
        let g = Garis::baru(r.map_or(1, |r| r.no), "AS-MINED".into(), true, x.titik.iter().map(|q| [q[0] - off[0], q[1] - off[1], z]).collect(), r.map_or("#2b8a3e".into(), |r| r.warna.clone()), "am".into(), self.bidang());
        self.dig.digit = None;
        self.dig.popup = None;
        self.dig.sorot.clear();
        self.v.alat = crate::tampil::Alat::Tidak;
        self.tb.tampil = true;
        self.dig.s.snap = true;
        self.dig.sementara = Some(g);
        self.dig.edit = Some(Edit { am: Some(id.into()), ..Default::default() });
    }
    /// Bentuk selesai disunting
    pub fn simpan_bentuk(&mut self, id: &str, g: &Garis) {
        let (Some(i), off) = (self.tb.cari(id), self.v.area.off) else { return };
        // kuncinya bisa datang selagi bentuknya disunting
        if g.titik.len() < 3 || self.tolak_terkunci(id) {
            return;
        }
        let lama = self.tb.am.data.poligon[i].clone();
        let x = &mut self.tb.am.data.poligon[i];
        x.titik = g.titik.iter().map(|q| [js::r_fixed(q[0] + off[0], 3), js::r_fixed(q[1] + off[1], 3)]).collect();
        let b = x.b;
        (self.tb.pesan_poligon, self.tb.pesan_awas) = (format!("Bentuk poligon diperbarui{}.", if self.tb.am.reg.otomatis { "; tonase dan kadarnya dihitung ulang" } else { ". Tekan Hitung untuk memperbarui tonasenya" }), false);
        self.tambang_berubah();
        self.hitung_otomatis(b);
        self.periksa_tampal(vec![id.into()], Some(lama));
    }
    /// `amBndFromDig`: string tertutup flitch aktif disalin menjadi poligon as-mined
    pub fn ambil_dari_digitasi(&mut self) {
        let (b, off) = (self.bangku(), self.v.area.off);
        let mut baru = vec![];
        for g in self.dig.l.iter().filter(|g| g.tutup && g.induk.is_none() && g.titik.len() >= 3) {
            let di = match g.db {
                Some(d) => sama(d, b),
                None => g.datar() && g.titik[0][2] >= b[1] - 1e-6 && g.titik[0][2] <= b[0] + 1e-6,
            };
            if !di {
                continue;
            }
            let p: Vec<[f64; 3]> = g.titik.iter().map(|q| [q[0] + off[0], q[1] + off[1], q[2]]).collect();
            let id = id_baru();
            let n = format!("dari {} #{}", if g.ket.is_empty() { "string" } else { &g.ket }, g.no);
            if self.tb.am.tambah(&p, &n, &Bawaan { b: Some(b), sumber: "digitasi".into(), ..Default::default() }, b, id.clone()).is_some() {
                baru.push(id);
            }
        }
        (self.tb.pesan_poligon, self.tb.pesan_awas) = if baru.is_empty() {
            ("Tidak ada string tertutup baru di flitch ini.".into(), true)
        } else {
            (format!("{} string tertutup dari Digitasi / dig block flitch RL {} – {} disalin sebagai boundary.", baru.len(), fmt(b[0]), fmt(b[1])), false)
        };
        if !baru.is_empty() {
            self.poligon_baru(baru);
        }
    }
    /// `AMA.dariDb`: dig block menjadi poligon as-mined
    pub fn pindahkan_ke_asmined(&mut self, id: &str) {
        let Some(g) = self.dig.cari(id).map(|i| self.dig.l[i].clone()) else { return };
        if !g.tutup || g.titik.len() < 3 || self.v.blok.is_none() {
            self.kabar("Hanya dig block tertutup yang bisa dipindahkan, dan block model harus terbuka.", true);
            return;
        }
        let b = g.db.unwrap_or(self.bangku());
        self.dialog = Some(Dialog::Tanya(
            format!("Pindahkan dig block #{} ke As-Mined?", g.no),
            format!("{} di RL {} – {}. Bentuknya disalin menjadi poligon as-mined di flitch yang sama, lalu dig block-nya dihapus.", if g.ket.is_empty() { "-" } else { &g.ket }, fmt(b[0]), fmt(b[1])),
            "Pindahkan".into(),
            Box::new(move |a| {
                let off = a.v.area.off;
                let p: Vec<[f64; 3]> = g.titik.iter().map(|q| [q[0] + off[0], q[1] + off[1], q[2]]).collect();
                let baru = id_baru();
                let sumber = format!("dig block #{}", g.no);
                if a.tb.am.tambah(&p, &format!("Dari {sumber}"), &Bawaan { b: Some(b), sumber, ..Default::default() }, b, baru.clone()).is_none() {
                    a.kabar("Poligon yang sama persis sudah ada di As-Mined flitch ini. Dig block tidak diubah.", true);
                    return;
                }
                a.hapus_string(&BTreeSet::from([g.id.clone()]));
                a.kabar(format!("Dig block #{} menjadi poligon as-mined.", g.no), false);
                a.poligon_baru(vec![baru]);
            }),
        ));
    }

    // ---------- impor ----------
    pub fn pilih_boundary(&mut self) {
        let f = pilih("Pilih boundary as-mined", "Boundary", &["str", "dxf", "csv", "txt"]);
        self.impor_boundary(f);
    }
    pub fn impor_boundary(&mut self, f: Vec<PathBuf>) {
        if f.is_empty() || self.v.blok.is_none() {
            return;
        }
        self.latar(format!("Membaca {}…", nama(&f[0])), move || {
            let isi: Vec<_> = f.iter().map(|p| (nama(p), baca(p))).collect();
            Box::new(move |a: &mut App| {
                let b = a.bangku();
                let (mut teks, mut awas, mut baru) = (vec![], false, vec![]);
                for (n, isi) in isi {
                    match isi {
                        Ok(isi) => {
                            let h = a.tb.am.impor_boundary(&isi, &n, true, b, &mut id_baru);
                            baru.extend(h.baru.iter().map(|&i| a.tb.am.data.poligon[i].id.clone()));
                            awas |= h.awas;
                            teks.push(h.teks);
                        }
                        Err(e) => {
                            awas = true;
                            teks.push(format!("{n}: {e}"));
                        }
                    }
                }
                (a.tb.pesan_poligon, a.tb.pesan_awas) = (teks.join("\n"), awas);
                a.kabar(teks.join("\n"), awas);
                if !baru.is_empty() {
                    a.poligon_baru(baru);
                }
            })
        });
    }
    pub fn pilih_pickup(&mut self, atap: bool) {
        let f = pilih(if atap { "Pilih pick-up atap" } else { "Pilih pick-up lantai" }, "Titik pick-up", &["csv", "txt", "str", "dxf"]);
        self.impor_pickup(f, atap);
    }
    pub fn impor_pickup(&mut self, f: Vec<PathBuf>, atap: bool) {
        if f.is_empty() || self.v.blok.is_none() {
            return;
        }
        self.latar(format!("Membaca {}…", nama(&f[0])), move || {
            let isi: Vec<_> = f.iter().map(|p| (nama(p), baca(p))).collect();
            Box::new(move |a: &mut App| {
                let (mut n, mut galat) = (0, vec![]);
                for (nm, isi) in isi {
                    match isi.and_then(|isi| a.tb.am.impor_titik(&isi, &nm, true, atap)) {
                        Ok(k) => n += k,
                        Err(e) => galat.push(format!("{nm}: {e}")),
                    }
                }
                if n > 0 {
                    a.titik_berubah();
                    a.kabar(format!("{} titik {} ditambahkan.", js::ribuan(n), if atap { "atap" } else { "lantai" }), false);
                }
                galat.into_iter().for_each(|e| a.kabar(e, true));
            })
        });
    }
    /// Titik atau setelan lantai / atap berubah
    pub fn titik_berubah(&mut self) {
        self.tambang_berubah();
        self.hitung_otomatis(self.bangku());
    }
    pub fn hapus_titik_pickup(&mut self, atap: bool) {
        let n = if atap { self.tb.am.data.atap.len() } else { self.tb.am.data.lantai.len() };
        let apa = if atap { "atap" } else { "lantai" };
        self.dialog = Some(Dialog::Tanya(
            format!("Hapus {} titik {apa}?", js::ribuan(n)),
            format!("Berkas aslinya tidak berubah. Poligon yang dihitung lagi memakai RL {} flitch.", if atap { "atas" } else { "bawah" }),
            "Hapus titik".into(),
            Box::new(move |a| {
                let d = &mut a.tb.am.data;
                if atap { d.atap.clear() } else { d.lantai.clear() }
                a.titik_berubah();
            }),
        ));
    }
    pub fn pilih_sampel(&mut self, channel: bool, k: Isi) {
        if let Some(p) = rfd::FileDialog::new().set_title(tr(format!("Pilih {} {}", k.label().to_lowercase(), if channel { "channel" } else { "bor grade control" }))).add_filter("CSV / teks", &["csv", "txt", "tsv"]).pick_file() {
            self.impor_sampel(channel, k, p);
        }
    }
    pub fn impor_sampel(&mut self, channel: bool, k: Isi, p: PathBuf) {
        self.latar(format!("Membaca {}…", nama(&p)), move || {
            let (n, isi) = (nama(&p), baca(&p));
            Box::new(move |a: &mut App| {
                let jam = waktu::iso(waktu::sekarang())[..16].replace('T', " ");
                let d = &mut a.tb.am.data;
                let s = if channel { &mut d.channel } else { &mut d.bor };
                match isi.and_then(|i| s.impor(k, &n, &String::from_utf8_lossy(&i), &jam)) {
                    Ok(t) => a.kabar(t, false),
                    Err(e) => a.kabar(if e.starts_with(&n) { e } else { format!("{n}: {e}") }, true),
                }
                a.sampel_berubah();
            })
        });
    }
    /// Data sampel atau panjang kompositnya berubah
    pub fn sampel_berubah(&mut self) {
        let t = &mut self.tb;
        t.sampel = Arc::new(sampel::susun(&mut t.am.data, &t.am.par));
        self.tambang_berubah();
    }
    pub fn samakan_kelas(&mut self) {
        let Some(m) = self.v.model().cloned() else { return };
        let t = &mut self.tb;
        if impor::pakai_kelas_model(&m, &t.am.par.attr, &mut t.am.reg, &mut t.am.data) {
            let s = format!("Batas kelas disamakan: {}.", t.am.reg.sumber_kelas);
            self.tambang_berubah();
            self.kabar(s, false);
        } else {
            self.kabar("Block model ini tidak membawa aturan kelas untuk atribut kadar yang dipakai.", true);
        }
    }

    // ---------- gambar ----------
    fn perbarui_titik(&mut self) {
        let (b, t) = (self.bangku(), &self.tb);
        let k = format!("{}|{b:?}|{}", t.versi, t.tampil);
        if t.titik.0 == k {
            return;
        }
        let d = &t.am.data;
        let mut o = vec![];
        let z2 = |v: f64| js::to_fixed(v, 2);
        let beda = |v: f64, r: f64| format!("{}{}", if v >= r { "+" } else { "" }, z2(v - r));
        if d.tampil_lantai {
            for q in d.lantai_dekat(b) {
                let z = q.p[2];
                let (w, kat) = letak_z(z, b);
                let nama = [&q.id, &q.kode].into_iter().filter(|s| !s.is_empty()).cloned().collect::<Vec<_>>().join(" ");
                let ket = format!("Pick-up lantai {nama}\n{}{kat}", if z.is_finite() { format!("Z {} · {} m dari RL bawah\n", z2(z), beda(z, b[1])) } else { String::new() });
                o.push(Penanda { p: [q.p[0], q.p[1]], z, warna: w, atap: false, label: if d.label { nama } else { String::new() }, ket });
            }
        }
        if d.tampil_atap {
            for q in d.atap_dekat(b) {
                let z = q.p[2];
                let ket = format!("Pick-up atap {}\n{}\n{}", q.id, q.berkas, if z.is_finite() { format!("Z {} · {} m dari RL atas", z2(z), beda(z, b[0])) } else { "tanpa Z".into() });
                let label = if d.label { format!("{} {}", q.id, if z.is_finite() { z2(z) } else { String::new() }).trim().to_string() } else { String::new() };
                o.push(Penanda { p: [q.p[0], q.p[1]], z, warna: UNGU, atap: true, label, ket });
            }
        }
        self.tb.titik = (k, o);
    }
    /// Poligon as-mined tampil di plan flitch aktif
    pub fn plan_tambang(&self) -> bool {
        self.tb.tampil && self.v.dua_d && self.flitch_aktif()
    }
    fn perbarui_gambar(&mut self, m: &Arc<Model>) {
        let (b, off, dua_d) = (self.bangku(), self.v.area.off, self.v.dua_d);
        let g = &self.tb.tiga_d;
        let tampil = if dua_d { self.plan_tambang() } else { g.on };
        let k = if !tampil {
            String::new()
        } else if dua_d {
            format!("2|{b:?}|{}|{}|{:?}|{off:?}|{:?}", self.tb.versi, self.tb.versi_hasil, self.v.kunci_model(), self.dig.edit.as_ref().and_then(|e| e.am.as_ref()))
        } else {
            format!("3|{}|{}|{:?}|{off:?}|{}{}{}{}|{}|{}", self.tb.versi, self.tb.versi_hasil, self.v.kunci_model(), g.db, g.am, g.dalam, g.sel, self.dig.versi, self.sp.versi_ruj)
        };
        if self.tb.menggambar || self.tb.gambar.kunci == k {
            return;
        }
        if k.is_empty() {
            self.tb.gambar = Gambar::default();
            return;
        }
        // garis digambar dari register; harus sudah sesuai keadaan sekarang
        self.tb.menggambar = true;
        let t = &self.tb;
        let sedang = self.dig.edit.as_ref().and_then(|e| e.am.clone());
        let garis: Vec<(Rinci, Vec<P2>)> = t.rinci.iter().filter(|r| r.aktif && Some(&r.id) != sedang.as_ref()).filter_map(|r| Some((r.clone(), t.am.data.poligon[t.cari(&r.id)?].titik.clone()))).collect();
        let kls: Vec<Kelas> = bm_core::pilih::kelas_atribut(m, &self.v.atur, &t.am.par.attr);
        let nomor = self.nomor;
        let (hasil, sampel, kisi, attr) = (t.hasil.clone(), t.sampel.clone(), t.kisi, t.am.par.attr.clone());
        if dua_d {
            let komposit = t.am.par.komposit;
            self.kerja.terpisah(move |_| {
                let o = gambar_2d(k, b, off, kisi, hasil.iter().find(|h| sama(h.b, b)), &kls, &attr, &garis, &sampel, komposit);
                Box::new(move |a: &mut App| a.pasang_gambar(nomor, o))
            });
            return;
        }
        let (db, on) = (g.db, [g.am, g.dalam, g.sel]);
        let dig: Vec<(Vec<P2>, [f64; 2], [u8; 3])> = self.dig.l.iter().filter(|g| db && g.tutup && g.induk.is_none()).filter_map(|g| Some((g.cincin(off), g.db?, rgb(&g.warna)))).collect();
        let (am, surpac, mesh) = (t.am.clone(), self.dig.s.surpac, self.mesh());
        self.kerja.terpisah(move |_| {
            let o = gambar_3d(k, off, kisi, &hasil, &kls, &am, surpac, &mesh, &garis, &dig, on);
            Box::new(move |a: &mut App| a.pasang_gambar(nomor, o))
        });
    }
    fn pasang_gambar(&mut self, nomor: u64, g: Gambar) {
        if self.nomor == nomor {
            self.tb.menggambar = false;
            self.tb.gambar = g;
        }
    }
    pub fn ruas_tambang(&self, asal: P3) -> impl Iterator<Item = Ruas> + '_ {
        let t = move |p: P3| -> [f32; 3] { std::array::from_fn(|k| (p[k] - asal[k]) as f32) };
        self.tb.gambar.ruas.iter().map(move |(s, w, l)| Ruas { a: t(s[0]), b: t(s[1]), warna: *w, tebal: *l })
    }
    /// `am3Toggle`: prisma dig block, poligon, dan block model as-mined di 3D
    pub fn setel_3d_hasil(&mut self, on: bool) {
        if on == self.tb.tiga_d.on {
            return;
        }
        if on && self.v.blok.is_none() {
            self.kabar("Import block model dulu.", true);
            return;
        }
        self.tb.tiga_d.on = on;
        if on {
            if self.tb.hasil.is_empty() && !self.tb.flitch_aktif().is_empty() {
                self.hitung_semua();
            }
            if self.v.dua_d {
                self.buka_2d(false);
            }
            self.tb.tiga_d.semula = Some([self.v.tampak, self.v.say.potong]);
            (self.v.tampak, self.v.say.potong) = (self.tb.tiga_d.gc, false);
            self.zoom_poligon(true);
        } else if let Some([t, p]) = self.tb.tiga_d.semula.take() {
            (self.v.tampak, self.v.say.potong) = (t, p);
        }
        self.tampilan_berubah();
    }
    pub fn setel_konteks_gc(&mut self, on: bool) {
        self.tb.tiga_d.gc = on;
        if self.tb.tiga_d.on {
            self.v.tampak = on;
        }
    }
    /// `AMN.zoom`: ke poligon flitch aktif (bila kosong: semua), atau semua flitch
    pub fn zoom_poligon(&mut self, semua: bool) {
        let (b, off) = (self.bangku(), self.v.area.off);
        let l: Vec<&Poligon> = self.tb.am.data.poligon.iter().filter(|x| x.aktif && (semua || x.di_flitch(b))).collect();
        if l.is_empty() {
            if semua { self.kabar("Belum ada poligon as-mined.", true) } else { self.zoom_poligon(true) }
            return;
        }
        let mut k = [f64::MAX, f64::MIN, f64::MAX, f64::MIN, f64::MAX, f64::MIN];
        for x in l {
            let q = x.batas();
            k = [k[0].min(q[0]), k[1].max(q[1]), k[2].min(q[2]), k[3].max(q[3]), k[4].min(x.b[1] - 0.5), k[5].max(x.b[0] + 0.5)];
        }
        let (layar, zx) = (self.v.layar, self.v.zx);
        self.v.paskan[self.v.dua_d as usize] = false;
        if self.v.dua_d {
            let m = [5.0_f64.max((k[1] - k[0]) * 0.35), 5.0_f64.max((k[3] - k[2]) * 0.35)];
            self.v.p2.muat([k[0] - m[0], k[1] + m[0], k[2] - m[1], k[3] + m[1]], layar, zx);
        } else {
            self.v.kam.muat([k[0] - off[0], k[1] - off[0], k[2] - off[1], k[3] - off[1], k[4], k[5]], layar, zx);
        }
    }
    /// Satuan kadar as-mined, dengan spasi di depannya
    pub(crate) fn satuan_am(&self) -> String {
        lembar::berspasi(&self.tb.am.par.attr, &self.v.atur.satuan())
    }
    /// Poligon di bawah kursor plan; `q` = E N lapangan
    pub fn keterangan_poligon(&self, q: P2) -> Option<String> {
        let b = self.bangku();
        let x = self.tb.am.data.di_flitch(b).filter(|x| x.aktif && dalam(&x.titik, q[0], q[1])).min_by(|a, b| luas(&a.titik).total_cmp(&luas(&b.titik)))?;
        let r = self.tb.rinci(&x.id)?;
        let isi = if r.ada { format!("{} t @ {}{} · {} → {}", js::to_fixed(r.ton, 1), register::f(r.ga, 3), self.satuan_am(), r.ore, if r.lokasi.is_empty() { &r.tujuan } else { &r.lokasi }) } else { "belum dihitung".into() };
        Some(format!("{}\n{isi}{}", r.kode, if r.terkunci { "\nterkunci: sudah dilaporkan" } else { "" }))
    }

    // ---------- periode ----------
    fn perbarui_periode(&mut self) {
        let k = format!("{:?}|{}", self.tb.periode, self.tb.kunci_rinci);
        if !self.tb.jendela_periode || self.tb.laporan.as_ref().is_some_and(|l| l.0 == k) {
            return;
        }
        let a = self.tb.periode.clone();
        self.tb.laporan = self.dengan_am(|h| h.periode_laporan(&a)).map(|l| (k, l));
    }
    pub fn buka_periode(&mut self, r: Option<periode::Rentang>) {
        if let Some(r) = r {
            self.tb.periode.rentang = r;
        }
        self.tb.jendela_periode = true;
    }
    /// Flitch yang masih punya poligon aktif belum dihitung
    pub fn belum_dihitung(&self) -> Vec<[f64; 2]> {
        let mut l: Vec<[f64; 2]> = vec![];
        for r in self.tb.rinci.iter().filter(|r| r.aktif && !r.ada) {
            if !l.iter().any(|b| sama(*b, r.b)) {
                l.push(r.b);
            }
        }
        l
    }
    pub fn hitung_belum(&mut self) {
        let l = self.belum_dihitung();
        if l.is_empty() {
            self.kabar("Semua poligon as-mined sudah dihitung.", false);
        }
        l.into_iter().for_each(|b| self.hitung_flitch(b));
    }
    pub fn ekspor_periode(&mut self) {
        let a = self.tb.periode.clone();
        self.ekspor_tambang(|h| {
            let l = h.periode_laporan(&a);
            (l.total.n > 0).then(|| vec![h.periode_csv(&l)])
        });
    }

    // ---------- ekspor ----------
    pub fn ekspor_tambang(&mut self, f: impl FnOnce(&Konteks) -> Option<Vec<ekspor::Hasil>>) {
        match self.dengan_am(f).flatten().filter(|h| !h.is_empty()) {
            Some(h) => self.simpan_hasil(h),
            None => self.kabar("Belum ada hasil as-mined untuk diekspor. Hitung flitch-nya dulu.", true),
        }
    }
    /// Report rekonsiliasi (PDF)
    pub fn ekspor_rekon(&mut self) {
        let p = self.cetak.tata.perusahaan.clone();
        self.ekspor_tambang(|h| (!h.hasil.is_empty()).then(|| vec![cetak::report(h, &p)]));
    }
    pub fn ekspor_mdl(&mut self) {
        if !self.dengan_am(|h| h.bisa_mdl()).unwrap_or(false) {
            self.kabar("Block model as-mined (.mdl) hanya bisa dibuat bila block model-nya dibuka dari file .mdl. Untuk block model CSV pakai Sub-blok semua flitch (CSV).", true);
            return;
        }
        self.ekspor_tambang(|h| h.mdl().map(|m| vec![m]));
    }
    /// Nomor string yang dipakai lebih dari satu warna ditanyakan dulu, seperti ekspor dig block.
    pub fn ekspor_garis_tambang(&mut self, dxf: bool) {
        let kerjakan = move |a: &mut App| a.ekspor_tambang(|h| if dxf { h.dxf().map(|d| vec![d]) } else { Some(h.str()) });
        let c = self.dengan_am(register::bentrok).unwrap_or_default();
        if c.is_empty() {
            return kerjakan(self);
        }
        let t: Vec<String> = c.iter().map(|(n, w)| format!("String {n}: {}", w.iter().map(|(c, n)| format!("{c} ({n})")).collect::<Vec<_>>().join(", "))).collect();
        self.dialog = Some(Dialog::Pilih(
            "Satu nomor string dipakai lebih dari satu warna".into(),
            format!("Surpac mewarnai string menurut nomornya, jadi warnanya akan sama di sana.\n\n{}", t.join("\n")),
            vec![
                ("Beri nomor baru, lalu ekspor".into(), Box::new(move |a: &mut App| {
                    let (id, warna) = a.dengan_am(register::perbaikan).unwrap_or_default();
                    for (n, w) in warna {
                        a.tb.am.setel_nomor(n, &w);
                    }
                    let n = id.len();
                    for (id, no) in id {
                        if let Some(i) = a.tb.cari(&id) {
                            a.tb.am.data.poligon[i].no = Some(no);
                        }
                    }
                    a.tambang_berubah();
                    a.kabar(format!("{n} poligon diberi nomor string baru agar warnanya sama di Surpac."), false);
                    kerjakan(a);
                })),
                ("Ekspor apa adanya".into(), Box::new(kerjakan)),
            ],
        ));
    }

    // ---------- register, kunci, Excel ----------
    /// Poligon yang akan dilaporkan; ditambah waktu laporannya keluar
    fn dilaporkan(&self) -> Vec<(String, String, f64)> {
        self.dengan_am(|h| h.register(&self.tb.saring).iter().map(|i| (i.x.hari_shift(), i.x.id.clone(), i.ton)).collect()).unwrap_or_default()
    }
    pub(crate) fn kunci_sesudah(&mut self, l: &[(String, String, f64)], s: &Saring, lewat: &str) {
        // angka yang dikunci harus angka yang dilaporkan: berkasnya ditulis di latar, tonasenya bisa berganti di tengahnya
        let kini: HashMap<String, f64> = self.dilaporkan().into_iter().map(|q| (q.1, q.2)).collect();
        let (tetap, beda): (Vec<_>, Vec<_>) = l.iter().cloned().partition(|q| kini.get(&q.1) == Some(&q.2));
        if !beda.is_empty() {
            self.kabar(format!("{} poligon berubah tonasenya selagi laporan ditulis, jadi tidak dikunci. Kirim ulang laporannya.", beda.len()), true);
        }
        let n = self.tb.am.kunci_laporan(s, &tetap, lewat, waktu::sekarang());
        if n > 0 {
            self.bekukan_terkunci();
            self.tambang_berubah();
            self.kabar(format!("{n} poligon terkunci: laporannya sudah {lewat}, jadi tidak dihitung ulang dan tidak bisa diedit sampai kuncinya dibuka."), false);
        }
    }
    /// `true` = tonase masih dihitung, jadi laporan belum boleh keluar
    fn tolak_selagi_hitung(&mut self) -> bool {
        let ya = self.tb.jalan.is_some() || !self.tb.antre.is_empty() || self.lp.menunggu_batas();
        if ya {
            self.kabar("Tonase poligon masih dihitung. Tunggu selesai, lalu ulangi laporannya.", true);
        }
        ya
    }
    /// Teks untuk ditempel ke Excel; `None` = tidak ada baris
    pub fn salin_register(&mut self) -> Option<String> {
        if self.tolak_selagi_hitung() {
            return None;
        }
        let s = self.tb.saring.clone();
        let t = self.dengan_am(|h| {
            let l = h.register(&s);
            (!l.is_empty()).then(|| (h.register_tempel(&l), l.len()))
        });
        let Some((t, n)) = t.flatten() else {
            self.kabar("Tidak ada poligon di cakupan ini yang sudah dihitung dan dicentang.", true);
            return None;
        };
        self.kabar(format!("{n} baris disalin. Tempel di kolom Kode pada sheet register Excel."), false);
        let l = self.dilaporkan();
        self.kunci_sesudah(&l, &s, "disalin ke Excel");
        Some(t)
    }
    pub fn register_csv(&mut self) {
        if self.tolak_selagi_hitung() {
            return;
        }
        let s = self.tb.saring.clone();
        let h = self.dengan_am(|h| {
            let l = h.register(&s);
            (!l.is_empty()).then(|| h.register_csv(&l))
        });
        let Some(h) = h.flatten() else {
            self.kabar("Tidak ada poligon di cakupan ini yang sudah dihitung dan dicentang.", true);
            return;
        };
        let l = self.dilaporkan();
        // baru terkunci sesudah berkasnya benar-benar tersimpan
        self.simpan_hasil_lalu(vec![h], Box::new(move |a| a.kunci_sesudah(&l, &s, "diekspor ke CSV")));
    }
    pub fn laporan_csv(&mut self) {
        let s = self.tb.saring.clone();
        self.ekspor_tambang(|h| Some(vec![h.laporan_csv(&s)]));
    }
    pub fn tanya_buka_kunci(&mut self, k: &str) {
        let k = k.to_string();
        self.dialog = Some(Dialog::Tanya(
            format!("Buka kunci {}?", k.replace('|', " ")),
            "Poligon hari itu akan bisa diedit dan DIHITUNG ULANG pada Hitung berikutnya, sehingga angka yang sudah dilaporkan dapat berubah.".into(),
            "Buka kunci".into(),
            Box::new(move |a| {
                if a.tb.am.buka_kunci(&k, waktu::sekarang()) {
                    a.tambang_berubah();
                }
            }),
        ));
    }
    pub fn pilih_workbook(&mut self) {
        let lama = PathBuf::from(&self.tb.am.reg.xl_berkas);
        let mut d = rfd::FileDialog::new().set_title(tr("Pilih workbook register as-mined")).add_filter("Workbook Excel", &["xlsx", "xlsm"]);
        if let Some(p) = lama.parent().filter(|p| p.is_dir()) {
            d = d.set_directory(p);
        }
        if let Some(p) = d.pick_file() {
            self.pakai_workbook(p);
        }
    }
    pub fn pakai_workbook(&mut self, p: PathBuf) {
        let r = &mut self.tb.am.reg;
        (r.xl_berkas, r.xl_sheet) = (p.to_string_lossy().into_owned(), String::new());
        self.tambang_berubah();
        self.kirim_excel(false);
    }
    pub fn tanya_kirim_excel(&mut self) {
        let Some(r) = self.tb.xl.rencana.as_ref().filter(|_| !self.tb.xl.selesai) else { return };
        let (b, u, s) = (r.baru(), r.diperbarui(), r.sheet.clone());
        let lama = self.dengan_am(|h| h.register(&self.tb.saring).iter().filter(|i| i.lama).count()).unwrap_or(0);
        let mut t = String::new();
        if lama > 0 {
            t += &format!("{lama} poligon dihitung dengan metode atau aturan SG lama dan perlu dihitung ulang.\n\n");
        }
        t += "Salinan cadangan dibuat dulu di folder _backup_gcex. Pastikan workbook sudah ditutup di Excel.";
        let judul = format!("Tulis {b} baris baru{} ke {} (sheet {s})?", if u > 0 { format!(" dan perbarui {u} baris") } else { String::new() }, nama(std::path::Path::new(&self.tb.am.reg.xl_berkas)));
        self.dialog = Some(Dialog::Tanya(judul, t, "Tulis ke workbook".into(), Box::new(|a| a.kirim_excel(true))));
    }
    /// `tulis` = false: hanya memeriksa, berkas tidak diubah
    pub fn kirim_excel(&mut self, tulis: bool) {
        if tulis && self.tolak_selagi_hitung() {
            return;
        }
        let s = self.tb.saring.clone();
        let Some((kepala, baris)) = self.dengan_am(|h| (h.judul(), h.baris(&h.register(&s)))) else { return };
        let r = &self.tb.am.reg;
        if r.xl_berkas.is_empty() || baris.is_empty() || self.tb.xl.sibuk {
            return;
        }
        let (p, sheet, perbarui) = (PathBuf::from(&r.xl_berkas), r.xl_sheet.clone(), r.xl_perbarui);
        let kode: HashMap<String, String> = self.dengan_am(|h| h.register(&s).iter().map(|i| (i.x.id.clone(), i.kode.trim().to_string())).collect()).unwrap_or_default();
        let mut l = self.dilaporkan();
        self.tb.xl = Excel { sibuk: true, rencana: self.tb.xl.rencana.take(), ..Default::default() };
        self.latar(if tulis { "Menulis ke workbook…" } else { "Memeriksa workbook…" }.into(), move || {
            let h = xlsx::kirim(&p, &xlsx::Kirim { kepala: &kepala, baris: &baris, sheet: &sheet, kunci: "Kode Poligon GC", perbarui }, tulis, waktu::sekarang());
            Box::new(move |a: &mut App| {
                a.tb.xl.sibuk = false;
                match h {
                    Err(e) => a.tb.xl.galat = e,
                    Ok(h) => {
                        if a.tb.am.reg.xl_sheet != h.sheet {
                            a.tb.am.reg.xl_sheet = h.sheet.clone();
                            a.tambang_berubah();
                        }
                        if tulis {
                            a.kabar(format!("{} baris ditulis ke {}.", h.baru() + h.diperbarui(), nama(&p)), false);
                            // baris yang dilewati (kodenya sudah ada di workbook) tidak ditulis, jadi tidak dikunci
                            l.retain(|q| h.baris.iter().any(|b| kode.get(&q.1).is_some_and(|k| k == b.kode.trim())));
                            a.kunci_sesudah(&l, &s, "dikirim ke workbook");
                        }
                        (a.tb.xl.rencana, a.tb.xl.selesai) = (Some(h), tulis);
                    }
                }
            })
        });
    }
    /// Rencana lawan aktual flitch `b`
    pub fn aktual(&self, b: [f64; 2]) -> Option<Gabung> {
        self.dengan_am(|h| {
            let mut g = Gabung::default();
            h.semua().iter().filter(|i| i.x.di_flitch(b)).filter_map(|i| Some((i, i.st()?))).for_each(|(i, s)| g.tambah_aktual(i.ton, i.ga, i.luas, i.bcm, s.el.iter().map(|(k, v)| (k.as_str(), *v, s.elw.get(k).copied().filter(|w| *w != 0.0).unwrap_or(f64::NAN)))));
            (g.n > 0).then_some(g)
        })
        .flatten()
    }
    /// Halaman layout as-mined; disusun di latar oleh `ui_lembar`
    pub fn nama_layout_tambang(&self) -> String {
        let (s, b) = (self.tb.am.reg.ly_semua, self.bangku());
        self.dengan_am(|h| cetak::nama_layout(h, s, b)).unwrap_or_else(|| "AsMined_Layout.pdf".into())
    }

    // ---------- mode kerja ----------
    /// `keMode`: 0 = dig block, 1 = as-mined
    pub fn ke_mode(&mut self, k: usize) {
        if self.proyek.is_none() {
            return;
        }
        if self.tb.ingat.iter().all(|t| t.is_empty())
            && let Ok(v) = serde_json::from_str::<Value>(kunci(&self.pref).teks("gcex_bm_mode"))
        {
            self.tb.ingat = [0, 1].map(|i| v["panel"][i].as_str().unwrap_or("").to_string());
            self.tb.ingat_tampil = v["tampil"].as_bool().unwrap_or(true);
        }
        if let Some(m) = mode_dari(&self.pilih).filter(|m| *m != k) {
            self.tb.ingat[m] = self.pilih.clone();
        }
        if k == 0 {
            self.tb.ingat_tampil |= self.tb.tampil;
            self.tb.tampil = false;
        } else {
            self.tb.tampil = self.tb.ingat_tampil;
        }
        for (i, n) in [(0, "dig"), (1, "am"), (1, "reg")] {
            let buka = i == k && n != "reg";
            self.setel_cabang(n, buka);
        }
        self.tb.nol = false;
        let t = self.tb.ingat[k].clone();
        let ada = !t.is_empty() && self.simpul().iter().any(|s| s.cari(&t).is_some());
        self.pilih = if ada { t } else { ["dig.auto", "am.3"][k].into() };
        kunci(&self.pref).setel("gcex_bm_mode", json!(json!({"panel": self.tb.ingat, "tampil": self.tb.ingat_tampil}).to_string()));
    }
    /// `nolDanSimpan`: project disimpan, alat dilepas, tampilan dikosongkan
    pub fn nol_dan_simpan(&mut self) {
        if self.proyek.is_none() || self.sibuk.is_some() {
            return;
        }
        self.lepas_dig();
        self.v.alat = crate::tampil::Alat::Tidak;
        self.simpan(true, "nol & simpan");
        self.tb.nol = true;
    }
}
pub fn mode_dari(id: &str) -> Option<usize> {
    match id.split('.').next().unwrap_or("") {
        "dig" => Some(0),
        "am" | "reg" => Some(1),
        _ => None,
    }
}
pub const UNGU: Color32 = Color32::from_rgb(0x70, 0x48, 0xe8);
/// Kelompok titik lantai menurut letaknya terhadap flitch (`AMPC`)
pub const LETAK: [(Color32, &str); 5] = [
    (Color32::from_rgb(0x19, 0x71, 0xc2), "di bawah RL bawah"),
    (Color32::from_rgb(0x2f, 0x9e, 0x44), "sekitar RL bawah (± 0,3 m)"),
    (Color32::from_rgb(0xf0, 0x8c, 0x00), "di dalam flitch"),
    (Color32::from_rgb(0xc2, 0x18, 0x5b), "di atas RL atas"),
    (Color32::from_rgb(0x86, 0x8e, 0x96), "tanpa Z"),
];
pub fn letak_z(z: f64, b: [f64; 2]) -> (Color32, &'static str) {
    LETAK[if !z.is_finite() {
        4
    } else if z < b[1] - 0.3 {
        0
    } else if z <= b[1] + 0.3 {
        1
    } else if z <= b[0] {
        2
    } else {
        3
    }]
}

fn penuh(w: [u8; 3]) -> [u8; 4] {
    [w[0], w[1], w[2], 255]
}
fn cincin(o: &mut Vec<([P3; 2], [u8; 4], f32)>, p: &[P2], z: f64, w: [u8; 4], tebal: f32) {
    for i in 0..p.len() {
        let (a, b) = (p[i], p[(i + 1) % p.len()]);
        o.push(([[a[0], a[1], z], [b[0], b[1], z]], w, tebal));
    }
}
/// Plan flitch `b`: sub-blok per kolom, poligon, dan data sampel (`amTraces2D`)
#[allow(clippy::too_many_arguments)]
fn gambar_2d(kunci: String, b: [f64; 2], off: P2, kisi: Kisi, h: Option<&Hasil>, kls: &[Kelas], attr: &str, garis: &[(Rinci, Vec<P2>)], sampel: &Sampel, komposit: f64) -> Gambar {
    let mut o = Gambar { kunci, ..Default::default() };
    // di atas komposit block model, di bawah garis string
    let z = b[0] + 0.02;
    let lokal = |p: P2| [p[0] - off[0], p[1] - off[1]];
    if let Some(h) = h {
        let mut kol = std::collections::BTreeMap::<(i32, i32), (f64, f64, bool)>::new();
        for c in &h.sel {
            let q = kol.entry((c.i[0], c.i[1])).or_insert((0.0, 0.0, false));
            if c.g.is_finite() {
                q.0 += c.g * c.t;
                q.1 += c.t;
            }
            q.2 |= c.est;
        }
        let asal = [kisi.o[0] - off[0], kisi.o[1] - off[1], z];
        let mut isi = [vec![], vec![]];
        let mut leg = std::collections::BTreeMap::<(bool, usize), usize>::new();
        for ((i, j), (g, t, est)) in &kol {
            let v = if *t != 0.0 { g / t } else { f64::NAN };
            let k = kls.iter().position(|k| k.memuat(v));
            *leg.entry((!est, k.unwrap_or(usize::MAX))).or_default() += 1;
            let w = k.map_or([0x99; 3], |k| rgb(&kls[k].col));
            let (x, y) = (*i as f64 * kisi.d[0], *j as f64 * kisi.d[1]);
            let q = [[x, y], [x + kisi.d[0], y], [x + kisi.d[0], y + kisi.d[1]], [x, y + kisi.d[1]]];
            isi[*est as usize].extend([0, 1, 2, 0, 2, 3].map(|n| TitikGpu { pos: [q[n][0] as f32, q[n][1] as f32, 0.0], warna: penuh(w) }));
            if kol.len() <= BATAS_TEPI {
                let q = q.map(|p| [p[0] + asal[0], p[1] + asal[1]]);
                let (w, t) = if *est { ([0x1a, 0x1a, 0x1a, 255], 0.8) } else { ([0x7a, 0x7a, 0x7a, 160], 0.6) };
                cincin(&mut o.ruas, &q, z, w, t);
            }
        }
        for (isi, op) in isi.into_iter().zip([0.55, 0.9]).filter(|q| !q.0.is_empty()) {
            o.muka.push((versi(), Arc::new(IsiLapis { asal, segitiga: isi, tekstur: None }), op));
        }
        for ((warisan, k), n) in leg {
            let c = kls.get(k);
            o.legenda.push((format!("Sub-blok {} {attr} {} ({})", if warisan { "warisan GC" } else { "data baru" }, c.map_or("?".into(), Kelas::label), js::ribuan(n)), c.map_or([0x99; 3], |c| rgb(&c.col))));
        }
    }
    let mut leg: Vec<(String, [u8; 3], usize)> = vec![];
    for (r, p) in garis.iter().filter(|q| sama(q.0.b, b)) {
        let (w, p) = (rgb(&r.warna), p.iter().map(|q| lokal(*q)).collect::<Vec<_>>());
        cincin(&mut o.ruas, &p, z, [20, 22, 26, 255], 5.0);
        cincin(&mut o.ruas, &p, z, penuh(w), 3.0);
        let n = format!("As-mined {} · str {}", r.jenis, r.no);
        match leg.iter_mut().find(|l| l.0 == n && l.1 == w) {
            Some(l) => l.2 += 1,
            None => leg.push((n, w, 1)),
        }
    }
    o.legenda.extend(leg.into_iter().map(|(n, w, k)| (format!("{n} ({k})"), w)));
    let (lo, hi) = (b[1] - 3.0, b[0] + 3.0);
    let di = |z: f64| z >= lo && z <= hi;
    let l: Vec<_> = sampel.lubang.iter().filter(|l| l.lintas.iter().any(|q| di(q[3]))).collect();
    for q in l.iter().flat_map(|l| l.lintas.windows(2)) {
        let t = |p: [f64; 4]| [p[1] - off[0], p[2] - off[1], z];
        o.ruas.push(([t(q[0]), t(q[1])], [0x11, 0x11, 0x11, 255], 1.8));
    }
    if !l.is_empty() {
        o.legenda.push((format!("Bor / channel ({})", l.len()), [0x11; 3]));
    }
    let mut n = 0;
    for c in sampel.komposit.iter().filter(|c| di(c.p[2])) {
        let p = [c.p[0] - off[0], c.p[1] - off[1], z];
        o.ruas.extend([([p, p], [0x11, 0x11, 0x11, 255], 7.0), ([p, p], [0xff, 0xd4, 0, 255], 5.0)]);
        n += 1;
    }
    if n > 0 {
        o.legenda.push((format!("Komposit {} m ({n})", js::angka(komposit)), [0xff, 0xd4, 0]));
    }
    o
}
/// Garis tegak dan dua cincin sebuah prisma; `putus` = garis putus-putus
fn prisma(o: &mut Vec<([P3; 2], [u8; 4], f32)>, p: &[P2], b: [f64; 2], w: [u8; 4], tebal: f32, putus: bool) {
    let mut l = vec![];
    b.iter().for_each(|z| cincin(&mut l, p, *z, w, tebal));
    l.extend(p.iter().map(|q| ([[q[0], q[1], b[0]], [q[0], q[1], b[1]]], w, tebal)));
    if !putus {
        o.extend(l);
        return;
    }
    for ([a, c], w, t) in l {
        let d: P3 = std::array::from_fn(|k| c[k] - a[k]);
        let n = ((d[0].hypot(d[1]).hypot(d[2]) / 1.0).ceil() as usize).clamp(1, 200) * 2 - 1;
        let s = |i: usize| -> P3 { std::array::from_fn(|k| a[k] + d[k] * i as f64 / n as f64) };
        o.extend((0..n).step_by(2).map(|i| ([s(i), s(i + 1)], w, t)));
    }
}
/// `am3Traces` dan `AMN.bmTraces`
#[allow(clippy::too_many_arguments)]
fn gambar_3d(kunci: String, off: P2, kisi: Kisi, hasil: &[Hasil], kls: &[Kelas], am: &AsMined, surpac: bool, mesh: &[Arc<Mesh>], garis: &[(Rinci, Vec<P2>)], dig: &[(Vec<P2>, [f64; 2], [u8; 3])], [poligon, model, sel]: [bool; 3]) -> Gambar {
    let mut o = Gambar { kunci, ..Default::default() };
    let lokal = |p: &[P2]| p.iter().map(|q| [q[0] - off[0], q[1] - off[1]]).collect::<Vec<P2>>();
    for (p, b, w) in dig {
        prisma(&mut o.ruas, &lokal(p), *b, penuh(*w), 2.5, true);
    }
    if !dig.is_empty() {
        o.legenda.push((format!("Dig block, rencana ({}, garis putus)", dig.len()), dig[0].2));
    }
    if poligon {
        for (r, p) in garis {
            prisma(&mut o.ruas, &lokal(p), r.b, penuh(rgb(&r.warna)), 4.0, false);
        }
        if let Some((r, _)) = garis.first() {
            o.legenda.push((format!("Poligon as-mined, aktual ({})", garis.len()), rgb(&r.warna)));
        }
    }
    let asal = [kisi.o[0] - off[0], kisi.o[1] - off[1], kisi.o[2]];
    let titik = |x: f64, y: f64, z: f64, w: [u8; 3]| TitikGpu { pos: [(x - off[0] - asal[0]) as f32, (y - off[1] - asal[1]) as f32, (z - asal[2]) as f32], warna: penuh(w) };
    let gelap = |w: [u8; 3], f: f64| w.map(|v| (v as f64 * f) as u8);
    let badan = |isi: &mut Vec<TitikGpu>, q: &[P2], t: &[[usize; 3]], atas: f64, bawah: f64, w: [u8; 3]| {
        for s in t {
            isi.extend([s[0], s[1], s[2]].map(|i| titik(q[i][0], q[i][1], atas, w)));
            isi.extend([s[0], s[2], s[1]].map(|i| titik(q[i][0], q[i][1], bawah, gelap(w, 0.55))));
        }
        for i in 0..q.len() {
            let (a, c) = (q[i], q[(i + 1) % q.len()]);
            // sisi tegak lebih gelap menurut arahnya, supaya bentuknya terbaca
            let d = [c[0] - a[0], c[1] - a[1]];
            let g = gelap(w, 0.7 + 0.15 * (d[0].abs() / d[0].hypot(d[1]).max(1e-9)));
            isi.extend([(a, bawah), (c, bawah), (c, atas), (a, bawah), (c, atas), (a, atas)].map(|(p, z)| titik(p[0], p[1], z, g)));
        }
    };
    if model {
        let l = blok3d::prisma(am, kisi, hasil, surpac, mesh);
        let mut isi = vec![];
        let mut leg: Vec<(String, [u8; 3], f64, usize, f64, f64)> = vec![];
        for q in &l {
            let k = if q.g.is_finite() { am.reg.kelas_untuk(q.g, &Default::default()) } else { None };
            let k = k.unwrap_or(&am.reg.waste);
            let w = rgb(&k.warna);
            badan(&mut isi, &q.q, &blok3d::segitiga(&q.q), q.atas, q.bawah, w);
            let i = leg.iter().position(|x| x.0 == k.kode).unwrap_or_else(|| {
                leg.push((k.kode.clone(), w, k.lo.unwrap_or(-1.0), 0, 0.0, 0.0));
                leg.len() - 1
            });
            let x = &mut leg[i];
            x.3 += 1;
            if q.t.is_finite() {
                x.4 += q.t;
                if q.g.is_finite() {
                    x.5 += q.t * q.g;
                }
            }
            if l.len() <= BATAS_TEPI {
                prisma(&mut o.ruas, &lokal(&q.q), [q.atas, q.bawah], [30, 30, 30, 140], 1.0, false);
            }
        }
        leg.sort_by(|a, b| b.2.total_cmp(&a.2));
        o.legenda.extend(leg.into_iter().map(|(k, w, _, n, t, m)| (format!("{MODEL_3D} {k} ({} blok{})", js::ribuan(n), if t > 0.0 { format!(" · {} t @ {}", fmt(t.round()), js::to_fixed(m / t, 2)) } else { String::new() }), w)));
        o.muka.push((versi(), Arc::new(IsiLapis { asal, segitiga: isi, tekstur: None }), 1.0));
    }
    if sel {
        let mut lihat = std::collections::HashMap::new();
        lihat.extend(hasil.iter().flat_map(|h| &h.sel).map(|c| (c.i, c)));
        let mut isi = vec![];
        let mut leg = std::collections::BTreeMap::<usize, usize>::new();
        for c in lihat.values() {
            let k = kelas_sel(kls, c.g);
            *leg.entry(k.and_then(|k| kls.iter().position(|q| std::ptr::eq(q, k))).unwrap_or(usize::MAX)).or_default() += 1;
            let a: P3 = std::array::from_fn(|k| kisi.o[k] + c.i[k] as f64 * kisi.d[k]);
            let (x, y) = (a[0] + kisi.d[0], a[1] + kisi.d[1]);
            badan(&mut isi, &[[a[0], a[1]], [x, a[1]], [x, y], [a[0], y]], &[[0, 1, 2], [0, 2, 3]], a[2] + kisi.d[2], a[2], k.map_or([0x99; 3], |k| rgb(&k.col)));
        }
        for (k, n) in leg {
            let c = kls.get(k);
            o.legenda.push((format!("Sub-blok utuh {} {} ({})", am.par.attr, c.map_or("?".into(), Kelas::label), js::ribuan(n)), c.map_or([0x99; 3], |c| rgb(&c.col))));
        }
        o.muka.push((versi(), Arc::new(IsiLapis { asal, segitiga: isi, tekstur: None }), 0.9));
    }
    o
}
/// Garis bor / channel project untuk lembar cetak: nama collar dan letaknya
pub fn collar(d: &Value) -> Vec<(String, P2)> {
    let l = d["collars"].as_array().into_iter().flatten();
    l.filter_map(|c| Some((c[0].as_str().map(String::from).unwrap_or_else(|| c[0].to_string()), [c[1].as_f64()?, c[2].as_f64()?]))).collect()
}
/// Bahan halaman as-mined, disalin supaya bisa disusun di latar
pub struct BahanLembar {
    am: AsMined,
    hasil: Vec<Hasil>,
    sampel: Arc<Sampel>,
    kisi: Kisi,
    mesh: Vec<Arc<Mesh>>,
}
impl BahanLembar {
    pub fn semua(&self) -> bool {
        self.am.reg.ly_semua
    }
    pub fn susun(&self, a: &lembar::Bahan, m: &Model, u: &Atur, s: &Setelan, zona: &str) -> Result<Vec<lembar::Lembar>, String> {
        let k = Konteks { am: &self.am, m, u, s, zona, mesh: &self.mesh, hasil: &self.hasil, sampel: &self.sampel, kisi: self.kisi, jam: a.jam };
        lembar::susun_asmined(a, &lembar::AsMined { k, semua: self.semua() })
    }
}
impl App {
    pub fn bahan_lembar_tambang(&self) -> BahanLembar {
        let t = &self.tb;
        BahanLembar { am: t.am.clone(), hasil: t.hasil.clone(), sampel: t.sampel.clone(), kisi: t.kisi, mesh: self.mesh() }
    }
    /// Poligon tercentang yang sudah dihitung dan akan masuk lembar
    pub fn siap_cetak(&self) -> usize {
        let (b, semua) = (self.bangku(), self.tb.am.reg.ly_semua);
        self.tb.am.data.poligon.iter().filter(|x| x.cetak && x.aktif && x.st.is_some() && (semua || x.di_flitch(b))).count()
    }
    pub fn harian_saja(&self) -> bool {
        self.tb.saring.periode == Periode::Harian && !self.tb.saring.tanggal.is_empty()
    }
    /// RL tanpa koma untuk nama node
    pub fn nama_flitch(b: [f64; 2]) -> String {
        format!("{}-{}", rl_nama(b[0]), rl_nama(b[1]))
    }
}
