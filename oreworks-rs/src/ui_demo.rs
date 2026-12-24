//! Pemutar **demo terpandu** (HTML `__demo`): menjalankan UI asli — slot impor bor, impor topografi, Studio
//! Pemodelan (string digambar titik demi titik), kamera berpindah halus — dengan jam virtual (jeda, lompat langkah,
//! kecepatan 0,5× / 1× / 2×, Stop = Esc) dan kartu keterangan (bab, judul, satu kalimat).

use crate::tema;
use crate::{App, Kunci, TabVp};
use eframe::egui::{self, Color32, RichText};
use oreworks::demo::{ease, kalimat_banding, skenario, Aksi, Langkah, Sistem};
use oreworks::kamera::Kamera;
use oreworks::penampang::Mode;
use std::sync::Arc;

#[derive(Default)]
pub struct StateDemo {
    pub on: bool,
    pub(crate) y: Option<Arc<Sistem>>,
    l: Vec<Langkah>,
    i: usize,
    /// jam virtual (ms)
    pub(crate) t: f64,
    /// awal langkah & awal fase
    t0: f64,
    pub(crate) ta: f64,
    pub(crate) fase: usize,
    pub jeda: bool,
    pub(crate) lompat: bool,
    spd: f64,
    /// animasi kamera (dari, ke, mulai, lama)
    pub(crate) kam: Option<(Kamera, Kamera, f64, f64)>,
    /// putar (azimut awal, derajat, mulai, lama)
    pub(crate) putar: Option<(f32, f64, f64, f64)>,
    /// digit berjalan: (solid j, string k, titik berikutnya)
    dig: (usize, usize, usize),
    /// kalimat pengganti (perbandingan volume)
    kl: Option<String>,
    paket: Option<Arc<oreworks::demo::Paket>>,
    /// Demo Pemetaan: geometri singkapan, titik antrean, fitur vein
    pub(crate) pg: Option<oreworks::demo_peta::Geo>,
    pub(crate) antre: Vec<[f64; 3]>,
    pub(crate) fv: Option<usize>,
    pub(crate) asal: Vec<[f64; 3]>,
    /// Demo Analisis: id folder demo
    pub(crate) fid: Option<String>,
    /// Demo Implisit (kunci "<sistem>:imp", HTML ?demo=<k>&mode=imp)
    pub(crate) imp: bool,
    /// Demo Y: volume kontak bor saja, posisi urutan penampang & titik
    pub(crate) v0: f64,
    pub(crate) yk: usize,
    pub(crate) yn: usize,
    /// `OW_DEMO` sudah diperiksa
    env: bool,
    /// demo berkursor (naskah masukan asli, `ui_kursor.rs`)
    pub(crate) naskah: Option<crate::ui_kursor::Naskah>,
    /// lompat naskah sampai kartu ke-n
    lompat_ke: usize,
    pub(crate) rekam: crate::ui_rekam::StateRekam,
}

pub(crate) const PAL: [&str; 6] = ["#d81b60", "#1e88e5", "#43a047", "#fb8c00", "#8e24aa", "#00897b"];

impl App {
    /// daftar sistem vein demo (untuk menu)
    pub(crate) fn demo_sistem(&mut self) -> Vec<(String, String, String)> {
        if self.dm.paket.is_none() {
            match oreworks::demo::paket() {
                Ok(p) => self.dm.paket = Some(Arc::new(p)),
                Err(e) => {
                    self.pesan = format!("Paket demo rusak: {e}");
                    return Vec::new();
                }
            }
        }
        self.dm.paket.as_ref().map(|p| p.sistem.iter().map(|s| (s.k.clone(), s.nm.clone(), s.desk.clone())).collect()).unwrap_or_default()
    }

