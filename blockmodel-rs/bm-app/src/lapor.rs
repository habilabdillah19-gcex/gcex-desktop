//! Reporting block model, ringkasan per RL, permukaan Topo × Pit, dan batas permukaan blok: keadaan dan pekerjaan latarnya.
use crate::App;
use crate::sesi::Dialog;
use crate::tampil::versi;
use bm_core::reporting::{self as rp, Asal, Atur, Hasil, HasilPit, Metode, Poligon, Progres, Sumber};
use bm_core::ringkas::{self, Ringkas};
use bm_core::topopit as tp;
use bm_core::{berkas, js, mesh, waktu};
use serde_json::json;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Slot {
    Pit,
    Atas,
    Bawah,
}
/// Hasil hitungan beserta masukannya; masukan yang berubah = hasilnya basi.
pub struct Jadi<T> {
    pub h: Arc<T>,
    kunci: String,
    /// kunci memuat alamat permukaannya: ditahan supaya tidak terpakai permukaan lain
    _ruj: Arc<bm_core::rujukan::Rujukan>,
    pub jam: i64,
}
/// Isian panel Per desain pit & progres topo-ke-topo
pub struct AturProgres {
    pub topo_mode: bool,
    pub topo: Option<Asal>,
    pub pit: Vec<Asal>,
    pub atas: Option<Asal>,
    pub bawah: Option<Asal>,
    pub semua: bool,
}
impl Default for AturProgres {
    fn default() -> Self {
        AturProgres { topo_mode: false, topo: None, pit: vec![], atas: None, bawah: None, semua: true }
    }
}
#[derive(Default)]
pub struct Lapor {
    /// block model yang disetel; berganti nama = setelan kembali ke bawaan
    model: String,
    versi_model: u64,
    nomor: Option<u64>,
    pub atur: Option<Atur>,
    pub hasil: Option<Jadi<Hasil>>,
    /// blok yang masuk laporan terakhir (indeks blok block model)
    pub terlapor: Option<(u64, Arc<Vec<bool>>)>,
    /// hanya blok terlapor yang tampil dan dihitung
    pub hanya: bool,
    pub ci: usize,
    pub metode: Option<Jadi<Metode>>,
    pub prog: AturProgres,
    pub pit: Option<Jadi<HasilPit>>,
    pub ci_pit: usize,
    pub rl: Option<ringkas::Atur>,
    pub ringkas: Option<Jadi<Ringkas>>,
    pub maju: Option<String>,
    pub batal: Arc<AtomicBool>,
    /// hitungan yang berjalan: nomor dan namanya
    pub jalan: Option<(u64, &'static str)>,
    pub galat: String,
    // ---- Topo × Pit ----
    /// pilihan sumber topografi / desain pit; kosong = otomatis
    pub sumber_tp: [String; 2],
    pub gabung_jalan: bool,
    pub pesan_tp: (String, bool),
    batas: Option<(String, Arc<Vec<bool>>)>,
    batas_jalan: Option<String>,
    tunggu: bool,
    garis: Option<(String, Arc<Vec<tp::Lin>>)>,
    garis_jalan: Option<String>,
    /// batas dan blok terlapor yang sedang terpasang di setelan block model
    pasang: (String, u64),
    sumber: Option<(String, Sumber)>,
    poligon: Option<(String, Arc<Vec<Poligon>>)>,
}
impl Lapor {
    /// Permukaan ke-`i` dilepas dari Data Referensi: pilihan yang memakainya ikut lepas, urutan sesudahnya bergeser.
    pub fn hapus_muka(&mut self, i: usize) {
        if let Some(o) = &mut self.atur {
            o.hapus_muka(i);
        }
        let geser = |a: Asal| match a {
            Asal::Muka(k) if k == i => None,
            Asal::Muka(k) if k > i => Some(Asal::Muka(k - 1)),
            a => Some(a),
        };
        let p = &mut self.prog;
        for a in [&mut p.topo, &mut p.atas, &mut p.bawah] {
            *a = a.and_then(geser);
        }
        p.pit = p.pit.iter().filter_map(|&a| geser(a)).collect();
    }
    /// String ke-`i` dilepas dari Data Referensi: poligon laporan yang memakainya ikut lepas, urutan sesudahnya bergeser.
    pub fn hapus_tali(&mut self, i: usize) {
        if let Some(o) = &mut self.atur {
            o.hapus_tali(i);
        }
    }
    /// Sumber yang sudah disusun, tanpa menyusun ulang
    pub fn sumber_siap(&self) -> Option<&Sumber> {
        self.sumber.as_ref().map(|s| &s.1)
    }
    /// Batas permukaan dipilih tetapi topengnya belum mengikuti data: angka yang memakai saringan blok belum boleh keluar.
    pub fn menunggu_batas(&self) -> bool {
        self.tunggu
    }
    pub fn bersihkan_macet(&mut self) {
        if self.jalan.take().is_some() {
            self.galat = "Hitungan berhenti karena galat tak terduga.".into();
        }
        (self.maju, self.gabung_jalan, self.batas_jalan, self.garis_jalan) = (None, false, None, None);
    }
}

impl App {
    /// Batas permukaan blok yang dipilih: "", "bawah", atau "pit" (`BX.ui.tpB`)
    pub fn batas_blok(&self) -> &str {
        self.v.atur.lain().get("tpB").and_then(|v| v.as_str()).filter(|t| ["bawah", "pit"].contains(t)).unwrap_or("")
    }
    pub fn setel_batas_blok(&mut self, t: &str) {
        self.v.atur.lain_mut().insert("tpB".into(), json!(t));
        self.atur_berubah();
    }
    /// Topografi, pit, dan permukaan referensi untuk hitungan. `None` = masih disusun.
    pub fn sumber_lapor(&mut self) -> Option<Sumber> {
        let d = self.dasar_kini()?;
        let off = self.v.area.off;
        let k = self.kunci_sumber();
        if self.lp.sumber.as_ref().is_none_or(|s| s.0 != k) {
            let mut ruj = bm_core::rujukan::Rujukan::default();
            ruj.muka = self.sp.ruj.muka.clone();
            let [topo, pit] = d.penuh.clone();
            self.lp.sumber = Some((k, Sumber { topo, pit, ruj: Arc::new(ruj), off, poligon: vec![], memo: Default::default() }));
        }
        self.lp.sumber.as_ref().map(|s| s.1.clone())
    }
    fn kunci_sumber(&self) -> String {
        self.sp.ruj.muka.iter().fold(format!("{}|{}|{:?}", self.nomor, self.tanda_dasar(), self.v.area.off), |t, m| t + &format!("|{:p}{}{}", Arc::as_ptr(&m.m), m.permukaan, m.m.nama))
    }
    /// Poligon area yang bisa dipilih
    pub fn poligon_lapor(&mut self) -> Arc<Vec<Poligon>> {
        let k = format!("{}|{}|{}|{}|{:?}", self.nomor, self.dig.versi, self.tb.versi, self.sp.versi_ruj, self.v.area.off);
        if self.lp.poligon.as_ref().is_none_or(|p| p.0 != k) {
            let dig: Vec<_> = self.dig.l.iter().filter(|g| g.tutup && g.induk.is_none()).map(|g| (g.no, g.titik.iter().map(|p| [p[0], p[1]]).collect())).collect();
            let am = self.tb.am.data.poligon.iter().filter(|x| x.aktif).map(|x| x.titik.clone()).collect();
            self.lp.poligon = Some((k, Arc::new(rp::poligon_tersedia(&self.sp.ruj, &dig, am, self.v.area.off))));
        }
        self.lp.poligon.as_ref().unwrap().1.clone()
    }
    /// Setelan dan hasil laporan milik satu project dan satu block model. Project berganti = semuanya kosong, termasuk hitungan yang
    /// balasannya tidak akan datang lagi. Model bernama lain = setelan dan hasil kosong. Model yang sama diimpor ulang atau bloknya
    /// berubah = setelan tetap, blok terlapor dan hitungan yang berjalan dilepas karena nomor bloknya sudah lain.
    fn ganti_lapor(&mut self) {
        let model = self.v.kunci_model().0;
        if self.lp.nomor != Some(self.nomor) {
            self.lp.batal.store(true, Ordering::Relaxed);
            self.lp = Lapor { nomor: Some(self.nomor), pasang: std::mem::take(&mut self.lp.pasang), ..Default::default() };
        }
        if self.lp.versi_model == model {
            return;
        }
        let l = &mut self.lp;
        l.versi_model = model;
        l.batal.store(true, Ordering::Relaxed);
        (l.jalan, l.maju, l.hanya, l.terlapor) = (None, None, false, None);
        if let Some(m) = self.v.model().map(|m| m.nama.clone()).filter(|m| *m != l.model) {
            l.model = m;
            (l.atur, l.rl, l.hasil, l.metode, l.pit, l.ringkas) = Default::default();
            (l.prog, l.ci, l.ci_pit, l.galat) = Default::default();
        }
    }
    /// Setelan laporan untuk block model yang sekarang (`rpO`)
    pub fn siapkan_lapor(&mut self) {
        self.ganti_lapor();
        let Some(m) = self.v.model().cloned() else {
            self.lp.atur = None;
            return;
        };
        if self.lp.atur.is_none() {
            let topo = self.proyek.as_ref().is_some_and(|p| crate::lapis::Spasial::ada_topo(&p.data));
            self.lp.atur = Some(Atur::bawaan(&m, &self.v.atur, self.v.flitch.map(|f| f.1), topo));
        }
        if self.lp.rl.is_none() {
            let b = self.bangku();
            let cut_attr = self.elemen_rl().first().cloned().unwrap_or_default();
            self.lp.rl = Some(ringkas::Atur { tinggi: js::r_fixed(b[0] - b[1], 3), acuan: b[1], cut: String::new(), cut_attr, pit: false, topo: false, sembunyi_nol: true });
        }
    }
    /// Tanda semua yang memengaruhi angka laporan selain setelannya sendiri
    fn tanda_bahan(&self) -> String {
        let u = &self.v.atur;
        format!("{:?}|{}|{}|{}|{}|{}|{}|{}|{:?}", self.v.kunci_model().0, self.tanda_dasar(), self.sp.versi_data, self.kunci_sumber(), u.sg_kol, u.sg, u.sg_kosong(self.v.model().map_or(&Default::default(), |m| m)), u.sub_cara(), u.sub_isian())
    }
    fn kunci_reporting(&self) -> String {
        let mut o = self.lp.atur.clone();
        // satuan disimpan di HashMap: urutannya tidak tetap
        let s: std::collections::BTreeMap<_, _> = o.as_mut().map(|o| std::mem::take(&mut o.satuan)).into_iter().flatten().collect();
        // string dikenali dari isinya, bukan urutannya: isinya bisa berganti di tempat yang sama
        let tali = |p: &str| p.strip_prefix("st:").and_then(|p| p.split(':').next()?.parse::<usize>().ok()).and_then(|i| self.sp.ruj.tali.get(i)).map(|t| (t.nama.clone(), Arc::as_ptr(&t.g)));
        let poli = o.as_ref().filter(|o| !o.poligon.is_empty()).map(|o| (self.dig.versi, self.tb.versi, tali(&o.poligon)));
        format!("{}|{o:?}|{s:?}|{poli:?}", self.tanda_bahan())
    }
    fn kunci_pit(&self) -> String {
        let p = &self.lp.prog;
        format!("{}|{}|{:?}|{:?}|{:?}|{:?}|{}", self.kunci_reporting(), p.topo_mode, p.topo, p.pit, p.atas, p.bawah, p.semua)
    }
    fn kunci_rl(&self) -> String {
        let o = self.lp.rl.clone().map(|o| ringkas::Atur { sembunyi_nol: true, ..o });
        format!("{}|{o:?}|{:?}", self.tanda_bahan(), self.elemen_rl())
    }
    pub fn basi(&self) -> [bool; 4] {
        let k = self.kunci_reporting();
        let b = |t: Option<&String>, k: &str| t.is_some_and(|t| t != k);
        let l = &self.lp;
        [b(l.hasil.as_ref().map(|j| &j.kunci), &k), b(l.metode.as_ref().map(|j| &j.kunci), &k), b(l.pit.as_ref().map(|j| &j.kunci), &self.kunci_pit()), b(l.ringkas.as_ref().map(|j| &j.kunci), &self.kunci_rl())]
    }
    /// Jalankan satu hitungan di latar; yang dimulai belakangan menggantikan yang sebelumnya.
    #[allow(clippy::type_complexity)]
    fn hitung_lapor<T: Send + 'static>(&mut self, n: &'static str, kerja: impl FnOnce(&dyn Fn(String)) -> Result<T, String> + Send + 'static, jadi: impl FnOnce(&mut App, T) + Send + 'static) {
        let id = versi();
        let model = self.v.kunci_model().0;
        self.lp.jalan = Some((id, n));
        self.lp.galat.clear();
        self.kerja.terpisah(move |lapor| {
            let r = kerja(&|t| {
                lapor(Box::new(move |a: &mut App| {
                    if a.lp.jalan.is_some_and(|j| j.0 == id) {
                        a.lp.maju = Some(t);
                    }
                }))
            });
            Box::new(move |a: &mut App| {
                if a.lp.jalan.is_none_or(|j| j.0 != id) {
                    return;
                }
                (a.lp.jalan, a.lp.maju) = (None, None);
                if a.v.kunci_model().0 != model {
                    return;
                }
                match r {
                    Ok(t) => jadi(a, t),
                    Err(e) => a.lp.galat = e,
                }
            })
        });
    }
    fn bahan_lapor(&mut self) -> Option<(Arc<bm_core::model::Model>, bm_core::pilih::Atur, Atur, Sumber)> {
        self.siapkan_lapor();
        let (m, o) = (self.v.model().cloned()?, self.lp.atur.clone()?);
        let Some(mut s) = self.sumber_lapor() else {
            self.lp.galat = "Permukaan topografi / pit masih disusun. Coba lagi sebentar.".into();
            return None;
        };
        if !o.poligon.is_empty() {
            s.poligon = self.poligon_lapor().to_vec();
        }
        Some((m, self.v.atur.clone(), o, s))
    }
    /// `rpRun`. `tampil` = sesudahnya hanya blok terlapor yang tampil.
    pub fn jalankan_reporting(&mut self, tampil: bool) {
        let Some((m, u, o, s)) = self.bahan_lapor() else { return };
        let (k, r) = (self.kunci_reporting(), s.ruj.clone());
        self.hitung_lapor("Menghitung reporting", move |_| rp::hitung(&m, &u, &o, &s, None).map(|mut h| (Arc::new(std::mem::take(&mut h.topeng)), h)), move |a, (t, h)| {
            a.lp.ci = a.lp.ci.min(h.cut.len().saturating_sub(1));
            a.lp.terlapor = Some((versi(), t));
            a.lp.hasil = Some(Jadi { h: Arc::new(h), kunci: k, _ruj: r, jam: waktu::sekarang() });
            if a.pilih == "bm.rep.2" || a.pilih == "bm.rep" {
                a.pilih = "bm.rep.3".into();
            }
            if tampil {
                a.tampilkan_terlapor(true);
            }
        });
    }
    /// `rpShow`
    pub fn tampilkan_terlapor(&mut self, on: bool) {
        if on && self.lp.terlapor.is_none() {
            return self.jalankan_reporting(true);
        }
        self.lp.hanya = on;
        if on {
            self.v.tampak = true;
        }
    }
    pub fn jalankan_metode(&mut self) {
        let Some((m, u, o, s)) = self.bahan_lapor() else { return };
        let (k, r) = (self.kunci_reporting(), s.ruj.clone());
        self.hitung_lapor("Menghitung kedua metode tonase", move |_| rp::metode(&m, &u, &o, &s), move |a, h| a.lp.metode = Some(Jadi { h: Arc::new(h), kunci: k, _ruj: r, jam: waktu::sekarang() }));
    }
    pub fn jalankan_progres(&mut self) {
        let Some((m, u, o, s)) = self.bahan_lapor() else { return };
        let (k, r) = (self.kunci_pit(), s.ruj.clone());
        let p = &self.lp.prog;
        let g = if p.topo_mode { Progres::Topo { atas: p.atas, bawah: p.bawah, semua: p.semua } } else { Progres::Pit { topo: p.topo, pit: p.pit.clone() } };
        self.hitung_lapor("Menghitung per permukaan", move |_| rp::progres(&m, &u, &o, &s, &g), move |a, h| {
            a.lp.ci_pit = a.lp.ci_pit.min(h.baris[0].1.cut.len().saturating_sub(1));
            a.lp.pit = Some(Jadi { h: Arc::new(h), kunci: k, _ruj: r, jam: waktu::sekarang() });
        });
    }
    /// Atribut ringkasan per RL (`bsAttrs`): elemen laporan yang nilainya tersimpan
    pub fn elemen_rl(&self) -> Vec<String> {
        let Some(m) = self.v.model() else { return vec![] };
        // dari file hanya atribut angka yang tersimpan; atribut kalkulasi tidak ada di sana
        let st = m.mdl["st"].as_array().filter(|_| self.rl_dari_berkas());
        let ada = |a: &String| m.num.contains_key(a) && st.is_none_or(|l| l.iter().any(|s| s["name"] == a.as_str() && s["type"] != 3));
        let mut l: Vec<_> = self.v.atur.centang(m).into_iter().filter(ada).collect();
        if l.is_empty() {
            l.extend(Some(self.v.atur.attr.clone()).filter(ada));
        }
        l
    }
    /// Sebagian blok saja yang dimuat: ringkasannya dihitung dari file .mdl.
    pub fn rl_dari_berkas(&self) -> bool {
        self.v.model().is_some_and(|m| m.mdl["flt"].as_str().is_some_and(|f| !f.is_empty()))
    }
    pub fn jalankan_ringkas(&mut self) {
        self.siapkan_lapor();
        let (Some(m), Some(o)) = (self.v.model().cloned(), self.lp.rl.clone()) else { return };
        let Some(s) = self.sumber_lapor() else {
            self.lp.galat = "Permukaan topografi / pit masih disusun. Coba lagi sebentar.".into();
            return;
        };
        let a = self.elemen_rl();
        let o = ringkas::Atur { cut_attr: if a.contains(&o.cut_attr) { o.cut_attr } else { a.first().cloned().unwrap_or_default() }, ..o };
        self.lp.rl = Some(o.clone());
        let (u, k, r) = (self.v.atur.clone(), self.kunci_rl(), s.ruj.clone());
        let letak = self.rl_dari_berkas().then(|| self.sumber.clone());
        let batal = Arc::new(AtomicBool::new(false));
        self.lp.batal = batal.clone();
        let tmp = self.tmp();
        let kerja = move |lapor: &dyn Fn(String)| {
            let b = ringkas::Batas { pit: if o.pit { Some(s.z(Asal::Pit, false).ok_or("Desain pit belum ada.")?) } else { None }, topo: if o.topo { Some(s.z(Asal::Topo, true).ok_or("Topografi belum ada.")?) } else { None }, off: s.off };
            let Some(l) = letak else { return ringkas::dari_model(&m, &u, &o, &a, &b) };
            let mut akhir = Instant::now();
            let mut lanjut = |p: u32, n: usize| {
                if akhir.elapsed().as_millis() > 200 {
                    akhir = Instant::now();
                    lapor(format!("Membaca seluruh file: {p}% · {} blok", js::ribuan(n)));
                }
                !batal.load(Ordering::Relaxed)
            };
            let (p, sementara) = crate::sesi::siapkan(&l, &tmp)?;
            let baca = || {
                let mut f = std::io::BufReader::with_capacity(1 << 20, std::fs::File::open(&p).map_err(|e| bm_core::folder::galat_io(&e))?);
                let h = bm_core::mdl::baca_kepala(&mut f, "sumber.mdl")?;
                ringkas::dari_berkas(&mut f, &h, &m, &u, &o, &a, &b, &mut lanjut)
            };
            let h = { baca }();
            if sementara {
                let _ = std::fs::remove_file(&p);
            }
            h
        };
        self.hitung_lapor("Menghitung ringkasan per RL", kerja, move |a, h| a.lp.ringkas = Some(Jadi { h: Arc::new(h), kunci: k, _ruj: r, jam: waktu::sekarang() }));
    }
    /// Simpan salah satu hasil sebagai CSV
    pub fn lapor_csv(&mut self, j: usize) {
        let l = &self.lp;
        let jam = |ms: i64| (waktu::id(ms), waktu::tanggal(waktu::sekarang()));
        let h = match j {
            0 => l.hasil.as_ref().map(|h| { let (j, t) = jam(h.jam); h.h.csv(&j, &t) }),
            1 => l.metode.as_ref().map(|h| h.h.csv(&waktu::id(h.jam))),
            2 => l.pit.as_ref().map(|h| { let (j, t) = jam(h.jam); h.h.csv(l.ci_pit, &j, &t) }),
            _ => l.ringkas.as_ref().map(|h| h.h.csv()),
        };
        match h {
            Some((n, t)) => self.simpan_hasil(vec![(n, t.into_bytes())]),
            None => self.kabar("Belum ada hasil. Hitung dulu.", true),
        }
    }
    /// `RPX.pilihFile`: survei dibaca, disimpan di Data Referensi beserta titik aslinya, lalu dipilih.
    pub fn impor_survei(&mut self, slot: Slot, f: PathBuf) {
        let n = crate::ui_spasial::nama(&f);
        let off = self.v.area.off;
        self.latar(format!("Membaca {n}…"), move || {
            let r = crate::ui_spasial::baca(&f).and_then(|u| {
                let p: Vec<_> = if berkas::ekstensi(&n) == "dtm" { mesh::baca(&[(n.clone(), u)], true)?.0.swap_remove(0).v } else { berkas::baca_garis(&u, &n, true)?.into_iter().flat_map(|r| r.p).collect() };
                let p: Vec<_> = p.into_iter().filter(|p| p.iter().all(|v| v.is_finite())).map(|p| [p[0] - off[0], p[1] - off[1], p[2]]).collect();
                if p.len() < 3 { Err("tidak ada titik berkoordinat lengkap (E, N, RL) di file ini".into()) } else { Ok(tp::survei(&n, p, off)) }
            });
            Box::new(move |a: &mut App| match r {
                Err(e) => a.lp.galat = format!("{n}: {e}"),
                Ok(m) => {
                    a.lp.galat.clear();
                    let l = &mut a.sp.ruj.muka;
                    let i = match l.iter().position(|w| w.lain.get("survei").is_some_and(|v| *v == true) && w.m.nama == n) {
                        Some(i) => {
                            l[i] = m;
                            i
                        }
                        None => {
                            l.push(m);
                            l.len() - 1
                        }
                    };
                    let (p, k) = (&mut a.lp.prog, Asal::Muka(i));
                    match slot {
                        Slot::Pit if !p.pit.contains(&k) => p.pit.push(k),
                        Slot::Pit => {}
                        Slot::Atas => p.atas = Some(k),
                        Slot::Bawah => p.bawah = Some(k),
                    }
                    a.rujukan_berubah();
                }
            })
        });
    }

