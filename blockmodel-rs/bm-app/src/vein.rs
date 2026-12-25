//! Solid Vein Aktual: keadaan panel, pekerjaan latar, dan gambarnya. Hitungannya di `bm_core::vein`.
//! Datanya ikut project di `bxui.sv`; geometri solid tidak disimpan, dibangun ulang di latar saat dibutuhkan.
use crate::App;
use crate::dig::{Digit, Edit, id_baru};
use crate::lapis::susun;
use crate::pohon::Aksi;
use crate::render3d::{Isi, Ruas};
use crate::sesi::Dialog;
use crate::tampil::versi;
use crate::ui_spasial::{baca, nama, pilih};
use bm_core::berkas::P3;
use bm_core::mesh::Mesh;
use bm_core::pilih::{Atur, rgb};
use bm_core::poligon::{P2, dalam};
use bm_core::rujukan::Muka;
use bm_core::sayatan::Mode;
use bm_core::spasial::{self as sp, Bayang, Warna};
use bm_core::strdb::{Garis, sama};
use bm_core::vein::boolean::Tubuh;
use bm_core::vein::laporan::{self, Report};
use bm_core::vein::{self, Bangun, PALET, Periode, Vein, f2};
use bm_core::{js, waktu};
use eframe::egui::Pos2;
use serde_json::{Value, json};
use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;

const TITIK: [u8; 3] = [0xc2, 0x18, 0x5b];

/// Solid di 3D yang tidak ada di Wireframe geologi
pub struct Tubuh3 {
    pub versi: u64,
    pub isi: Arc<Isi>,
    pub op: f32,
    pub nama: String,
    pub warna: [u8; 3],
}
#[derive(Clone)]
pub struct Geo {
    pub b: Arc<Bangun>,
    versi: u64,
}
pub struct Urat {
    kunci: Option<(u64, u64)>,
    pub d: Vein,
    pub versi: u64,
    /// titik, poligon, dan solid vein tampil
    pub tampil: bool,
    geo: HashMap<String, Geo>,
    /// sidik jari masukan saat solid dibangun / project dibuka, dan apakah waktu itu sudah basi
    cap: HashMap<String, (u64, bool)>,
    /// solid terdaftar yang belum ada di Wireframe geologi sesudah project dibuka
    pulih: Vec<String>,
    gagal: HashSet<String>,
    /// periode yang solidnya sedang dibangun; `true` = diminta lewat Bangun solid
    pub jalan: Option<(String, bool)>,
    /// menunggu geometri solid periode itu
    lalu: Vec<(String, Aksi)>,
    /// sidik jari masukan semua periode sekarang
    kini: HashMap<String, u64>,
    /// hitungan titik atap yang dipakai tiap frame, per `versi`
    berkas: RefCell<(u64, Rc<Vec<vein::Berkas>>)>,
    jumlah: Cell<(u64, [f64; 2], usize)>,
    pub pesan: (String, bool),
    pub pesan_titik: Vec<(String, bool)>,
    pub cuts: String,
    pub attr: String,
    pub rep: Option<(String, Arc<Report>)>,
    rep_jalan: Option<String>,
    rek: HashMap<String, (String, Arc<[Tubuh; 3]>)>,
    pub rek_jalan: bool,
    pub rek_galat: String,
    /// titik atap yang tampil: posisi lokal dan keterangannya
    titik: (String, Vec<(P3, String)>),
    garis: (String, Vec<([P3; 2], [u8; 3])>),
    muka: (String, Vec<Tubuh3>),
    node: String,
}
impl Default for Urat {
    fn default() -> Self {
        Urat {
            kunci: None,
            d: Vein::default(),
            versi: versi(),
            tampil: true,
            geo: HashMap::new(),
            cap: HashMap::new(),
            pulih: vec![],
            gagal: HashSet::new(),
            jalan: None,
            lalu: vec![],
            kini: HashMap::new(),
            berkas: Default::default(),
            jumlah: Default::default(),
            pesan: Default::default(),
            pesan_titik: vec![],
            cuts: "0".into(),
            attr: String::new(),
            rep: None,
            rep_jalan: None,
            rek: HashMap::new(),
            rek_jalan: false,
            rek_galat: String::new(),
            titik: Default::default(),
            garis: Default::default(),
            muka: Default::default(),
            node: String::new(),
        }
    }
}
impl Urat {
    pub fn menghitung(&self) -> bool {
        self.jalan.is_some() || self.rep_jalan.is_some() || self.rek_jalan
    }
    pub fn bersihkan_macet(&mut self) {
        if let Some((id, _)) = self.jalan.take() {
            self.gagal.insert(id);
            self.pesan = ("Pembangunan solid berhenti karena galat tak terduga.".into(), true);
        }
        if std::mem::take(&mut self.rek_jalan) {
            self.rek_galat = "Rekonsiliasi berhenti karena galat tak terduga.".into();
        }
        self.rep_jalan = None;
        self.lalu.clear();
    }
    pub fn muka(&self) -> &[Tubuh3] {
        &self.muka.1
    }
    pub fn cari(&self, id: &str) -> Option<usize> {
        self.d.periode.iter().position(|p| p.id == id)
    }
    /// Solid tidak bisa disusun ulang dari poligon yang sekarang
    pub fn gagal(&self, id: &str) -> bool {
        self.gagal.contains(id)
    }
    pub fn geo(&self, id: &str) -> Option<&Geo> {
        self.geo.get(id)
    }
    /// Keadaan sesudah project dibuka: geometri solid belum disusun
    #[cfg(test)]
    pub fn lupakan_geo(&mut self) {
        self.geo.clear();
    }
    /// `daftar_berkas` data yang sekarang
    pub fn berkas(&self) -> Rc<Vec<vein::Berkas>> {
        let mut b = self.berkas.borrow_mut();
        if b.0 != self.versi {
            *b = (self.versi, Rc::new(self.d.daftar_berkas()));
        }
        b.1.clone()
    }
    fn cocokkan_basi(&mut self) {
        let cap = self.d.cap_semua();
        self.kini = self.d.periode.iter().map(|p| p.id.clone()).zip(cap.iter().copied()).collect();
        for (p, c) in self.d.periode.iter_mut().zip(cap) {
            if p.hasil.is_some() {
                let lama = *self.cap.entry(p.id.clone()).or_insert((c, p.basi));
                p.basi = lama.1 || lama.0 != c;
            }
        }
    }
}
/// Potongan nomor periode dari id node `sv.p.<periode>…`
pub fn periode_node(id: &str) -> Option<&str> {
    id.strip_prefix("sv.p.")?.split('.').next()
}

