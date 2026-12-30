//! Jendela Desain → Kerapian & rekomendasi (a11 tidyNote / tidyHtml / tidySearch): tolok ukur kerapian hasil *Buat pit*, saran
//! tiap peringatan, dan **Cari pengaturan yang lebih rapi** (`ps_core::desain::rapi::cari` di utas latar) dengan tombol Pakai.
use super::*;
use ps_core::desain::klip::Sudut;
use ps_core::desain::rapi::{self, Cari, Nilai, Setelan};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

pub struct Kerja {
    hasil: Arc<Mutex<Option<Result<Cari, String>>>>,
    maju: Arc<AtomicUsize>,
    n: usize,
    batal: Arc<std::sync::atomic::AtomicBool>,
}

#[derive(Default)]
pub struct RaUi {
    pub buka: bool,
    pub jalan: Option<Kerja>,
    hasil: Option<Cari>,
    galat: String,
    /// bentuk awal + isian (tanpa pengaturan yang diuji) saat dicari: bila berubah, tabel tidak berlaku lagi
    dasar: serde_json::Value,
    auto: Option<Auto>,
}

/// a14 `raRun`: cari pengaturan → pakai yang terbaik → terapkan saran yang masih berlaku; sekali jalan, bisa dikembalikan
struct Auto {
    /// 0 = mencari, 1 = pit dengan pengaturan terbaik dibuat, 2 = saran diterapkan & dibuat ulang, 3 = selesai
    tahap: u8,
    /// keadaan sebelum: pengaturan kerapian, pZmin, rG
    lama: (Setelan, serde_json::Value, serde_json::Value),
    selesai: Vec<String>,
    nilai: [Option<String>; 2],
}

fn ringkas(n: &rapi::Nilai) -> String {
    tr!("menggantung {} · silang {} · tidak dipatuhi {} · vol {} rb m³", n.gantung, n.silang, n.tak_patuh, angka(n.vol / 1000.0, 0))
}

/// isi project yang menentukan hasil pencarian selain pengaturan yang diuji sendiri
fn dasar(pj: &serde_json::Value) -> serde_json::Value {
    let mut b = pj["base"].clone();
    if let Some(o) = b.as_object_mut() {
        o.remove("noRamp");
        for x in o.get_mut("extra").and_then(|e| e.as_array_mut()).into_iter().flatten().filter_map(|x| x.as_object_mut()) {
            x.remove("noRamp");
        }
    }
    serde_json::json!([b, pj["prm"], pj["rOn"], pj["psb"], pj["pss"], pj["ovr"], pj["sect"], pj["saz"], pj["sazl"]])
}

/// `tidyNm`
fn nama(s: &Setelan, k0: &Setelan) -> String {
    let mut o = tr!("penghalusan {} m · sudut {}", s.psm, if s.sudut == Sudut::Round { t("bulat") } else { t("tajam") });
    let mut tambah = |x: &str| {
        o += " · ";
        o += x;
    };
    if s.lipatan {
        tambah(t("tolak lipatan jalan"));
    }
    if s.arah < 0.0 {
        tambah(t("jalan searah jarum jam"));
    }
    if s.pola != k0.pola {
        tambah(match s.pola.as_str() {
            "spiral" => t("pola jalan spiral"),
            "zig" => t("pola jalan lurus + switchback"),
            _ => t("pola jalan lurus bebas"),
        });
    }
    if s.tanpa_jalan != k0.tanpa_jalan {
        tambah(t("area tambahan tanpa jalan sendiri"));
    }
    if s.ujung_bulat != k0.ujung_bulat {
        tambah(if s.ujung_bulat { t("ujung urat bulat") } else { t("ujung urat persegi") });
    }
    o
}

impl RaUi {
    /// rekomendasi otomatis sedang berjalan
    pub(super) fn auto_jalan(&self) -> bool {
        self.auto.as_ref().is_some_and(|a| a.tahap < 3)
    }
}