    // ---------- Topo × Pit ----------
    /// Kunci sumber topografi dan desain pit yang terpakai
    pub fn kunci_tp(&self, s: &Sumber) -> [Option<String>; 2] {
        [tp::kunci(s, false, &self.lp.sumber_tp[0]), tp::kunci(s, true, &self.lp.sumber_tp[1])]
    }
    /// `TP.gabung`
    pub fn gabungkan(&mut self) {
        self.pilih = "sp.tp".into();
        if self.lp.gabung_jalan {
            return;
        }
        let Some(s) = self.sumber_lapor() else {
            self.lp.pesan_tp = ("Permukaan topografi / pit masih disusun. Coba lagi sebentar.".into(), true);
            return;
        };
        let k = self.kunci_tp(&s);
        let [Some(t), Some(p)] = k.clone() else {
            let l: Vec<&str> = [(&k[0], "topografi"), (&k[1], "desain pit")].iter().filter(|x| x.0.is_none()).map(|x| x.1).collect();
            self.lp.pesan_tp = (format!("Perlu topografi dan desain pit (Data Spasial, atau permukaan DTM di Data Referensi). Belum ada: {}.", l.join(" & ")), true);
            return;
        };
        if t == p {
            self.lp.pesan_tp = ("Topografi dan desain pit tidak boleh permukaan yang sama.".into(), true);
            return;
        }
        self.lp.gabung_jalan = true;
        let warna = self.sp.atur.topo_warna;
        self.latar("Menggabungkan topografi × desain pit…".into(), move || {
            let t0 = Instant::now();
            let r = tp::bangun(&s, &t, &p);
            let ms = t0.elapsed().as_millis() as i64;
            Box::new(move |a: &mut App| {
                a.lp.gabung_jalan = false;
                let g = match r {
                    Ok(g) => g,
                    Err(e) => {
                        a.lp.pesan_tp = (format!("Gagal: {e}"), true);
                        return;
                    }
                };
                a.lp.pesan_tp = (format!("{}: {} titik, {} segitiga, {} titik garis potong ({ms} ms). Sumber: {} × {} (tampilan sumbernya dimatikan; nyalakan lagi bila perlu).", tp::NAMA, js::ribuan(g.v.len()), js::ribuan(g.t.len()), js::ribuan(g.n_potong), tp::nama(Some(&t)), tp::nama(Some(&p))), false);
                let i = tp::letak(&a.sp.ruj);
                let m = tp::muka(&s, &t, &p, g, ms, i.map(|i| &a.sp.ruj.muka[i]), warna);
                let l = &mut a.sp.ruj.muka;
                match i {
                    Some(i) => l[i] = m,
                    None => l.push(m),
                }
                if t == tp::TOPO {
                    a.sp.atur.topo = false;
                }
                if p == tp::PIT {
                    a.sp.atur.pit = false;
                }
                for k in [&t, &p] {
                    if let Some(m) = k.strip_prefix("md:").and_then(|n| a.sp.ruj.muka.iter_mut().find(|m| m.permukaan && !m.lain.contains_key("gab") && m.m.nama == n)) {
                        m.tampak = false;
                    }
                }
                a.rujukan_berubah();
            })
        });
    }
    pub fn ekspor_gabungan(&mut self) {
        let Some(m) = tp::letak(&self.sp.ruj).map(|i| self.sp.ruj.muka[i].m.clone()) else {
            self.kabar("Belum ada permukaan gabungan.", true);
            return;
        };
        let (n, s, d) = tp::ekspor(&m);
        self.simpan_hasil(vec![(format!("{n}.str"), s.into_bytes()), (format!("{n}.dtm"), d.into_bytes())]);
    }
    pub fn setel_garis_gabungan(&mut self, on: bool) {
        if let Some(i) = tp::letak(&self.sp.ruj) {
            self.sp.ruj.muka[i].lain["gab"]["garis"] = json!(on);
            self.rujukan_berubah();
        }
    }
    pub fn tanya_hapus_gabungan(&mut self) {
        let Some(m) = tp::letak(&self.sp.ruj).map(|i| self.sp.ruj.muka[i].m.nama.clone()) else { return };
        self.dialog = Some(Dialog::Tanya(
            format!("Hapus permukaan {m}?"),
            "Topografi dan desain pitnya tidak ikut terhapus. Permukaan ini bisa digabungkan lagi kapan saja.".into(),
            "Hapus".into(),
            Box::new(|a| {
                if let Some(i) = tp::letak(&a.sp.ruj) {
                    a.sp.ruj.muka.remove(i);
                    a.lp.hapus_muka(i);
                    a.lp.pesan_tp = Default::default();
                    a.rujukan_berubah();
                }
            }),
        ));
    }
    /// Garis kontur topografi dan jenjang pit di atas permukaan gabungan
    pub fn garis_gabungan(&self) -> Option<&[tp::Lin]> {
        let m = self.sp.ruj.muka.iter().find(|m| m.lain.contains_key("gab"))?;
        (m.tampak && tp::garis_tampil(m)).then(|| self.lp.garis.as_ref().map(|g| &g.1[..]))?
    }