impl App {
    // ---------- project ----------
    /// Dibaca sesudah `v.atur` dan setelan dig block siap
    pub fn baca_vein(&mut self) {
        let k = self.v.blok.as_ref().map(|_| (self.nomor, self.v.kunci_model().0));
        if self.sv.kunci != k || k.is_none() {
            self.sv = Urat { kunci: k, ..Default::default() };
            if k.is_some() {
                let (tebal, sg) = self.bawaan_vein();
                let s = &mut self.sv;
                s.d = Vein::dari(self.v.atur.lain().get("sv"), tebal, sg);
                s.cocokkan_basi();
                let ada = |id: &str| self.sp.ruj.muka.iter().any(|m| m.lain.get("sv").is_some_and(|v| v == id));
                s.pulih = s.d.periode.iter().filter(|p| p.hasil.is_some() && p.par.daftar && !ada(&p.id)).map(|p| p.id.clone()).collect();
            }
        }
        self.v.atur.lain_mut().shift_remove("sv");
    }
    pub fn catat_vein(&self, u: &mut Atur) {
        if self.sv.kunci.is_some() && !self.sv.d.kosong() {
            u.lain_mut().insert("sv".into(), self.sv.d.ke());
        }
    }
    /// Tinggi flitch dan SG untuk periode baru
    fn bawaan_vein(&self) -> (f64, f64) {
        let b = self.bangku();
        (js::r_fixed(b[0] - b[1], 3), self.v.atur.sg)
    }
    pub fn vein_berubah(&mut self) {
        self.sv.versi = versi();
        self.sv.cocokkan_basi();
        self.tampilan_berubah();
    }

    // ---------- periode ----------
    pub fn tambah_periode(&mut self) {
        if self.v.blok.is_none() {
            self.kabar("Import block model dulu.", true);
            return;
        }
        self.tutup_vein();
        let (tebal, sg) = self.bawaan_vein();
        let id = id_baru();
        self.sv.d.tambah_periode("", id.clone(), tebal, sg);
        self.pilih = format!("sv.p.{id}");
        self.vein_berubah();
    }
    pub fn pilih_periode(&mut self, id: &str) {
        if self.sv.d.per().is_some_and(|p| p.id == id) || self.sv.cari(id).is_none() {
            return;
        }
        self.tutup_vein();
        self.sv.d.aktif = id.into();
        self.sv.pesan = Default::default();
        self.sv.rek_galat.clear();
        self.vein_berubah();
    }
    /// Digit dan suntingan milik periode yang ditinggalkan: suntingan disimpan, digit yang belum selesai dibuang
    fn tutup_vein(&mut self) {
        if self.dig.edit.as_ref().is_some_and(|e| e.vein.is_some()) {
            self.edit_selesai();
        }
        self.dig.digit.take_if(|d| d.vein.is_some());
    }
    pub fn tanya_hapus_periode(&mut self, id: &str) {
        let Some(p) = self.sv.cari(id).map(|i| &self.sv.d.periode[i]) else { return };
        let id = id.to_string();
        self.dialog = Some(Dialog::Tanya(
            format!("Hapus periode {}?", p.nama),
            format!("{} poligon dan solidnya ikut terhapus, juga solid yang terdaftar di Import Wireframe Geologi. Titik atap tetap ada.", p.poligon.len()),
            "Hapus periode".into(),
            Box::new(move |a| {
                if a.sv.d.per().is_some_and(|p| p.id == id) {
                    a.lepas_vein();
                } else if a.dig.edit.as_ref().is_some_and(|e| e.vein.is_some()) {
                    a.edit_selesai();
                }
                a.lepas_muka_vein(&id);
                a.sv.d.hapus_periode(&id);
                let s = &mut a.sv;
                (s.geo.remove(&id), s.cap.remove(&id), s.rek.remove(&id));
                s.lalu.retain(|l| l.0 != id);
                if periode_node(&a.pilih) == Some(&id) {
                    a.pilih = "sv".into();
                }
                a.vein_berubah();
            }),
        ));
    }
    /// Digit atau suntingan poligon vein dibuang
    fn lepas_vein(&mut self) {
        self.dig.digit.take_if(|d| d.vein.is_some());
        if self.dig.edit.as_ref().is_some_and(|e| e.vein.is_some()) {
            self.edit_batal();
        }
    }
    pub fn nama_periode(&mut self, id: &str, n: &str) {
        let Some(i) = self.sv.cari(id).filter(|_| !n.trim().is_empty()) else { return };
        self.sv.d.periode[i].nama = n.trim().into();
        let awal = |k: &Value| format!("Vein aktual {} #{k}", n.trim());
        let mut ubah = false;
        for m in self.sp.ruj.muka.iter_mut().filter(|m| m.lain.get("sv").is_some_and(|v| v == id)) {
            Arc::make_mut(&mut m.m).nama = awal(&m.lain["svn"]);
            ubah = true;
        }
        if ubah {
            self.rujukan_berubah();
        }
        self.vein_berubah();
    }

    // ---------- flitch kerja ----------
    /// `lvB`: flitch milik panel ini; belum pernah diisi = flitch aktif
    pub fn flitch_vein(&self) -> [f64; 2] {
        self.sv.d.flitch.unwrap_or_else(|| self.bangku())
    }
    /// `lvOn`: Penampang 2D sedang memperlihatkan flitch kerja
    pub fn flitch_vein_tampil(&self) -> bool {
        let (b, s) = (self.flitch_vein(), &self.v.say);
        self.v.dua_d && s.geom(&self.v.area).datar && (s.pos - (b[0] + b[1]) / 2.0).abs() < 1e-6 && (s.tebal - (b[0] - b[1])).abs() < 1e-3
    }
    /// `SV.view`: plan flitch kerja dibuka. Flitch Dig Block / As-Mined tidak diganti.
    pub fn buka_flitch_vein(&mut self, b: [f64; 2]) {
        if self.v.blok.is_none() || b[0] <= b[1] {
            return;
        }
        if self.dig.edit.is_some() {
            self.edit_selesai();
        }
        self.dig.digit = None;
        self.dig.popup = None;
        self.sv.d.flitch = Some(b);
        if self.dig.nyala {
            self.matikan_flitch();
        }
        let sudah = self.v.dua_d && self.v.say.geom(&self.v.area).datar;
        let s = &mut self.v.say;
        (s.mode, s.pos, s.tebal, s.potong) = (Mode::Datar, (b[0] + b[1]) / 2.0, js::r_fixed(b[0] - b[1], 3), true);
        self.v.draf_pos = None;
        if !sudah {
            self.buka_2d(true);
        }
        self.buang_ukur_2d();
        if !self.pilih.starts_with("sv") {
            self.pilih = "sv".into();
        }
        self.vein_berubah();
    }
    /// `SV.flSet`: 0 = tinggi, 1 = RL atas, 2 = RL bawah
    pub fn atur_flitch_vein(&mut self, k: usize, v: f64) {
        let [mut t, mut b] = self.flitch_vein();
        let h = if t > b { t - b } else { 1.5 };
        match k {
            0 if v > 0.0 => b = t - v,
            0 => {}
            1 => (t, b) = (v, v - h),
            _ => b = v,
        }
        if t <= b {
            self.kabar("RL atas harus di atas RL bawah.", true);
            return;
        }
        // poligon yang sedang didigit milik plan flitch yang lama
        if self.dig.digit.take_if(|d| d.vein.is_some()).is_some() {
            self.kabar("Flitch kerja diganti, jadi poligon yang belum ditutup dibatalkan.", true);
        }
        self.sv.d.flitch = Some([t, b].map(|v| js::r_fixed(v, 3)));
        self.vein_berubah();
    }