    pub(crate) fn demo_mulai(&mut self, k: &str) {
        if self.dm.on {
            return;
        }
        if self.demo_sistem().is_empty() {
            return;
        }
        if self.proj.is_some() && self.jumlah_perubahan() > 0 && std::env::var_os("OW_UJI_EKSPOR").is_none() {
            let ya = rfd::MessageDialog::new().set_title("Demo terpandu").set_description("Demo membuat project baru berisi data simulasi. Perubahan yang belum disimpan akan hilang. Lanjutkan?").set_buttons(rfd::MessageButtons::YesNo).show() == rfd::MessageDialogResult::Yes;
            if !ya {
                return;
            }
        }
        let p = self.dm.paket.clone().unwrap();
        let (k, imp) = match k.strip_suffix(":imp") {
            Some(k) => (k, true),
            None => (k, false),
        };
        if let Some(v) = k.strip_prefix("vid-") {
            let y = Arc::new(p.sistem[0].clone());
            let ops = match v {
                "imp" => crate::naskah::naskah_implisit(&p),
                "eks" => crate::naskah::naskah_eksplisit(&p),
                _ => crate::naskah::naskah_analisis(&p),
            };
            let rekam = std::mem::take(&mut self.dm.rekam);
            let spd = std::env::var("OW_DEMO_SPD").ok().and_then(|v| v.parse().ok()).unwrap_or(2.0);
            self.dm = StateDemo { on: true, y: Some(y), spd, paket: Some(p), env: true, rekam, ..Default::default() };
            self.dm.naskah = Some(crate::ui_kursor::Naskah::baru(ops, 0x5eed_0001 + v.len() as u64));
            App::kursor_kait(true);
            self.sl.buka = false;
            self.sl.tarik = false;
            self.ly.buka = false;
            return;
        }
        let khusus = k == "peta" || k == "ana";
        let y = Arc::new(if khusus { p.sistem[0].clone() } else { p.sistem.iter().find(|s| s.k == k).unwrap_or(&p.sistem[0]).clone() });
        let l = match k {
            "peta" => oreworks::demo_peta::skenario_peta(&y),
            "ana" => oreworks::demo_peta::skenario_ana(&y),
            _ if imp => oreworks::demo::skenario_imp(&y),
            _ => skenario(&y),
        };
        self.dm = StateDemo { on: true, y: Some(y), l, spd: 1.0, paket: Some(p), env: true, imp: imp && !khusus, ..Default::default() };
        self.sl.buka = false;
        self.sl.tarik = false;
        self.ly.buka = false;
    }

    fn demo_henti(&mut self, selesai: bool) {
        if let Some(n) = self.dm.naskah.take() {
            App::kursor_kait(false);
            for g in &n.gagal {
                eprintln!("naskah demo: {g}");
            }
        }
        self.dm.on = false;
        self.dm.kam = None;
        self.dm.putar = None;
        self.ms.drw = None;
        self.bor.buka = false;
        self.pesan = if selesai { "Demo selesai — silakan jelajahi sendiri.".into() } else { "Demo dihentikan — data & solid tetap terbuka untuk dijelajahi.".into() };
    }

    pub(crate) fn dm_tunggu(&self, ms: f64) -> bool {
        self.dm.lompat || self.dm.t - self.dm.ta >= ms
    }
    pub(crate) fn dm_fase(&mut self) {
        self.dm.fase += 1;
        self.dm.ta = self.dm.t;
    }

    /// kamera ke kotak (lokal) dari arah preset, lama ms
    pub(crate) fn dm_kamera(&mut self, a: glam::Vec3, b: glam::Vec3, arah: &str, ms: f64, f: f32) {
        let mut k = self.kam;
        k.preset(arah);
        k.pas(a, b);
        k.jarak *= f;
        // azimut lewat jalur terpendek
        let mut d = k.azimut - self.kam.azimut;
        if d > 180.0 {
            d -= 360.0;
        } else if d < -180.0 {
            d += 360.0;
        }
        k.azimut = self.kam.azimut + d;
        self.dm.kam = Some((self.kam, k, self.dm.t, ms));
    }

    pub(crate) fn dm_kotak_bor(&self) -> Option<(glam::Vec3, glam::Vec3)> {
        let p = self.proj.as_ref()?;
        let (mut a, mut b) = (glam::Vec3::splat(f32::INFINITY), glam::Vec3::splat(f32::NEG_INFINITY));
        for q in p.dataset.iter().flat_map(|d| d.lubang.iter()).flat_map(|h| h.p.iter()) {
            let v = glam::Vec3::new(q[0] as f32, q[1] as f32, q[2] as f32);
            a = a.min(v);
            b = b.max(v);
        }
        a.x.is_finite().then_some((a, b))
    }