    // ---------- tiap frame ----------
    /// Batas permukaan blok, blok terlapor, dan garis gabungan mengikuti datanya.
    pub fn perbarui_lapor(&mut self) {
        self.ganti_lapor();
        let model = self.v.kunci_model().0;
        let b = self.batas_blok().to_string();
        let ada_gab = tp::letak(&self.sp.ruj).is_some();
        let s = if self.v.blok.is_some() && !b.is_empty() || ada_gab { self.sumber_lapor() } else { None };
        self.lp.tunggu = !b.is_empty() && self.v.blok.is_some() && s.is_none();
        if !b.is_empty()
            && let (Some(s), Some(m)) = (&s, self.v.model().cloned())
        {
            let [t, p] = self.kunci_tp(s);
            let k = format!("{model}|{b}|{}|{}", tp::tanda(s, t.as_deref()), tp::tanda(s, p.as_deref()));
            self.lp.tunggu = self.lp.batas.as_ref().is_none_or(|x| x.0 != k);
            if self.lp.batas_jalan.is_none() && self.lp.tunggu {
                self.lp.batas_jalan = Some(k.clone());
                let s = s.clone();
                self.latar("Menghitung batas permukaan blok…".into(), move || {
                    // tanpa topografi atau pit tidak ada blok yang lolos, sama dengan HTML
                    let bit = if b == "pit" { tp::ANTARA } else { tp::BAWAH };
                    let v: Vec<bool> = tp::topeng(&s, &m, t.as_deref(), p.as_deref()).into_iter().map(|q| q & bit != 0).collect();
                    Box::new(move |a: &mut App| {
                        a.lp.batas_jalan = None;
                        a.lp.batas = Some((k, Arc::new(v)));
                    })
                });
            }
        }
        if ada_gab && let Some(s) = s {
            let i = tp::letak(&self.sp.ruj).unwrap();
            let k = format!("{:p}|{}", Arc::as_ptr(&self.sp.ruj.muka[i].m), self.lp.sumber.as_ref().unwrap().0);
            if self.lp.garis_jalan.is_none() && self.lp.garis.as_ref().is_none_or(|g| g.0 != k) {
                self.lp.garis_jalan = Some(k.clone());
                let m = self.sp.ruj.muka[i].clone();
                let nomor = self.nomor;
                self.kerja.terpisah(move |_| {
                    let g = tp::garis(&s, &m);
                    Box::new(move |a: &mut App| {
                        a.lp.garis_jalan = None;
                        if a.nomor == nomor {
                            a.lp.garis = Some((k, Arc::new(g)));
                            a.sp.versi_ruj = versi();
                        }
                    })
                });
            }
        }
        // gabungan kedua batas dipasang di setelan block model: berlaku untuk tampilan, tabel, dig block, dan as-mined
        let n = self.v.model().map_or(0, |m| m.n);
        let batas = self.lp.batas.clone().filter(|x| !self.batas_blok().is_empty() && x.1.len() == n);
        let lapor = self.lp.terlapor.clone().filter(|t| self.lp.hanya && t.1.len() == n);
        let k = (batas.as_ref().map_or(String::new(), |b| b.0.clone()), lapor.as_ref().map_or(0, |l| l.0));
        if self.lp.pasang != k || self.v.atur.topeng.is_none() && (batas.is_some() || lapor.is_some()) {
            self.lp.pasang = k;
            self.v.atur.topeng = match (batas, lapor) {
                (Some((_, a)), Some((_, b))) => Some(Arc::new(a.iter().zip(b.iter()).map(|(a, b)| *a && *b).collect())),
                (a, b) => a.map(|a| a.1).or(b.map(|b| b.1)),
            };
            self.v.topeng_berubah();
        }
    }
}