impl App {
    /// `tidyNote`: sesudah *Buat pit*, jendela dibuka bila ada cacat / peringatan (tidak saat demo terpandu atau kait uji)
    pub(super) fn ra_pit_baru(&mut self, p: &ps_core::pit_final::PitFinal) {
        // kait uji: PITSTUDIO_RAPI=1 buka jendela, =2 langsung cari, =3 rekomendasi otomatis
        if let Ok(v) = std::env::var("PITSTUDIO_RAPI") {
            self.ra.buka = true;
            if v == "2" && self.ra.jalan.is_none() && self.ra.hasil.is_none() {
                self.ra_cari();
            }
            if v == "3" && self.ra.auto.is_none() {
                self.ra_auto_mulai();
            }
            return;
        }
        match self.ra.auto.as_ref().map(|a| a.tahap) {
            Some(3) => self.ra.auto = None, // pit dibuat lagi: laporan lama tidak berlaku
            Some(_) => return,
            None => {}
        }
        let bersih = p.rapi.as_ref().is_none_or(|n| n.rapi()) && !p.hasil.warn.iter().any(|w| rapi::perlu_saran(w));
        self.ra.buka = !bersih && !self.demo.aktif && self.naskah.is_none() && std::env::var_os("PITSTUDIO_BUAT").is_none();
    }

    /// baris ringkas di panel hasil + tombol jendela
    pub(super) fn baris_rapi(&mut self, ui: &mut egui::Ui, n: &Nilai) {
        ui.horizontal_wrapped(|ui| {
            if n.rapi() {
                ui.small(RichText::new(t("✓ Kerapian string & permukaan: semua tolok ukur tercapai.")).color(hijau()));
            } else {
                ui.small(RichText::new(tr!("⚠ Kerapian: menggantung {} · silang {} · tidak dipatuhi {} · bergelombang {}", n.gantung, n.silang, n.tak_patuh, n.gelombang)).color(jingga()));
            }
            if ui.small_button(t("Buka rekomendasi")).clicked() {
                self.ra.buka = true;
            }
        });
    }