    // ---------- titik atap ----------
    pub fn pilih_titik_vein(&mut self) {
        let f = pilih("Pilih titik atap solid vein", "Titik atap", &["csv", "txt", "str", "dxf"]);
        self.impor_titik_vein(f);
    }
    pub fn impor_titik_vein(&mut self, f: Vec<PathBuf>) {
        if f.is_empty() || self.v.blok.is_none() {
            return;
        }
        self.latar(format!("Membaca {}…", nama(&f[0])), move || {
            let isi: Vec<_> = f.iter().map(|p| (nama(p), baca(p))).collect();
            Box::new(move |a: &mut App| {
                let d = &mut a.sv.d;
                let (mut pesan, mut akhir) = (vec![], None);
                for (n, isi) in isi {
                    match isi.and_then(|i| d.impor(&i, &n, true)) {
                        Err(e) => pesan.push((format!("{n}: {e}"), true)),
                        Ok((k, lama)) => {
                            let b = d.flitch_berkas(&n);
                            let ganti = if lama > 0 { format!(" (mengganti {lama} titik lama file ini)") } else { String::new() };
                            pesan.push((format!("{n}: {k} titik{ganti} · {}", b.map_or("RL flitch belum dikenali, isi di tabel".into(), |b| format!("RL {}–{}", f2(b[0]), f2(b[1])))), b.is_none()));
                            akhir = b.map(|b| (n, b)).or(akhir);
                        }
                    }
                }
                a.sv.pesan_titik = pesan;
                match akhir.filter(|_| !a.sv.d.pita_manual()) {
                    Some((n, b)) => {
                        a.sv.d.saring.mati.remove(&n);
                        a.buka_flitch_vein(b);
                    }
                    None => a.vein_berubah(),
                }
            })
        });
    }
    /// `SV.fileOn`: berkas yang dinyalakan langsung memperlihatkan titiknya
    pub fn nyalakan_berkas(&mut self, n: &str, on: bool) {
        let m = &mut self.sv.d.saring.mati;
        if on {
            m.remove(n);
        } else {
            m.insert(n.into());
        }
        match self.sv.d.flitch_berkas(n).filter(|_| on && !self.sv.d.pita_manual()) {
            Some(b) if !(self.flitch_vein_tampil() && sama(b, self.flitch_vein())) => self.buka_flitch_vein(b),
            _ => self.vein_berubah(),
        }
    }
    /// Satu berkas, atau semua titik bila `None`
    pub fn tanya_hapus_titik_vein(&mut self, n: Option<String>) {
        let d = &self.sv.d;
        let k = d.titik.iter().filter(|q| n.as_ref().is_none_or(|n| vein::berkas(q) == n)).count();
        self.dialog = Some(Dialog::Tanya(
            n.as_ref().map_or(format!("Hapus semua {} titik atap Solid Vein?", js::ribuan(k)), |n| format!("Hapus {} titik dari file {n}?", js::ribuan(k))),
            "Poligon yang sudah ada tidak ikut terhapus. Berkas aslinya tidak berubah.".into(),
            "Hapus titik".into(),
            Box::new(move |a| {
                a.sv.d.titik.retain(|q| n.as_ref().is_some_and(|n| vein::berkas(q) != n));
                a.sv.pesan_titik.clear();
                a.vein_berubah();
            }),
        ));
    }