    fn dm_animasi(&mut self) -> bool {
        let t = self.dm.t;
        let mut jalan = false;
        if let Some((a, b, t0, ms)) = self.dm.kam {
            let p = if self.dm.lompat { 1.0 } else { ((t - t0) / ms).clamp(0.0, 1.0) };
            let e = ease(p) as f32;
            self.kam.target = a.target.lerp(b.target, e);
            self.kam.jarak = a.jarak + (b.jarak - a.jarak) * e;
            self.kam.azimut = (a.azimut + (b.azimut - a.azimut) * e).rem_euclid(360.0);
            self.kam.plunge = a.plunge + (b.plunge - a.plunge) * e;
            self.kotor = true;
            if p >= 1.0 {
                self.dm.kam = None;
            } else {
                jalan = true;
            }
        }
        if let Some((az0, deg, t0, ms)) = self.dm.putar {
            let p = if self.dm.lompat { 1.0 } else { ((t - t0) / ms).clamp(0.0, 1.0) };
            self.kam.azimut = (az0 + (deg * ease(p)) as f32).rem_euclid(360.0);
            self.kotor = true;
            if p >= 1.0 {
                self.dm.putar = None;
            } else {
                jalan = true;
            }
        }
        jalan
    }

    fn dm_model(&self, nm: &str) -> Option<i64> {
        self.ms.data.l.iter().find(|m| m.nm == nm).map(|m| m.id)
    }

    /// sayatan penampang untuk string k solid j
    pub(crate) fn dm_sayatan(&mut self, j: usize, k: usize) {
        let Some(y) = self.dm.y.clone() else { return };
        let s0 = &y.sol[j];
        let q = &mut self.pn.q;
        if s0.m == "h" {
            q.m = Mode::Level;
            q.rl = s0.s[k].o;
        } else {
            q.m = Mode::Vertikal;
            q.azd = s0.az;
            q.e = y.e;
            q.n = y.n;
            q.off = s0.s[k].o;
        }
        q.nm.clear();
        self.pn.v = None;
        self.kotor = true;
    }