    /// `tidySearch`
    pub(super) fn ra_cari(&mut self) {
        let Some(pj) = self.pit_kini() else { return };
        self.ra.galat.clear();
        self.ra.hasil = None;
        self.ra.dasar = dasar(&pj);
        let k = match ps_core::pit_final::konteks(&pj, self.ter_aktif(), self.lnk_aktif()) {
            Ok(k) => k,
            Err(e) => {
                self.ra.galat = e;
                return;
            }
        };
        let op = ps_core::desain::Opsi::default();
        let n = rapi::kandidat(&k, &op).len();
        let hasil = Arc::new(Mutex::new(None));
        let (maju, batal) = (Arc::new(AtomicUsize::new(0)), Arc::new(std::sync::atomic::AtomicBool::new(false)));
        let (h2, m2, b2) = (hasil.clone(), maju.clone(), batal.clone());
        // sisakan satu inti untuk tampilan
        let utas = std::thread::available_parallelism().map_or(2, |x| x.get()).saturating_sub(1).clamp(1, 4);
        std::thread::spawn(move || {
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| rapi::cari(&k, &op, utas, &m2, &b2))).map_err(|_| t("galat internal saat mencari pengaturan").to_string());
            if let Ok(mut g) = h2.lock() {
                *g = Some(r);
            }
        });
        self.ra.jalan = Some(Kerja { hasil, maju, n, batal });
    }

    fn ra_fix(&self) -> Vec<(&'static str, String)> {
        let (Some(p), Some(pj)) = (&self.pf.hasil, &self.pit) else { return Vec::new() };
        rapi::perbaikan(&p.hasil.warn, |k| pj["prm"][k].as_str().map_or_else(|| pj["prm"][k].as_f64().map_or(String::new(), |v| v.to_string()), str::to_string))
    }

    fn ra_nama_fix(&self, f: &(&'static str, String)) -> String {
        let kini = self.prm_f(f.0).map_or_else(|| t("otomatis").to_string(), |v| v.to_string());
        if f.0 == "pZmin" { tr!("RL bawah galian {} → {} (dasar yang tercapai)", kini, f.1) } else { tr!("Kemiringan jalan {}% → {}%", kini, f.1) }
    }

    pub(super) fn ra_auto_mulai(&mut self) {
        let Some(pj) = &self.pit else { return };
        let Ok(s) = rapi::setelan_project(pj) else { return };
        let lama = (s, pj["prm"]["pZmin"].clone(), pj["prm"]["rG"].clone());
        let n0 = self.pf.hasil.as_ref().and_then(|p| p.rapi.as_ref()).map(ringkas);
        self.ra.auto = Some(Auto { tahap: 0, lama, selesai: Vec::new(), nilai: [n0, None] });
        self.ra_cari();
    }

    /// tiap frame: lanjutkan rekomendasi otomatis begitu tahap sebelumnya selesai
    fn ra_auto_maju(&mut self) {
        let Some(tahap) = self.ra.auto.as_ref().map(|a| a.tahap).filter(|q| *q < 3) else { return };
        if self.ra.jalan.is_some() || self.pf.jalan.is_some() {
            return;
        }
        if tahap == 0 {
            let Some(c) = &self.ra.hasil else {
                // dibatalkan atau galat: tidak ada yang diubah
                self.ra.auto = None;
                return;
            };
            let (r, k0) = (&c.baris[c.terbaik], c.baris[0].set.clone());
            let n0 = c.baris[0].nilai.as_ref().ok().map(ringkas);
            if let Some(q) = &mut self.ra.auto {
                q.nilai[0] = n0.or(q.nilai[0].take());
            }
            if c.terbaik > 0 && r.nilai.is_ok() {
                let s = r.set.clone();
                let a = tr!("Pengaturan kerapian: {}", nama(&s, &k0));
                if let Some(q) = &mut self.ra.auto {
                    (q.tahap, q.selesai) = (1, vec![a]);
                }
                self.ra_pakai(&s);
                return;
            }
        }
        if tahap < 2 {
            let f = self.ra_fix();
            let nm: Vec<String> = f.iter().map(|x| self.ra_nama_fix(x)).collect();
            if let Some(q) = &mut self.ra.auto {
                q.tahap = if f.is_empty() { 3 } else { 2 };
                q.selesai.extend(nm);
            }
            if !f.is_empty() {
                for (k, v) in f {
                    self.prm_set(k, v.parse().ok());
                }
                self.kotor = true;
                self.buat_pit();
                return;
            }
        }
        let n1 = self.pf.hasil.as_ref().and_then(|p| p.rapi.as_ref()).map(ringkas);
        if let Some(q) = &mut self.ra.auto {
            (q.tahap, q.nilai[1]) = (3, n1);
        }
    }

    fn ra_pakai(&mut self, s: &Setelan) {
        if let Some(pj) = self.pit.as_mut() {
            s.ke_project(pj);
        }
        self.kotor = true;
        self.buat_pit();
    }

    /// `raRestore`
    fn ra_kembali(&mut self) {
        let Some(a) = self.ra.auto.take() else { return };
        if let Some(pj) = self.pit.as_mut() {
            (pj["prm"]["pZmin"], pj["prm"]["rG"]) = (a.lama.1, a.lama.2);
        }
        self.ra_pakai(&a.lama.0);
    }

    /// bagian "Jalankan rekomendasi otomatis"; mengembalikan (mulai, kembalikan)
    fn ra_auto_ui(&self, ui: &mut egui::Ui) -> (bool, bool) {
        let siap = self.pf.jalan.is_none() && self.ra.jalan.is_none();
        match &self.ra.auto {
            Some(a) if a.tahap < 3 => {
                ui.label(t("Menjalankan rekomendasi otomatis…"));
                (false, false)
            }
            Some(a) => {
                ui.label(tebal(t("Rekomendasi otomatis sudah dijalankan")));
                for x in &a.selesai {
                    ui.small(format!("✓ {x}"));
                }
                if a.selesai.is_empty() {
                    ui.small(t("Tidak ada pengaturan yang perlu diubah; pengaturan Anda sudah yang terbaik dari yang diuji."));
                }
                for (j, n) in [t("Sebelum"), t("Sesudah")].iter().zip(&a.nilai) {
                    ui.small(format!("{j}: {}", n.as_deref().unwrap_or("—")));
                }
                let k = !a.selesai.is_empty() && ui.add_enabled(siap, egui::Button::new(t("↺ Kembalikan pengaturan sebelumnya"))).clicked();
                (ui.add_enabled(siap, egui::Button::new(t("▶ Jalankan lagi"))).clicked(), k)
            }
            None => {
                let m = ui.add_enabled(siap, egui::Button::new(t("▶ Jalankan rekomendasi otomatis"))).clicked();
                let f: Vec<String> = self.ra_fix().iter().map(|x| self.ra_nama_fix(x)).collect();
                if !f.is_empty() {
                    ui.small(tr!("Akan diterapkan: {}.", f.join("; ")));
                }
                ui.small(t("Pit dirancang ulang dengan beberapa pengaturan kerapian dan yang terbaik dipakai (lantai tidak lebih dangkal, volume berubah < 2%). Pengaturan sebelumnya bisa dikembalikan."));
                (m, false)
            }
        }
    }

    pub(super) fn ra_cek(&mut self, ctx: &egui::Context) {
        self.ra_auto_maju();
        if self.ra.auto.as_ref().is_some_and(|a| a.tahap < 3) {
            ctx.request_repaint_after(std::time::Duration::from_millis(150));
        }
        let Some(k) = &self.ra.jalan else { return };
        let Some(r) = k.hasil.lock().ok().and_then(|mut g| g.take()) else {
            ctx.request_repaint_after(std::time::Duration::from_millis(150));
            return;
        };
        let batal = k.batal.load(Ordering::Relaxed);
        self.ra.jalan = None;
        match r {
            _ if batal => {}
            Ok(c) => self.ra.hasil = Some(c),
            Err(e) => self.ra.galat = e,
        }
    }

    pub(super) fn jendela_rapi(&mut self, ctx: &egui::Context) {
        if !self.ra.buka {
            return;
        }
        let kini = self.pit.as_ref().map(dasar);
        if self.ra.jalan.is_none() && self.ra.hasil.is_some() && kini.as_ref() != Some(&self.ra.dasar) {
            self.ra.hasil = None;
        }
        let p = self.pf.hasil.clone();
        let (mut buka, mut cari, mut batal, mut pakai) = (true, false, false, None::<Setelan>);
        let (mut auto, mut kembali) = (false, false);
        let (merah, hijau, jingga) = (Color32::from_rgb(0xc9, 0x2a, 0x2a), hijau(), jingga());
        egui::Window::new(t("Desain › Kerapian & rekomendasi")).open(&mut buka).default_pos([252.0, 104.0]).default_size([950.0, 560.0]).min_width(520.0).vscroll(true).show(ctx, |ui| {
            let Some(p) = &p else {
                ui.label(RichText::new(t("Belum ada pit: klik Buat pit dulu.")).color(redup()));
                return;
            };
            // peringatan hasil + saran
            let (f, fa) = (self.prm_f("pF").filter(|v| *v != 0.0).unwrap_or(15.0), self.prm_f("pFA").filter(|v| *v != 0.0).unwrap_or(300.0));
            // peringatan kembar cukup sekali (a14)
            let mut w: Vec<&String> = Vec::new();
            for x in p.hasil.warn.iter().filter(|w| rapi::perlu_saran(w)) {
                if !w.contains(&x) {
                    w.push(x);
                }
            }
            if !w.is_empty() {
                ui.label(tebal(&tr!("Peringatan & saran dari hasil ({})", w.len())));
                for x in w {
                    ui.small(RichText::new(format!("⚠ {}", x.trim_start_matches(['⚠', ' ']))).color(jingga));
                    let udara = || p.hasil.saran_udara.clone().filter(|_| x.contains("badan jalan berada di atas topografi"));
                    if let Some(s) = rapi::saran_peringatan(x, f, fa).or_else(udara) {
                        ui.small(s);
                    }
                }
                ui.add_space(6.0);
            }
            (auto, kembali) = self.ra_auto_ui(ui);
            ui.separator();
            let Some(n) = &p.rapi else {
                ui.label(RichText::new(t("Kerapian belum diukur untuk hasil edit: klik Buat pit untuk mengukurnya.")).color(redup()));
                return;
            };
            ui.label(tebal(t("Kerapian string & permukaan (target 0)")));
            for (v, s) in [
                (n.gantung, tr!("ujung jalan menggantung {} dari {}", n.gantung, n.ujung)),
                (n.silang, tr!("string saling silang {}", n.silang)),
                (n.tak_patuh, tr!("ruas tidak dipatuhi permukaan {} dari {}", n.tak_patuh, n.ruas)),
                (n.gelombang, tr!("string bergelombang / keriting {}", n.gelombang)),
            ] {
                ui.label(RichText::new(format!("{} {s}", if v == 0 { "✓" } else { "⚠" })).color(if v == 0 { hijau } else { merah }));
            }
            let en = |p: [f64; 3]| tr!("dekat E {}, N {}, RL {}", angka(p[0], 1), angka(p[1], 1), angka(p[2], 1));
            let mut cacat = |judul: String, saran: &str| {
                ui.add_space(3.0);
                ui.label(RichText::new(format!("⚠ {judul}")).color(merah));
                ui.small(saran);
            };
            if n.gelombang > 0 {
                cacat(
                    tr!("{} string masih bergelombang ({} gelombang{}).", n.gelombang, n.n_gelombang, n.x_gelombang.map_or(String::new(), |x| format!(", {}", en(x)))),
                    t("Saran: naikkan penghalusan string, haluskan dulu batas area / poligon yang bergerigi (Edit Manual → Haluskan), atau klik Cari pengaturan yang lebih rapi."),
                );
            }
            if n.tepi > 0 {
                cacat(
                    tr!("Tepi jalan saling silang di {} tempat ({}): jalan berbelok di sudut pit yang terlalu sempit untuk lebar jalannya.", n.tepi, n.x_tepi.map_or(String::new(), en)),
                    t("Saran: lebarkan pit di sudut itu, balik arah jalan, atau pindahkan pintu masuk supaya jalan tidak berbelok di sana. Bila sudut sempit hanya ada di bench terbawah, naikkan RL lantai."),
                );
            }
            if let Some(x) = n.x_lompat.filter(|_| n.lompat > 0) {
                cacat(
                    tr!("Jalan melompat tinggi di {} tempat (RL {} → RL {} dalam jarak {} m): pita jalan terlipat di ujung pit yang sempit.", n.lompat, angka(x[1], 1), angka(x[2], 1), angka(x[0], 1)),
                    t("Saran: aktifkan Tolak lipatan jalan, atau lebarkan ujung pit di tempat itu."),
                );
            }
            if n.putus > 0 {
                cacat(tr!("{} sambungan jalan berjarak lebih dari 1,15 × lebar jalan (landasan putar besar atau jalan putus).", n.putus), t("Saran: periksa di tampilan 3D; bila putus, ubah arah / pola jalan."));
            }
            if let Some(a) = n.anak {
                cacat(
                    tr!("Sambungan ke jalan pit final tidak rata: jalan staging tiba di RL {}, jalan pit final di titik itu di RL {} (beda {} m).", angka(a.z, 1), angka(a.zf, 1), angka(a.dz.abs(), 1)),
                    t("Saran: pindahkan pintu masuk jalan staging supaya tiba di puncak ramp jalan final, atau matikan Pakai jalan pit final."),
                );
            }
            if n.rapi() {
                ui.label(RichText::new(t("Semua tolok ukur tercapai.")).color(hijau));
            }
            ui.add_space(6.0);
            if let Some(k) = &self.ra.jalan {
                let m = k.maju.load(Ordering::Relaxed);
                ui.add(egui::ProgressBar::new(m as f32 / k.n.max(1) as f32).text(tr!("Menguji pengaturan {}/{}", m, k.n)));
                if ui.button(t("Batal")).clicked() {
                    batal = true;
                }
                return;
            }
            if !self.ra.galat.is_empty() {
                ui.label(RichText::new(format!("⚠ {}", self.ra.galat)).color(merah));
            }
            if ui.add_enabled(self.pf.jalan.is_none(), egui::Button::new(t("Cari pengaturan yang lebih rapi"))).on_hover_text(t("Pit yang sama dirancang ulang dengan beberapa pengaturan lalu diukur; pengaturan Anda tidak diubah.")).clicked() {
                cari = true;
            }
            let Some(c) = &self.ra.hasil else { return };
            let k0 = &c.baris[0].set;
            let kini = self.pit.as_ref().and_then(|pj| rapi::setelan_project(pj).ok());
            ui.add_space(4.0);
            match (&c.baris[c.terbaik].nilai, &c.baris[0].nilai) {
                (Ok(b), Ok(a)) if c.terbaik > 0 => {
                    let s = if b.z_lantai < a.z_lantai - 0.01 {
                        tr!("Rekomendasi: {}. Angka kerapiannya terbaik dan lantai lebih dalam (RL {}); volume bertambah karena galian lebih dalam.", nama(&c.baris[c.terbaik].set, k0), angka(b.z_lantai, 1))
                    } else {
                        tr!("Rekomendasi: {}. Angka kerapiannya terbaik dengan lantai sama; volume {} rb m³ → {} rb m³.", nama(&c.baris[c.terbaik].set, k0), angka(a.vol / 1000.0, 0), angka(b.vol / 1000.0, 0))
                    };
                    ui.label(RichText::new(s).color(hijau));
                    let r = &c.baris[c.terbaik].set;
                    if !kini.as_ref().is_some_and(|q| q.sama(r)) && ui.add_enabled(self.pf.jalan.is_none(), egui::Button::new(t("✓ Pakai rekomendasi"))).clicked() {
                        pakai = Some(r.clone());
                    }
                }
                (_, Ok(a)) if a.rapi() => {
                    ui.label(RichText::new(t("Pengaturan sekarang sudah rapi: tidak perlu diubah.")).color(hijau));
                }
                _ => {
                    ui.label(t("Tidak ada pengaturan yang diuji yang lebih rapi tanpa mengubah lantai atau volume terlalu banyak. Sisa cacat berasal dari bentuk pit ini, bukan dari pengaturan Anda."));
                }
            }
            ui.add_space(4.0);
            egui::ScrollArea::horizontal().min_scrolled_height(420.0).show(ui, |ui| {
                egui::Grid::new("ra_tabel").striped(true).spacing([8.0, 4.0]).show(ui, |ui| {
                    for h in ["Pengaturan diuji", "Lompat RL", "Putus", "Menggantung", "Silang", "Tidak dipatuhi", "Bergelombang", "Volume", "Lantai", ""] {
                        ui.small(tebal(t(h)));
                    }
                    ui.end_row();
                    for (i, r) in c.baris.iter().enumerate() {
                        let baik = c.terbaik == i && i > 0;
                        let nm = format!("{}{}{}", if baik { "★ " } else { "" }, nama(&r.set, k0), if i == 0 { format!(" ({})", t("awal")) } else { String::new() });
                        ui.small(if baik { tebal(&nm) } else { RichText::new(nm) });
                        match &r.nilai {
                            Err(e) => {
                                ui.small(RichText::new(tr!("gagal: {}", e)).color(merah));
                                for _ in 0..7 {
                                    ui.label("");
                                }
                            }
                            Ok(n) => {
                                for v in [n.lompat, n.putus, n.gantung, n.silang, n.tak_patuh, n.gelombang] {
                                    ui.small(v.to_string());
                                }
                                let v0 = c.baris[0].nilai.as_ref().map_or(f64::NAN, |q| q.vol);
                                let pct = if i > 0 && v0 > 0.0 { format!(" ({}%)", angka(100.0 * (n.vol - v0) / v0, 1)) } else { String::new() };
                                ui.small(format!("{} m³{pct}", angka(n.vol, 0)));
                                ui.small(format!("RL {}", angka(n.z_lantai, 1)));
                            }
                        }
                        if kini.as_ref().is_some_and(|q| q.sama(&r.set)) {
                            ui.small(RichText::new(t("dipakai")).color(redup()));
                        } else if r.nilai.is_ok() && ui.add_enabled(self.pf.jalan.is_none(), egui::Button::new(t("Pakai")).small()).clicked() {
                            pakai = Some(r.set.clone());
                        } else {
                            ui.label("");
                        }
                        ui.end_row();
                    }
                });
            });
        });
        if auto {
            self.ra_auto_mulai();
        }
        if kembali {
            self.ra_kembali();
        }
        if cari {
            self.ra_cari();
        }
        if batal && let Some(k) = &self.ra.jalan {
            k.batal.store(true, Ordering::Relaxed);
        }
        if let Some(s) = pakai {
            self.ra_pakai(&s);
        }
        self.ra.buka = buka;
    }

    /// Penghalusan, sudut, arah & pola jalan, tolak lipatan, ujung urat (langkah bentuk pit & jalan di HTML)
    pub(super) fn isian_rapi(&mut self, ui: &mut egui::Ui) {
        let Some(pj) = self.pit.as_mut() else { return };
        let Ok(s0) = rapi::setelan_project(pj) else { return };
        let mut s = s0.clone();
        let ron = pj["rOn"].as_bool().unwrap_or(true);
        let urat = pj["base"]["kind"] == "line" || pj["base"]["extra"].as_array().is_some_and(|a| a.iter().any(|x| x["kind"] == "line"));
        egui::CollapsingHeader::new(t("Kehalusan & pola jalan")).show(ui, |ui| {
            egui::Grid::new("isian_rapi").num_columns(2).spacing([8.0, 3.0]).show(ui, |ui| {
                ui.label(RichText::new(t("Penghalusan string")).color(redup())).on_hover_text(t("Membulatkan sudut & membuang takik lebih kecil dari nilai ini pada setiap string"));
                let mut v: f64 = s.psm.trim().parse().unwrap_or(0.0);
                if ui.add(egui::DragValue::new(&mut v).range(0.0..=30.0).speed(0.5).suffix(" m")).changed() {
                    s.psm = format!("{v}");
                }
                ui.end_row();
                ui.label(RichText::new(t("Sudut pit")).color(redup()));
                ui.horizontal(|ui| {
                    for (c, n) in [(Sudut::Miter, "Tajam"), (Sudut::Round, "Bulat")] {
                        if ui.selectable_label(s.sudut == c, t(n)).clicked() && s.sudut != c {
                            s.sudut = c;
                            s.psm = rapi::psm_efektif(&s.psm, c);
                        }
                    }
                });
                ui.end_row();
                if ron {
                    ui.label(RichText::new(t("Arah jalan")).color(redup()));
                    ui.horizontal(|ui| {
                        ui.selectable_value(&mut s.arah, 1.0, t("↺ Berlawanan jarum jam"));
                        ui.selectable_value(&mut s.arah, -1.0, t("↻ Searah jarum jam"));
                    });
                    ui.end_row();
                    ui.label(RichText::new(t("Pola jalan")).color(redup()));
                    ui.horizontal(|ui| {
                        ui.selectable_value(&mut s.pola, "zig".into(), t("Lurus + switchback"));
                        ui.selectable_value(&mut s.pola, "spiral".into(), t("Spiral"));
                        ui.selectable_value(&mut s.pola, "free".into(), t("Lurus bebas"));
                    });
                    ui.end_row();
                    ui.label("");
                    ui.checkbox(&mut s.lipatan, t("Tolak lipatan jalan")).on_hover_text(t("Ruas jalan yang terlipat di ujung pit yang sempit ditolak dan jalan berbalik arah (switchback). Bisa mengubah lantai dan volume."));
                    ui.end_row();
                }
                if urat {
                    ui.label("");
                    ui.checkbox(&mut s.ujung_bulat, t("Ujung urat bulat")).on_hover_text(t("Ujung garis urat dibuat membulat sehingga lantai tidak kotak kaku. Matikan untuk ujung persegi."));
                    ui.end_row();
                }
            });
        });
        if s != s0 {
            // arah dipilih sendiri: pembalikan arah dari Rancang Otomatis tidak berlaku lagi
            if s.arah != s0.arah && let Some(o) = pj.as_object_mut() {
                o.remove("rFlip");
            }
            s.ke_project(pj);
            self.kotor = true;
        }
    }
}

fn hijau() -> Color32 {
    Color32::from_rgb(0x2b, 0x8a, 0x3e)
}
fn jingga() -> Color32 {
    Color32::from_rgb(0xb3, 0x5c, 0x00)
}