    // ---------- poligon ----------
    /// Periode aktif sudah ada; bila belum, pemakai diberi tahu.
    fn perlu_periode(&mut self) -> bool {
        let ada = self.v.blok.is_some() && self.sv.d.per().is_some();
        if !ada {
            self.kabar(if self.v.blok.is_none() { "Import block model dulu." } else { "Tambah periode dulu." }, true);
        }
        ada
    }
    /// Titik atap yang tampil di flitch kerja
    pub fn jumlah_titik_vein(&self) -> usize {
        let (s, b) = (&self.sv, self.flitch_vein());
        let j = s.jumlah.get();
        if (j.0, j.1) == (s.versi, b) {
            return j.2;
        }
        let n = s.d.titik_layar(Some(b)).len();
        s.jumlah.set((s.versi, b, n));
        n
    }
    pub fn digit_vein(&mut self) {
        if !self.perlu_periode() {
            return;
        }
        if !self.flitch_vein_tampil() || self.dig.nyala {
            self.buka_flitch_vein(self.flitch_vein());
        }
        self.sv.tampil = true;
        self.digit_mulai(false);
        let id = self.sv.d.per().map(|p| p.id.clone());
        if let Some(d) = &mut self.dig.digit {
            d.vein = id;
        }
        if !self.pilih.starts_with("sv") {
            self.pilih = "sv".into();
        }
    }
    /// Titik atap flitch kerja di dekat kursor (9 poin layar)
    pub fn tempel_atap_vein(&self, p: Pos2) -> Option<P2> {
        if !self.sv.d.per().is_none_or(|p| p.par.snap) {
            return None;
        }
        let v = &self.v;
        let t = self.sv.d.titik_layar(Some(self.flitch_vein()));
        t.iter().map(|q| [q.p[0], q.p[1]]).map(|q| ((v.p2.ke_layar(q, v.layar, v.zx) - p).length(), q)).filter(|t| t.0 < 9.0).min_by(|a, b| a.0.total_cmp(&b.0)).map(|t| t.1)
    }
    pub fn simpan_digit_vein(&mut self, d: Digit) {
        let b = self.flitch_vein();
        let Some(i) = d.vein.as_ref().and_then(|id| self.sv.cari(id)) else { return };
        let p = &mut self.sv.d.periode[i];
        let n = format!("V{}", p.poligon.len() + 1);
        let t: Vec<P2> = d.titik.iter().map(|q| [q[0], q[1]]).collect();
        self.sv.pesan = if p.tambah(&t, b, "digit", n.clone(), id_baru()) {
            let a = p.poligon.last().unwrap().luas();
            (format!("Poligon {n} ({} m²) ditambahkan di flitch RL {}–{}.{}", js::to_fixed(a, 1), f2(b[0]), f2(b[1]), silang(&t)), !silang(&t).is_empty())
        } else {
            ("Poligon yang sama sudah ada di flitch ini, tidak ditambahkan dua kali.".into(), true)
        };
        self.vein_berubah();
    }
    pub fn edit_vein(&mut self, id: &str) {
        let Some(x) = self.sv.d.per().and_then(|p| p.poligon.iter().find(|x| x.id == id)).cloned() else { return };
        if !(self.flitch_vein_tampil() && sama(x.b, self.flitch_vein())) || self.dig.nyala {
            self.buka_flitch_vein(x.b);
        }
        if self.dig.edit.is_some() {
            self.edit_selesai();
        }
        // menyimpan suntingan sebelumnya bisa mengubah poligon yang sama
        let Some(x) = self.sv.d.per().and_then(|p| p.poligon.iter().find(|x| x.id == id)) else { return };
        let z = (x.b[0] + x.b[1]) / 2.0;
        let g = Garis::baru(1, "VEIN".into(), true, x.p.iter().map(|q| [q[0], q[1], z]).collect(), "#d6336c".into(), "sv".into(), self.bidang());
        self.dig.digit = None;
        self.dig.popup = None;
        self.dig.sorot.clear();
        self.v.alat = crate::tampil::Alat::Tidak;
        self.sv.tampil = true;
        self.dig.sementara = Some(g);
        self.dig.edit = Some(Edit { vein: Some(id.into()), ..Default::default() });
    }
    /// Perubahan bentuk yang sedang disunting dibuang
    pub fn edit_batal(&mut self) {
        if let Some(e) = &mut self.dig.edit {
            e.riwayat.clear();
        }
        self.edit_selesai();
    }
    pub fn simpan_bentuk_vein(&mut self, id: &str, g: &Garis) {
        let t: Vec<P2> = g.titik.iter().map(|q| [js::r_fixed(q[0], 3), js::r_fixed(q[1], 3)]).collect();
        let Some(p) = self.sv.d.per_mut() else { return };
        self.sv.pesan = if p.ubah_bentuk(id, &t) {
            let x = p.poligon.iter().find(|x| x.id == id).unwrap();
            (format!("Poligon {} diubah ({} titik, {} m²). Bangun solid lagi.{}", x.label(), x.p.len(), js::to_fixed(x.luas(), 1), silang(&x.p)), !silang(&x.p).is_empty())
        } else {
            ("Poligon butuh minimal 3 titik. Perubahannya tidak disimpan.".into(), true)
        };
        self.vein_berubah();
    }
    pub fn aktifkan_vein(&mut self, id: &str, on: bool) {
        if let Some(x) = self.sv.d.per_mut().and_then(|p| p.poligon.iter_mut().find(|x| x.id == id)) {
            x.aktif = on;
            self.vein_berubah();
        }
    }
    pub fn tanya_hapus_vein(&mut self, id: &str) {
        let Some(x) = self.sv.d.per().and_then(|p| p.poligon.iter().find(|x| x.id == id)) else { return };
        let id = id.to_string();
        self.dialog = Some(Dialog::Tanya(
            format!("Hapus poligon {}?", x.label()),
            format!("Flitch RL {}–{}. Solid yang sudah dibangun tetap tampil sampai dibangun lagi.", f2(x.b[0]), f2(x.b[1])),
            "Hapus poligon".into(),
            Box::new(move |a| {
                if a.dig.edit.as_ref().is_some_and(|e| e.vein.as_ref() == Some(&id)) {
                    a.edit_batal();
                }
                if let Some(p) = a.sv.d.per_mut() {
                    p.poligon.retain(|x| x.id != id);
                }
                a.vein_berubah();
            }),
        ));
    }
    /// `SV.auto`
    pub fn garis_luar_vein(&mut self) {
        if !self.perlu_periode() {
            return;
        }
        let d = &self.sv.d;
        if !d.daftar_berkas().iter().any(|f| f.b.is_some() && !d.saring.mati.contains(&f.nama)) {
            self.kabar("Tidak ada file titik atap yang RL flitchnya diketahui. Isi RL atas dan bawah di tabel file.", true);
            return;
        }
        let ada = d.per().map_or(0, |p| p.poligon.iter().filter(|x| x.sumber == "auto").count());
        if ada == 0 {
            return self.buat_garis_luar();
        }
        self.dialog = Some(Dialog::Tanya(
            format!("Ganti {ada} poligon garis luar otomatis?"),
            "Poligon hasil digit dan salinan as-mined tidak disentuh.".into(),
            "Ganti".into(),
            Box::new(|a| a.buat_garis_luar()),
        ));
    }
    fn buat_garis_luar(&mut self) {
        // hanya garis luar otomatis yang diganti; suntingan poligon lain disimpan
        if let Some(id) = self.dig.edit.as_ref().and_then(|e| e.vein.clone()) {
            if self.sv.d.per().is_some_and(|p| p.poligon.iter().any(|x| x.id == id && x.sumber == "auto")) {
                self.edit_batal();
            } else {
                self.edit_selesai();
            }
        }
        let off = self.v.area.off;
        let (n, f, lewat) = self.sv.d.garis_luar_otomatis(off, &mut id_baru);
        let l = if lewat > 0 { format!(" ({lewat} file dilewati: RL flitch belum diisi atau dimatikan)") } else { String::new() };
        self.sv.pesan = (format!("{n} poligon garis luar dibuat dari {f} file{l}. Periksa di plan tiap flitch. Poligon yang tidak cocok dihapus lalu didigit."), n == 0);
        self.vein_berubah();
    }
    fn dari_periode(&self) -> String {
        self.sv.d.per().map_or(String::new(), |p| p.nama.clone())
    }
    /// `SV.dariTitikAtap`
    pub fn vein_dari_atap(&mut self, semua: bool) {
        if !self.perlu_periode() {
            return;
        }
        if self.tb.am.data.atap.is_empty() {
            self.sv.pesan = ("Belum ada titik atap di As-Mined. Import titik atapnya dulu di sana.".into(), true);
            return;
        }
        let (b, off) = (self.bangku(), self.v.area.off);
        let [n, dup, lewat] = self.sv.d.dari_titik_atap(&self.tb.am.data.atap, Some(b), semua, off, &mut id_baru);
        let p = self.sv.d.per().map_or(12.0, |p| p.par.sisi_pakai());
        self.sv.pesan = if n > 0 {
            (format!("{n} poligon garis luar dari titik atap As-Mined ditambahkan ke periode {}{}. Periksa di plan. Sisi terpanjang {} m.", self.dari_periode(), if dup > 0 { format!(" ({dup} sudah ada)") } else { String::new() }, js::angka(p)), false)
        } else {
            let l = if lewat > 0 { format!(" di flitch aktif RL {}–{}. Ada file atap di flitch lain: pakai Semua flitch", f2(b[0]), f2(b[1])) } else { String::new() };
            (format!("Tidak ada poligon baru{l}."), true)
        };
        self.vein_berubah();
    }
    /// `SV.dariAM`
    pub fn vein_dari_poligon(&mut self, semua: bool) {
        if !self.perlu_periode() {
            return;
        }
        let (b, off) = (self.bangku(), self.v.area.off);
        let l: Vec<_> = self.tb.am.data.poligon.iter().filter(|x| x.aktif && x.titik.len() >= 3 && (semua || x.di_flitch(b))).collect();
        if l.is_empty() {
            let t = if semua { "Belum ada poligon As-Mined aktif.".into() } else { format!("Tidak ada poligon As-Mined aktif di flitch aktif RL {}–{}. Coba Semua flitch.", f2(b[0]), f2(b[1])) };
            self.sv.pesan = (t, true);
            return;
        }
        let [n, dup] = self.sv.d.dari_asmined(l.iter().map(|x| (&x.titik[..], x.b, x.nama.as_str())), off, &mut id_baru);
        self.sv.pesan = (format!("{n} poligon As-Mined disalin ke periode {}{}. Atap tetap dari titik atap Solid Vein.", self.dari_periode(), if dup > 0 { format!(" ({dup} sudah ada, dilewati)") } else { String::new() }), n == 0);
        self.vein_berubah();
    }