    /// satu bingkai aksi langkah aktif; true = aksi selesai
    fn dm_aksi(&mut self, ctx: &egui::Context) -> bool {
        let Some(y) = self.dm.y.clone() else { return true };
        let aksi = self.dm.l[self.dm.i].aksi.clone();
        match aksi {
            Aksi::MuatBor => match self.dm.fase {
                0 => {
                    self.project_baru();
                    self.bor.buka = true;
                    self.dm_fase();
                    false
                }
                f @ 1..=4 => {
                    if self.dm_tunggu(420.0) {
                        let (k, t) = [("collar", &y.csv.collar), ("survey", &y.csv.survey), ("assay", &y.csv.assay), ("geologi", &y.csv.geologi)][f - 1];
                        self.isi_slot_teks(f - 1, format!("{}_{k}.csv", y.pre), t);
                        self.dm_fase();
                    }
                    false
                }
                5 => {
                    if self.dm_tunggu(500.0) {
                        self.bor.nama = y.pre.clone();
                        self.proses_bor(ctx);
                        self.dm_fase();
                    }
                    false
                }
                6 => {
                    if self.proj.as_ref().is_some_and(|p| !p.dataset.is_empty()) && !self.bor.proses {
                        self.bor.buka = false;
                        self.dm_fase();
                    }
                    false
                }
                _ => self.dm_tunggu(600.0),
            },
            Aksi::MuatTopo => match self.dm.fase {
                0 => {
                    let dir = std::env::temp_dir().join("oreworks-demo");
                    let _ = std::fs::create_dir_all(&dir);
                    let f = dir.join(format!("{}_topografi.str", y.pre));
                    if let Err(e) = std::fs::write(&f, &y.topo) {
                        self.pesan = format!("Demo: gagal menulis topografi sementara: {e}");
                        return true;
                    }
                    self.impor_permukaan(vec![f], false, ctx);
                    self.dm_fase();
                    false
                }
                1 => {
                    if self.proj.as_ref().is_some_and(|p| !p.permukaan.is_empty()) {
                        if let Some((a, b)) = self.dm_kotak_bor() {
                            self.dm_kamera(a, b, "sse", 1800.0, 1.1);
                        }
                        self.dm_fase();
                    }
                    false
                }
                _ => self.dm.kam.is_none(),
            },
            Aksi::Putar(deg, ms) => {
                if self.dm.fase == 0 {
                    self.dm.putar = Some((self.kam.azimut, deg, self.dm.t, ms));
                    self.dm_fase();
                }
                self.dm.putar.is_none()
            }
            Aksi::BukaStudio => {
                if self.dm.fase == 0 {
                    self.dm_sayatan(0, 0);
                    self.pn.q.t = 10.0;
                    self.pn.q.st = 20.0;
                    self.pn.siap = true;
                    self.dm_fase();
                }
                if self.dm.fase == 1 && self.dm_tunggu(900.0) {
                    // penampang demo dipakai apa adanya: lewati "setelan awal" otomatis Studio
                    if let Some(p) = &self.proj {
                        self.ms.awal_sig = Some(format!("{}#{}", p.dataset.len(), p.dataset.iter().map(|d| d.lubang.len()).sum::<usize>()));
                    }
                    self.tab_vp = TabVp::Studio;
                    self.dm_fase();
                }
                self.dm.fase >= 2
            }
            Aksi::AturPenampang | Aksi::ModeLevel | Aksi::Volume | Aksi::Tunggu => true,
            Aksi::SolidBaru(j) => {
                if self.dm.fase == 0 && self.dm_tunggu(420.0) {
                    let s0 = &y.sol[j];
                    let id = self.ms_baru(Some(s0.nm.clone()));
                    self.dm_sayatan(j, 0);
                    let q = self.pn.q.clone();
                    let par = s0.par.as_ref().and_then(|p| self.ms.data.l.iter().find(|m| &m.nm == p)).map(|m| (m.id, m.cap.clone()));
                    if let Some(m) = self.ms.data.l.iter_mut().find(|m| m.id == id) {
                        m.col = PAL[j % PAL.len()].into();
                        if let Some((pid, cap)) = par {
                            m.par = Some(pid);
                            m.cap = cap;
                        }
                        oreworks::pemodelan::pasang_kerangka(m, &q);
                    }
                    self.ms.data.cur = Some(id);
                    self.ms.alat = crate::ui_pemodelan::Alat::Digit;
                    self.tab_vp = TabVp::Studio;
                    self.dm_fase();
                }
                self.dm.fase >= 1 && self.dm_tunggu(1000.0)
            }
            Aksi::Digit { j, k0, k1, cepat } => {
                let s0 = &y.sol[j];
                let (jeda_titik, jeda_pindah) = match cepat {
                    0 => (260.0, 450.0),
                    1 => (110.0, 200.0),
                    _ => (70.0, 200.0),
                };
                if self.dm.fase == 0 {
                    self.dm.dig = (j, k0, 0);
                    self.dm_fase();
                }
                let (_, k, n) = self.dm.dig;
                if k >= k1 {
                    return true;
                }
                let Some(id) = self.dm_model(&s0.nm) else { return true };
                match self.dm.fase {
                    // pindah ke penampang string k
                    1 => {
                        if k == k0 || self.dm_tunggu(jeda_pindah) {
                            self.dm_sayatan(j, k);
                            self.ms.data.cur = Some(id);
                            self.ms.drw = Some(Vec::new());
                            self.dm_fase();
                        }
                        false
                    }
                    // titik demi titik
                    2 => {
                        let pts = &s0.s[k].pts;
                        if self.dm.lompat || self.dm_tunggu(jeda_titik) {
                            let sh = self.ms.data.l.iter().find(|m| m.id == id).map(|m| oreworks::pemodelan::a_sh(m, &self.pn.q)).unwrap_or(0.0);
                            let akhir = if self.dm.lompat { pts.len() } else { (n + 1).min(pts.len()) };
                            let d = self.ms.drw.get_or_insert_with(Vec::new);
                            for p in &pts[n.min(pts.len())..akhir] {
                                d.push([p[0] - sh, p[1]]);
                            }
                            self.dm.dig.2 = akhir;
                            self.dm.ta = self.dm.t;
                            self.kotor = true;
                            if akhir >= pts.len() {
                                self.dm_fase();
                            }
                        }
                        false
                    }
                    // tutup poligon → string masuk solid
                    _ => {
                        if self.dm_tunggu(jeda_titik * 1.5) {
                            let q = self.pn.q.clone();
                            self.ms_selesai(&q);
                            self.dm.dig = (j, k + 1, 0);
                            self.dm.fase = 1;
                            self.dm.ta = self.dm.t;
                        }
                        k + 1 >= k1 && self.dm.fase == 1 && self.dm.dig.1 >= k1
                    }
                }
            }
            Aksi::Union => {
                let sibuk = self.ms.bst.values().any(|(s, _)| s.contains("menghitung"));
                !sibuk || self.dm.t - self.dm.t0 > 60000.0
            }
            Aksi::Hasil3D => match self.dm.fase {
                0 => {
                    if self.dm_tunggu(700.0) {
                        self.tab_vp = TabVp::Tiga;
                        self.im.buka = false;
                        self.im.mode = None;
                        self.dm_fase();
                    }
                    false
                }
                1 => {
                    if let Some((a, b)) = self.batas_tampil() {
                        self.dm_kamera(a, b, "sse", 1600.0, 0.95);
                    }
                    self.dm_fase();
                    false
                }
                2 => {
                    if self.dm.kam.is_none() {
                        self.dm.putar = Some((self.kam.azimut, -90.0, self.dm.t, 8000.0));
                        self.dm_fase();
                    }
                    false
                }
                _ => self.dm.putar.is_none(),
            },
            Aksi::PetaPickup | Aksi::PetaOrto | Aksi::PetaBuka | Aksi::PetaLatar | Aksi::PetaRl | Aksi::PetaDigit(_) | Aksi::PetaPilih | Aksi::PetaSeret | Aksi::PetaDinding | Aksi::PetaDigitDinding | Aksi::PetaPlan | Aksi::PetaHasil => self.dm_peta(&aksi, &y),
            Aksi::AnaWf | Aksi::AnaPohon | Aksi::AnaFolder | Aksi::AnaPindah | Aksi::AnaAktif | Aksi::AnaMenu | Aksi::AnaTab(_) | Aksi::AnaDom | Aksi::AnaLabel | Aksi::AnaLepas => self.dm_ana(&aksi, &y),
            Aksi::ImBuka | Aksi::ImTampilan | Aksi::ImFlagKolom | Aksi::ImFlag | Aksi::ImCabang | Aksi::ImBangun | Aksi::ImVolume | Aksi::ImString | Aksi::ImSayatan | Aksi::ImLevel => self.dm_imp(&aksi, &y),
            Aksi::YBuka | Aksi::YFlag | Aksi::YBangun(_) | Aksi::YDigit(_) => self.dm_y(&aksi, &y),
            Aksi::Aktual => {
                if self.dm.fase == 0 {
                    if let Some(arc) = self.proj.as_mut() {
                        let p = Arc::make_mut(arc);
                        let mut baru = Vec::new();
                        for a in &y.akt {
                            p.wireframe.push(oreworks::model::Wireframe {
                                nm: format!("Aktual {} (simulasi)", a.k),
                                on: true,
                                warna: [0x8d, 0x96, 0xa3],
                                opasitas: 0.28,
                                v: a.absolut(y.e0, y.n0),
                                t: a.t.clone(),
                                dom: Some("aktual".into()),
                                use_dom: None,
                                dihapus: false,
                                ganti: 0,
                                ms: None,
                                im: None,
                            });
                            baru.push(p.wireframe.len() - 1);
                        }
                        for i in baru {
                            self.set_on(Kunci::Wireframe(i), true);
                        }
                    }
                    let vol: f64 = if self.dm.imp { self.im_demo_vol() } else { self.ms.data.l.iter().filter(|m| m.par.is_none()).filter_map(|m| self.ms.res.get(&m.id)).map(|r| r.vol).sum() };
                    self.dm.kl = Some(if self.dm.imp && y.yp.is_some() {
                        oreworks::demo::kalimat_y(y.vakt, self.dm.v0, vol)
                    } else if self.dm.imp { kalimat_banding(y.vakt, vol).replace("model dari bor", "model implisit") } else { kalimat_banding(y.vakt, vol) });
                    self.dm.putar = Some((self.kam.azimut, 110.0, self.dm.t, 9000.0));
                    self.dm_fase();
                }
                self.dm.putar.is_none()
            }
        }
    }