    // ---------- solid ----------
    pub fn bangun_vein(&mut self) {
        if !self.perlu_periode() {
            return;
        }
        if self.sv.jalan.is_some() {
            self.kabar("Solid lain sedang disusun. Tunggu sebentar, lalu tekan Bangun solid lagi.", true);
            return;
        }
        if self.dig.edit.as_ref().is_some_and(|e| e.vein.is_some()) {
            self.edit_selesai();
        }
        let i = self.sv.d.i_aktif().unwrap();
        if self.sv.d.poligon(i).is_empty() {
            self.kabar("Belum ada poligon di periode ini.", true);
            return;
        }
        self.susun_vein(i, true);
    }
    /// `minta` = hasilnya disimpan; selain itu hanya geometri hasil yang sudah ada
    fn susun_vein(&mut self, i: usize, minta: bool) {
        let (d, off, kunci) = (self.sv.d.clone(), self.v.area.off, self.sv.kunci);
        let id = d.periode[i].id.clone();
        self.sv.jalan = Some((id.clone(), minta));
        self.kerja.terpisah(move |_| {
            let (r, cap) = (vein::bangun(&d, i, off), d.cap(i));
            Box::new(move |a: &mut App| {
                if a.sv.kunci != kunci {
                    return;
                }
                a.sv.jalan = None;
                if let Some(i) = a.sv.cari(&id) {
                    a.pasang_vein(i, r, minta.then_some(cap));
                }
            })
        });
    }
    /// `cap` = sidik jari masukannya bila hasilnya diminta pemakai
    fn pasang_vein(&mut self, i: usize, r: Result<Bangun, String>, cap: Option<u64>) {
        let s = &mut self.sv;
        let p = &mut s.d.periode[i];
        let id = p.id.clone();
        s.gagal.remove(&id);
        let ada = r.is_ok();
        match r {
            Err(e) => {
                s.gagal.insert(id.clone());
                s.geo.remove(&id);
                s.lalu.retain(|l| l.0 != id);
                if cap.is_some() {
                    p.hasil = None;
                    s.pesan = (e, true);
                } else {
                    s.pesan = (format!("Solid {} tidak bisa disusun ulang: {e}", p.nama), true);
                }
            }
            Ok(b) => {
                if let Some(cap) = cap {
                    p.hasil = Some(b.ringkas(waktu::iso(waktu::sekarang())));
                    s.cap.insert(id.clone(), (cap, false));
                    s.pesan = Default::default();
                }
                s.geo.insert(id.clone(), Geo { b: Arc::new(b), versi: versi() });
            }
        }
        let pulih = s.pulih.iter().position(|x| *x == id).map(|k| s.pulih.remove(k)).is_some();
        let daftar = p.par.daftar;
        if ada && daftar && (pulih || cap.is_some()) {
            self.daftarkan_vein(&id);
        } else if cap.is_some() {
            self.lepas_muka_vein(&id);
        }
        if cap.is_some() {
            self.vein_berubah();
        } else {
            self.sv.versi = versi();
        }
    }
    /// Jalankan `f` begitu geometri solid periode aktif siap. `f` menerima id periode itu: yang aktif bisa sudah berganti.
    pub fn dengan_solid(&mut self, f: impl FnOnce(&mut App, &str) + 'static) {
        let Some(p) = self.sv.d.per() else { return };
        let id = p.id.clone();
        if p.hasil.is_none() || self.sv.gagal(&id) {
            self.kabar("Bangun solid dulu.", true);
        } else if self.sv.geo.contains_key(&id) {
            f(self, &id);
        } else if p.basi {
            // bentuk saat dibangun tidak tersimpan; menyusunnya dari poligon sekarang tidak cocok dengan volumenya
            self.kabar("Poligon, titik, atau parameter berubah sesudah solid ini dibangun. Bangun solid lagi dulu.", true);
        } else {
            let k = id.clone();
            self.sv.lalu.push((id, Box::new(move |a: &mut App| f(a, &k))));
        }
    }
    fn muka_baru(&self, p: &Periode, g: &Bangun) -> Vec<Muka> {
        let off = self.v.area.off;
        let tampak = |n: usize| self.sv.tampil && p.hasil.iter().flat_map(|h| &h.pulau).find(|s| s.n == n).is_none_or(|s| s.tampak);
        let buat = |(i, s): (usize, &vein::Pulau)| {
            let mut m = Muka::baru(g.mesh(&s.tri, off, format!("Vein aktual {} #{}", p.nama, s.n)), false, i);
            (m.warna, m.op, m.tampak) = (rgb(PALET[i % PALET.len()]), 0.7, tampak(s.n));
            m.lain.insert("sv".into(), json!(p.id));
            m.lain.insert("svn".into(), json!(s.n));
            m
        };
        g.pulau.iter().enumerate().map(buat).collect()
    }
    /// `reg`: solid masuk Import Wireframe Geologi; yang lama diganti di tempatnya
    fn daftarkan_vein(&mut self, id: &str) {
        let (Some(i), Some(g)) = (self.sv.cari(id), self.sv.geo.get(id)) else { return };
        let mut baru = self.muka_baru(&self.sv.d.periode[i], &g.b);
        let lama: Vec<usize> = self.letak_muka_vein(id);
        let sisa = baru.split_off(lama.len().min(baru.len()));
        let n = baru.len();
        for (k, m) in lama.iter().zip(baru) {
            self.sp.ruj.muka[*k] = m;
        }
        for k in lama[n..].iter().rev() {
            self.sp.ruj.muka.remove(*k);
            self.lp.hapus_muka(*k);
        }
        self.sp.ruj.muka.extend(sisa);
        self.rujukan_berubah();
    }
    fn terdaftar_vein(&self, id: &str) -> bool {
        self.sp.ruj.muka.iter().any(|m| m.lain.get("sv").is_some_and(|v| v == id))
    }
    fn letak_muka_vein(&self, id: &str) -> Vec<usize> {
        self.sp.ruj.muka.iter().enumerate().filter(|m| m.1.lain.get("sv").is_some_and(|v| v == id)).map(|m| m.0).collect()
    }
    fn lepas_muka_vein(&mut self, id: &str) {
        let l = self.letak_muka_vein(id);
        for k in l.iter().rev() {
            self.sp.ruj.muka.remove(*k);
            self.lp.hapus_muka(*k);
        }
        if !l.is_empty() {
            self.rujukan_berubah();
        }
    }
    /// Pilihan "Daftarkan ke Import Wireframe Geologi" berganti
    pub fn daftar_vein_berubah(&mut self) {
        let Some(p) = self.sv.d.per() else { return };
        let (id, on) = (p.id.clone(), p.par.daftar && p.hasil.is_some());
        if on {
            self.dengan_solid(|a, id| {
                if a.sv.cari(id).is_some_and(|i| a.sv.d.periode[i].par.daftar) {
                    a.daftarkan_vein(id);
                }
            });
        } else {
            self.lepas_muka_vein(&id);
        }
    }
    pub fn tampilkan_pulau(&mut self, id: &str, n: usize, on: bool) {
        let Some(i) = self.sv.cari(id) else { return };
        if let Some(s) = self.sv.d.periode[i].hasil.as_mut().and_then(|h| h.pulau.iter_mut().find(|s| s.n == n)) {
            s.tampak = on;
        }
        self.terapkan_tampak();
        self.vein_berubah();
    }
    pub fn tampilkan_vein(&mut self, on: bool) {
        self.sv.tampil = on;
        self.terapkan_tampak();
        self.sv.versi = versi();
    }
    /// Solid terdaftar mengikuti centang pulau dan node Solid Vein
    fn terapkan_tampak(&mut self) {
        let s = &self.sv;
        let mut ubah = false;
        for m in &mut self.sp.ruj.muka {
            let Some(p) = m.lain.get("sv").and_then(Value::as_str).and_then(|id| s.cari(id)).map(|i| &s.d.periode[i]) else { continue };
            let on = s.tampil && p.hasil.iter().flat_map(|h| &h.pulau).find(|q| m.lain["svn"] == q.n).is_none_or(|q| q.tampak);
            ubah |= on != m.tampak;
            m.tampak = on;
        }
        if ubah {
            self.rujukan_berubah();
        }
    }
    /// `SV.lihat`: kamera 3D didekatkan ke poligon periode aktif
    pub fn lihat_vein(&mut self) {
        let mut k = [f64::MAX, f64::MIN, f64::MAX, f64::MIN, f64::MAX, f64::MIN];
        for x in self.sv.d.per().into_iter().flat_map(|p| &p.poligon).filter(|x| x.aktif) {
            for (q, z) in x.p.iter().flat_map(|q| x.b.map(|z| (q, z))) {
                sp::perluas(&mut k, [q[0], q[1], z]);
            }
        }
        if k[0] > k[1] {
            self.kabar("Belum ada poligon di periode ini.", true);
            return;
        }
        self.tampilkan_vein(true);
        // selama sayatan memotong, solid hanya tampil samar
        self.v.say.potong = false;
        if self.v.dua_d {
            self.buka_2d(false);
        }
        self.v.paskan[0] = false;
        let (layar, zx) = (self.v.layar, self.v.zx);
        self.v.kam.muat(k, layar, zx);
        self.tampilan_berubah();
    }

    // ---------- ekspor ----------
    /// 0 = DTM + STR, 1 = DXF, 2 = CSV
    pub fn ekspor_vein(&mut self, k: usize) {
        if k == 2 {
            let h = self.sv.d.per().and_then(|p| Some(laporan::csv(p, p.hasil.as_ref()?)));
            match h {
                Some(h) => self.simpan_hasil(vec![h]),
                None => self.kabar("Bangun solid dulu.", true),
            }
            return;
        }
        self.dengan_solid(move |a, id| {
            let l = a.isi_ekspor_vein(id, k);
            a.simpan_hasil(l);
        });
    }
    pub fn isi_ekspor_vein(&self, id: &str, k: usize) -> Vec<bm_core::ekspor::Hasil> {
        let Some((p, g)) = self.sv.cari(id).and_then(|i| Some((&self.sv.d.periode[i], self.sv.geo.get(id)?))) else { return vec![] };
        let off = self.v.area.off;
        if k == 0 { laporan::dtm(p, &g.b, off, waktu::sekarang()).into() } else { vec![laporan::dxf(p, &g.b, off)] }
    }

    // ---------- report block model ----------
    fn panel_vein(&self, akhir: &str) -> bool {
        self.node_terbuka(|n| n.starts_with("sv.p.") && n.ends_with(akhir))
    }
    fn perbarui_report(&mut self) {
        if !self.panel_vein(".rep") || self.sv.rep_jalan.is_some() {
            return;
        }
        let (Some(i), Some(m)) = (self.sv.d.i_aktif(), self.v.model().cloned()) else { return };
        let Some(g) = self.sv.geo.get(&self.sv.d.periode[i].id).cloned() else { return };
        let k = format!("{}|{:?}|{}|{}|{}", g.versi, self.v.kunci_model(), self.sv.versi, self.sv.cuts, self.sv.attr);
        if self.sv.rep.as_ref().is_some_and(|r| r.0 == k) {
            return;
        }
        self.sv.rep_jalan = Some(k.clone());
        let (d, u, off, kunci, cuts, attr) = (self.sv.d.clone(), self.v.atur.clone(), self.v.area.off, self.sv.kunci, self.sv.cuts.clone(), self.sv.attr.clone());
        self.kerja.terpisah(move |_| {
            let r = laporan::report(&d, i, &g.b, &m, &u, off, &cuts, &attr);
            Box::new(move |a: &mut App| {
                if a.sv.kunci == kunci {
                    a.sv.rep_jalan = None;
                    a.sv.rep = Some((k, Arc::new(r)));
                }
            })
        });
    }