    /// dipanggil tiap bingkai (sebelum panel digambar)
    pub(crate) fn demo_tick(&mut self, ctx: &egui::Context) {
        // OW_DEMO=<kunci> (HTML ?demo=<k>): mulai demo saat aplikasi dibuka
        if !self.dm.env {
            self.dm.env = true;
            self.dm.rekam = crate::ui_rekam::StateRekam::dari_env();
            if let Ok(k) = std::env::var("OW_DEMO") {
                self.demo_mulai(&k);
            }
        }
        if !self.dm.on {
            if self.dm.rekam.aktif() && self.dm.rekam.bingkai > 0 {
                // demo selesai: tunggu satu tangkapan terakhir lalu tutup video; project demo tidak perlu disimpan
                self.boleh_tutup = true;
                self.dm.rekam.tutup(ctx);
            }
            return;
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.demo_henti(false);
            return;
        }
        let dt = if self.dm.rekam.aktif() { self.dm.rekam.dt(ctx) } else { ctx.input(|i| i.unstable_dt).clamp(0.0, 0.25) as f64 * 1000.0 };
        if self.dm.naskah.is_some() {
            if !self.dm.jeda && !self.dm.naskah.as_ref().is_some_and(|n| n.tahan) {
                self.dm.t += dt * self.dm.spd;
                let anim = self.dm_animasi();
                if self.dm.lompat {
                    self.dm.lompat = false;
                    self.dm.lompat_ke = self.dm.naskah.as_ref().map(|n| n.no_kartu + 1).unwrap_or(0);
                }
                let cepat = self.dm.naskah.as_ref().is_some_and(|n| n.no_kartu < self.dm.lompat_ke);
                let k0 = self.dm.naskah.as_ref().map(|n| n.no_kartu);
                let habis = crate::ui_kursor::Naskah::langkah(self, self.dm.t, cepat) && !anim;
                // debug: tangkapan layar tiap kartu baru (OW_DBG_SHOT=<folder>)
                if let (Ok(d), Some(n)) = (std::env::var("OW_DBG_SHOT"), self.dm.naskah.as_ref()) {
                    if Some(n.no_kartu) != k0 {
                        let f = std::path::PathBuf::from(d).join(format!("k{:03}.png", n.no_kartu));
                        ctx.request_screenshot(move |img| {
                            let [w, h] = img.resolution();
                            let _ = image::save_buffer(&f, img.as_raw(), w as u32, h as u32, image::ColorType::Rgba8);
                        });
                    }
                }
                if habis {
                    self.demo_henti(true);
                    return;
                }
            }
            ctx.request_repaint();
            return;
        }
        if !self.dm.jeda {
            self.dm.t += dt * self.dm.spd;
            let anim = self.dm_animasi();
            let selesai = self.dm_aksi(ctx);
            let l = &self.dm.l[self.dm.i];
            if selesai && !anim && self.dm.kam.is_none() && self.dm.putar.is_none() && (self.dm.lompat || self.dm.t - self.dm.t0 >= l.min) {
                self.dm.i += 1;
                self.dm.fase = 0;
                self.dm.t0 = self.dm.t;
                self.dm.ta = self.dm.t;
                self.dm.lompat = false;
                if self.dm.i >= self.dm.l.len() {
                    self.demo_henti(true);
                    return;
                }
                if self.dm.l[self.dm.i].aksi != Aksi::Aktual {
                    self.dm.kl = None;
                }
            }
        }
        ctx.request_repaint();
    }