    // ---------- rekonsiliasi ----------
    /// Wireframe geologi yang bisa dibandingkan: bukan permukaan dan bukan solid vein sendiri
    pub fn model_vein(&self) -> Vec<&Arc<Mesh>> {
        self.sp.ruj.muka.iter().filter(|m| !m.permukaan && !m.lain.contains_key("sv") && !m.m.t.is_empty()).map(|m| &m.m).collect()
    }
    fn kunci_rek(&self, i: usize) -> Option<String> {
        let p = &self.sv.d.periode[i];
        let g = self.sv.geo.get(&p.id)?;
        let m: Vec<_> = self.model_vein().into_iter().filter(|m| p.rek.model.contains(&m.nama)).map(|m| format!("{}{:p}", m.nama, Arc::as_ptr(m))).collect();
        let u = &self.v.atur;
        let sg = (&u.sg_kol, u.sg, self.v.model().map(|m| u.sg_kosong(m)));
        Some(format!("{}|{:?}|{}|{}|{sg:?}|{}|{m:?}", g.versi, self.sv.kini.get(&p.id), p.rek.lebar, p.par.sg, self.sv.attr))
    }
    /// Bagian rekonsiliasi yang masih sesuai solid, model, dan pilihannya
    pub fn rek_kini(&self) -> Option<&Arc<[Tubuh; 3]>> {
        let i = self.sv.d.i_aktif()?;
        let (k, t) = self.sv.rek.get(&self.sv.d.periode[i].id)?;
        (Some(k) == self.kunci_rek(i).as_ref()).then_some(t)
    }
    pub fn hitung_rek(&mut self) {
        if self.sv.rek_jalan {
            return;
        }
        self.dengan_solid(|a, id| {
            let (Some(i), Some(m), false) = (a.sv.cari(id), a.v.model().cloned(), a.sv.rek_jalan) else { return };
            let Some(k) = a.kunci_rek(i) else { return };
            let p = &a.sv.d.periode[i];
            let w: Vec<Arc<Mesh>> = a.model_vein().into_iter().filter(|m| p.rek.model.contains(&m.nama)).cloned().collect();
            if w.is_empty() {
                a.kabar("Centang minimal satu wireframe model.", true);
                return;
            }
            let (id, g) = (p.id.clone(), a.sv.geo[&p.id].b.clone());
            let (d, u, off, kunci, attr) = (a.sv.d.clone(), a.v.atur.clone(), a.v.area.off, a.sv.kunci, a.sv.attr.clone());
            a.sv.rek_jalan = true;
            a.sv.rek_galat.clear();
            a.kerja.terpisah(move |_| {
                let l: Vec<&Mesh> = w.iter().map(|m| &**m).collect();
                let r = laporan::rekonsiliasi(&d, i, &g, &l, &m, &u, off, &attr, waktu::sekarang());
                Box::new(move |a: &mut App| {
                    if a.sv.kunci != kunci {
                        return;
                    }
                    a.sv.rek_jalan = false;
                    let Some(i) = a.sv.cari(&id) else { return };
                    match r {
                        Err(e) => a.sv.rek_galat = format!("Rekonsiliasi gagal: {e}"),
                        Ok((r, t)) => {
                            a.sv.d.periode[i].hasil_rek = Some(r);
                            a.sv.rek.insert(id, (k, Arc::new(t)));
                            a.vein_berubah();
                        }
                    }
                })
            });
        });
    }
    pub fn ekspor_bagian(&mut self, k: usize) {
        let Some((p, t)) = self.sv.d.per().zip(self.rek_kini()) else { return };
        match laporan::dtm_bagian(p, k, &t[k], waktu::sekarang()) {
            Some(h) => self.simpan_hasil(h.into()),
            None => self.kabar("Bagian ini kosong.", true),
        }
    }

    // ---------- tiap frame ----------
    pub fn perbarui_vein(&mut self) {
        if self.v.blok.is_none() {
            return;
        }
        if self.sv.node != self.pilih {
            self.sv.node = self.pilih.clone();
            if let Some(id) = periode_node(&self.pilih).map(String::from) {
                self.pilih_periode(&id);
                // node flitch membuka plan-nya
                let b = self.pilih.split_once(".lv.").and_then(|(_, k)| self.sv.d.tingkat(self.sv.d.i_aktif()?).into_iter().map(|t| t.0).find(|b| js::to_fixed(b[0], 3) == k));
                if let Some(b) = b {
                    self.buka_flitch_vein(b);
                }
            }
        }
        self.pulihkan_vein();
        let (siap, tunda) = std::mem::take(&mut self.sv.lalu).into_iter().partition(|l| self.sv.geo.contains_key(&l.0));
        self.sv.lalu = tunda;
        for (_, f) in siap as Vec<(String, Aksi)> {
            f(self);
        }
        self.perbarui_report();
        self.gambar_vein();
    }
    /// Geometri yang dibutuhkan sekarang tetapi belum ada disusun ulang di latar
    fn pulihkan_vein(&mut self) {
        let s = &self.sv;
        if s.jalan.is_some() {
            return;
        }
        let aktif = s.d.per().filter(|p| (s.tampil && !self.terdaftar_vein(&p.id) && !self.v.dua_d) || self.panel_vein(".rep") || self.panel_vein(".res")).map(|p| &p.id);
        let l = s.pulih.iter().chain(s.lalu.iter().map(|l| &l.0)).chain(aktif);
        let i = l.filter(|id| !s.geo.contains_key(*id) && !s.gagal(id)).filter_map(|id| s.cari(id)).find(|&i| s.d.periode[i].hasil.is_some() && !s.d.periode[i].basi);
        if let Some(i) = i {
            self.susun_vein(i, false);
        }
    }
    /// Poligon vein periode aktif di plan flitch yang sedang dibuka
    fn di_plan(&self, b: [f64; 2]) -> bool {
        let s = &self.v.say.slab(&self.v.area)[0];
        b[0] > s.lo + 1e-5 && b[0] <= s.hi + 1e-5
    }
    fn gambar_vein(&mut self) {
        let (v, s) = (&self.v, &self.sv);
        let datar = v.say.geom(&v.area).datar;
        let slab = if v.dua_d { v.say.slab(&v.area) } else { vec![] };
        let off = v.area.off;
        let sunting = self.dig.edit.as_ref().and_then(|e| e.vein.clone());
        let pakai = self.node_terbuka(|n| n.starts_with("sv")) || sunting.is_some() || self.dig.digit.as_ref().is_some_and(|d| d.vein.is_some());
        let k = format!("{}|{}|{}|{slab:?}|{off:?}|{sunting:?}|{:?}", s.versi, s.tampil, pakai, self.flitch_vein());
        if s.garis.0 != k {
            let di = |p: P3| slab.iter().all(|s| (s.lo..=s.hi).contains(&s.jarak(p)));
            let mut titik = vec![];
            if s.tampil && pakai {
                for q in s.d.titik_layar(Some(self.flitch_vein())) {
                    let p = [q.p[0] - off[0], q.p[1] - off[1], q.p[2]];
                    // plan: titik sudah dipilih per flitch, Z atapnya boleh di luar tebal sayatan
                    if (v.dua_d && datar) || di(p) {
                        titik.push((p, format!("{} Z {}", if q.id.is_empty() { &q.kode } else { &q.id }, js::to_fixed(q.p[2], 2)).trim().to_string()));
                    }
                }
            }
            let mut garis = vec![];
            for (i, x) in s.d.per().into_iter().flat_map(|p| &p.poligon).enumerate().filter(|x| s.tampil && x.1.aktif && sunting.as_ref() != Some(&x.1.id)) {
                if v.dua_d && datar && !self.di_plan(x.b) {
                    continue;
                }
                for j in 0..x.p.len() {
                    let [a, b] = [x.p[j], x.p[(j + 1) % x.p.len()]].map(|q| [q[0], q[1], x.b[0]]);
                    let g = if v.dua_d && !datar { sp::potong_ruas(a, b, &slab) } else { Some([a, b]) };
                    garis.extend(g.map(|g| (g, rgb(PALET[i % PALET.len()]))));
                }
            }
            self.sv.titik = (k.clone(), titik);
            self.sv.garis = (k, garis);
        }
        self.muka_vein();
    }
    /// Solid yang tidak didaftarkan dan bagian rekonsiliasi, hanya di 3D
    fn muka_vein(&mut self) {
        let s = &self.sv;
        let i = s.d.i_aktif().filter(|_| s.tampil && !self.v.dua_d);
        let g = i.and_then(|i| s.geo.get(&s.d.periode[i].id).filter(|_| !self.terdaftar_vein(&s.d.periode[i].id)));
        let rek = i.and_then(|_| self.rek_kini());
        let k = i.map_or(String::new(), |i| {
            let p = &s.d.periode[i];
            let pulau: Vec<bool> = p.hasil.iter().flat_map(|h| &h.pulau).map(|s| s.tampak).collect();
            format!("{}|{:?}|{pulau:?}|{:?}|{:?}|{:?}", p.nama, g.map(|g| g.versi), rek.map(Arc::as_ptr), p.rek.tampak, self.v.area.off)
        });
        if s.muka.0 == k {
            return;
        }
        let mut o = vec![];
        if let Some(i) = i {
            let (p, off) = (&s.d.periode[i], self.v.area.off);
            let mut l: Vec<(Mesh, [u8; 3], f32)> = vec![];
            if let Some(g) = g {
                l.extend(self.muka_baru(p, &g.b).into_iter().filter(|m| m.tampak).map(|m| (Arc::unwrap_or_clone(m.m), m.warna, 0.7)));
            }
            for (b, t) in laporan::BAGIAN.iter().zip(rek.iter().flat_map(|r| r.iter())).zip(p.rek.tampak).filter(|x| x.1).map(|x| x.0) {
                l.extend(t.isi.iter().enumerate().map(|(k, (m, _))| {
                    let n = if t.isi.len() > 1 { format!(" #{}", k + 1) } else { String::new() };
                    (Mesh { nama: format!("{} {}{n}", b.nama, p.nama), ..m.clone() }, rgb(b.warna), 0.6)
                }));
            }
            o.extend(l.into_iter().filter(|m| !m.0.v.is_empty()).map(|(m, w, op)| {
                let q = m.v[0];
                let isi = susun(&m, &sp::bayangan(&m, Warna::Satu(w), Bayang::Lembut), off, [q[0] - off[0], q[1] - off[1], q[2]], None);
                Tubuh3 { versi: versi(), isi: Arc::new(isi), op, nama: m.nama, warna: w }
            }));
        }
        self.sv.muka = (k, o);
    }
    pub fn ruas_vein(&self, asal: P3) -> impl Iterator<Item = Ruas> + '_ {
        let t = move |p: P3| -> [f32; 3] { std::array::from_fn(|k| (p[k] - asal[k]) as f32) };
        let w = |c: [u8; 3]| [c[0], c[1], c[2], 255];
        let garis = self.sv.garis.1.iter().map(move |(g, c)| Ruas { a: t(g[0]), b: t(g[1]), warna: w(*c), tebal: 3.0 });
        garis.chain(self.sv.titik.1.iter().flat_map(move |(p, _)| [(7.0, [255; 3]), (5.0, TITIK)].map(|(l, c)| Ruas { a: t(*p), b: t(*p), warna: w(c), tebal: l })))
    }
    /// Titik atap, lalu poligon vein, di bawah kursor Penampang 2D mendatar
    pub fn keterangan_vein(&self, k: Pos2) -> Option<String> {
        let v = &self.v;
        if !v.dua_d || !v.say.geom(&v.area).datar || self.dig.digit.is_some() || self.dig.edit.is_some() || !self.pilih.starts_with("sv") {
            return None;
        }
        let off = v.area.off;
        let ke = |p: &P3| v.p2.ke_layar([p[0] + off[0], p[1] + off[1]], v.layar, v.zx);
        let t = self.sv.titik.1.iter().map(|q| ((ke(&q.0) - k).length(), q)).filter(|q| q.0 < 8.0).min_by(|a, b| a.0.total_cmp(&b.0));
        t.map(|q| format!("Titik atap {}", q.1.1)).or_else(|| {
            let q = v.p2.dari_layar(k, v.layar, v.zx);
            let q = [q[0] - off[0], q[1] - off[1]];
            let x = self.sv.d.per().filter(|_| self.sv.tampil)?.poligon.iter().filter(|x| x.aktif && self.di_plan(x.b) && dalam(&x.p, q[0], q[1])).min_by(|a, b| a.luas().total_cmp(&b.luas()))?;
            Some(format!("Vein {}\nRL {}–{} · {} m² · {}", x.label(), f2(x.b[0]), f2(x.b[1]), js::to_fixed(x.luas(), 1), x.asal()))
        })
    }
}
fn silang(p: &[P2]) -> &'static str {
    if vein::geometri::sederhana(&vein::geometri::bersih(p)) { "" } else { " Garisnya memotong dirinya sendiri: perbaiki bentuknya sebelum membangun solid." }
}