    /// kartu keterangan + kendali (translusen, kecil, di pojok kiri bawah — viewport tetap terlihat),
    /// penghalang klik di atas UI (demo lama), dan kursor virtual (demo berkursor)
    pub(crate) fn demo_kartu(&mut self, ctx: &egui::Context) {
        if !self.dm.on {
            return;
        }
        let berkursor = self.dm.naskah.is_some();
        if !berkursor {
            let layar = ctx.content_rect();
            egui::Area::new(egui::Id::unique("dm-blok")).order(egui::Order::Foreground).fixed_pos(layar.min).show(ctx, |ui| {
                let (r, _) = ui.allocate_exact_size(layar.size(), egui::Sense::click_and_drag());
                ui.painter().rect_filled(r, 0.0, Color32::TRANSPARENT);
            });
        }
        let (bab, jd, kl, i, n) = match &self.dm.naskah {
            Some(ns) => (ns.kartu.0.clone(), ns.kartu.1.clone(), ns.kartu.2.clone(), ns.no_kartu.saturating_sub(1), ns.n_kartu.max(1)),
            None => {
                let n = self.dm.l.len();
                let i = self.dm.i.min(n.saturating_sub(1));
                let l = self.dm.l[i].clone();
                (l.bab.to_string(), l.jd.clone(), self.dm.kl.clone().unwrap_or(l.kl.clone()), i, n)
            }
        };
        let mut aksi: Option<&str> = None;
        let lebar = 292.0;
        let on = Color32::from_rgb(0xee, 0xf2, 0xf8);
        let ar = egui::Area::new(egui::Id::unique("dm-kartu")).order(egui::Order::Tooltip).anchor(egui::Align2::LEFT_BOTTOM, [10.0, -34.0]).interactable(true).show(ctx, |ui| {
            egui::Frame::new().fill(Color32::from_rgba_unmultiplied(16, 24, 40, 150)).stroke(egui::Stroke::new(1.0, Color32::from_white_alpha(22))).corner_radius(7).inner_margin(egui::Margin::same(0)).show(ui, |ui| {
                ui.set_width(lebar);
                let (r, _) = ui.allocate_exact_size(egui::vec2(lebar, 2.0), egui::Sense::hover());
                ui.painter().rect_filled(r, 0.0, Color32::from_white_alpha(18));
                let mut rp = r;
                rp.set_width(lebar * (i + 1) as f32 / n as f32);
                ui.painter().rect_filled(rp, 0.0, tema::aksen().gamma_multiply(0.85));
                egui::Frame::new().inner_margin(egui::Margin { left: 10, right: 10, top: 6, bottom: 6 }).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(bab.to_uppercase()).size(9.5).color(on.gamma_multiply(0.62)));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(RichText::new(format!("{} / {}", i + 1, n)).size(9.5).color(on.gamma_multiply(0.62)));
                        });
                    });
                    let jd = if self.dm.jeda { format!("{jd} · dijeda") } else { jd.clone() };
                    ui.label(RichText::new(jd).size(12.0).strong().color(on.gamma_multiply(0.96)));
                    if !kl.is_empty() {
                        ui.add(egui::Label::new(RichText::new(kl.as_str()).size(10.5).color(on.gamma_multiply(0.8))).wrap());
                    }
                    ui.add_space(3.0);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        let tb = |ui: &mut egui::Ui, t: &str, tip: &str| ui.add(egui::Button::new(RichText::new(t).size(10.0).color(on.gamma_multiply(0.85))).fill(Color32::TRANSPARENT).stroke(egui::Stroke::new(1.0, on.gamma_multiply(0.22))).small()).on_hover_text(tip).clicked();
                        if tb(ui, if self.dm.jeda { "▶" } else { "❚❚" }, "Jeda / lanjutkan (Spasi)") {
                            aksi = Some("jeda");
                        }
                        if tb(ui, "»", "Lompat ke langkah berikutnya") {
                            aksi = Some("lompat");
                        }
                        if tb(ui, "■", "Hentikan demo (Esc); data tetap terbuka") {
                            aksi = Some("stop");
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            for (v, t) in [(2.0, "2×"), (1.0, "1×"), (0.5, "½×")] {
                                let pilih = (self.dm.spd - v).abs() < 1e-9;
                                let b = egui::Button::new(RichText::new(t).size(10.0).color(if pilih { Color32::WHITE } else { on.gamma_multiply(0.7) })).fill(if pilih { tema::aksen().gamma_multiply(0.8) } else { Color32::TRANSPARENT }).small();
                                if ui.add(b).on_hover_text("Kecepatan putar demo").clicked() {
                                    self.dm.spd = v;
                                }
                            }
                        });
                    });
                });
            });
        });
        if let Some(ns) = self.dm.naskah.as_mut() {
            ns.kartu_r = Some(ar.response.rect);
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Space)) {
            aksi = Some("jeda");
        }
        match aksi {
            Some("jeda") => self.dm.jeda = !self.dm.jeda,
            Some("lompat") => {
                self.dm.lompat = true;
                self.dm.jeda = false;
            }
            Some("stop") => self.demo_henti(false),
            _ => {}
        }
        if self.dm.naskah.is_some() && !self.dm.jeda {
            self.kursor_gambar(ctx);
        }
    }
}
