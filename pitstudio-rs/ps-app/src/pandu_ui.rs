//! Desain terpandu atas → bawah (a13) dan bench demi bench (a9 `IB`): satu bench dipratinjau, jalan / bentuk / zona turun
//! diatur, lalu diterima. `ps_core::desain::ib::Ib` hidup di satu utas pekerja; jendela mengirim `Perintah` dan membaca
//! salinan keadaan (`Kini`). Pit dari bench yang sudah diterima menjadi hasil Pit final.
use super::*;
use ps_core::desain::ib::{Ib, Pandangan, Pilihan, Pratinjau, Saran};
use ps_core::desain::{Opsi, klip::Sudut};
use ps_core::pit_final::{self, PitFinal};
use std::sync::Mutex;
use std::sync::mpsc::{Receiver, Sender, TryRecvError, channel};

type P2 = [f64; 2];
type Ke<'a> = &'a dyn Fn(f64, f64, f64) -> Option<egui::Pos2>;

/// toleransi target volume (%)
const TOL: f64 = 10.0;

enum Perintah {
    Terima,
    Batal,
    Otomatis,
    Aktif(usize, bool),
    Pilih(Pilihan),
    HapusSb(usize),
    Sb(P2),
    Arah(P2, P2),
    Zona(Vec<P2>),
    HapusZona(usize),
    Bentuk(Option<Vec<Vec<P2>>>),
    Target(f64),
}

/// keadaan terakhir dari utas pekerja
#[derive(Default)]
struct Kini {
    lihat: Option<Pratinjau>,
    bentuk: Vec<Vec<P2>>,
    /// pit dari bench yang sudah diterima; `Some(None)` = belum ada bench
    pit: Option<Option<Arc<PitFinal>>>,
    v0: f64,
    pandang: Option<Pandangan>,
    saran: Vec<Saran>,
    sibuk: bool,
    selesai: usize,
    pesan: String,
    galat: String,
}

pub(super) struct Kerja {
    kirim: Sender<Perintah>,
    kini: Arc<Mutex<Kini>>,
    terkirim: usize,
}

pub struct PdUi {
    pub siap: bool,
    pub buka: bool,
    kotak: bool,
    final_: bool,
    zt: Option<f64>,
    target: Option<f64>,
    pub(super) kerja: Option<Kerja>,
    /// hasil Pit final sebelum desain ini dimulai (dipulihkan oleh Buang)
    semula: Option<Arc<PitFinal>>,
    /// Ubah bentuk bench: cincin yang diseret, jumlah bench saat dimulai, titik yang dipegang
    ed: Option<(Vec<Vec<P2>>, usize)>,
    seret: Option<(usize, usize, Option<P2>)>,
    /// buka lagi jendela persiapan setelah menggambar
    kembali: bool,
    kait: Vec<String>,
}
impl Default for PdUi {
    fn default() -> Self {
        PdUi { siap: false, buka: false, kotak: true, final_: false, zt: None, target: None, kerja: None, semula: None, ed: None, seret: None, kembali: false, kait: Vec::new() }
    }
}
impl PdUi {
    pub fn jalan(&self) -> bool {
        self.kerja.is_some()
    }
}

fn hijau() -> Color32 {
    Color32::from_rgb(0x2f, 0x9e, 0x44)
}
fn merah() -> Color32 {
    Color32::from_rgb(0xe0, 0x31, 0x31)
}
fn jingga() -> Color32 {
    Color32::from_rgb(0xe8, 0x59, 0x0c)
}
fn ungu() -> Color32 {
    Color32::from_rgb(0xae, 0x3e, 0xc9)
}
fn nila() -> Color32 {
    Color32::from_rgb(0x70, 0x48, 0xe8)
}

/// `GDSTOP`
fn henti(s: &str) -> &str {
    match s {
        "lantai" => t("lantai lebih sempit dari lantai minimum"),
        "final" => t("tertahan batas pit final"),
        "target" => t("RL target tercapai"),
        "habis" => t("poligon habis"),
        "topo" => t("di luar topografi"),
        "batas hitung" => t("masih bisa lebih dalam"),
        "galat" => t("galat hitung"),
        _ => s,
    }
}
fn z1(v: f64) -> String {
    angka(v, 1)
}
/// kalimat saran `gdSuggest`
fn kalimat(s: &Saran, v: &Pratinjau) -> String {
    match *s {
        Saran::CukupTerima => t("Volume sudah di rentang target bila bench ini diterima. Terima bench ini, lalu klik Selesai.").into(),
        Saran::CukupSelesai(p) => tr!("Volume yang sudah diterima sudah cukup; bench ini membuatnya {}% di atas target. Klik Selesai tanpa menerima bench ini.", angka(p, 0)),
        Saran::TerlaluBesar(p) => tr!("Bench ini membuat volume {}% di atas target. Kecilkan bench ini dengan Ubah bentuk bench ini (tarik sisi yang tidak perlu digali), atau terima apa adanya.", angka(p, 0)),
        Saran::Lebarkan(z, zt, ex) => tr!("Bentuk sekarang hanya sampai RL {}; untuk sampai RL {} lantai harus ±{} m lebih lebar di arah sempitnya. Lebih murah dikoreksi di bench atas: klik Batalkan bench terakhir sampai bench yang masih bisa dilebarkan, atau terima lantai akhir ini.", z1(z), z1(zt), angka(ex, 0)),
        Saran::TertahanFinal(z, zt) => tr!("Di bawah RL {} galian tertahan pit final. RL target {} tidak bisa dicapai di lokasi ini.", z1(z), z1(zt)),
        Saran::LantaiMinimum => t("Setelah bench ini lantai sudah minimum. Terima bench ini lalu klik Selesai.").into(),
        Saran::TanpaJalan => t("Tidak ada jalan aktif di bench ini: lantai di bawahnya tidak terjangkau alat angkut. Centang aktif pada jalan bila bench ini perlu jalan.").into(),
        Saran::JalanLain(p, z2, z, a2, a) => {
            let nm = |i: usize| v.ramps.get(i).map_or("", |r| r.nm.as_str());
            let k = match p {
                Pilihan::Balik(i) => tr!("balik arah jalan {} mulai bench ini", nm(i)),
                Pilihan::SbUjung(i) if v.ramps.get(i).is_some_and(|r| r.sb_end) => tr!("hapus switchback di ujung bench ini (jalan {})", nm(i)),
                Pilihan::SbUjung(i) => tr!("pasang switchback di ujung bench ini (jalan {})", nm(i)),
            };
            tr!("Pilihan jalan lain lebih baik: {} → bisa turun sampai RL {} (sekarang RL {}), lantai akhir {} m² (sekarang {} m²).", k, z1(z2), z1(z), angka(a2, 0), angka(a, 0))
        }
    }
}

struct Mulai {
    pj: serde_json::Value,
    terpandu: bool,
    kotak: bool,
    final_: bool,
    target: f64,
}

/// utas pekerja: perintah → pratinjau → pit → pandangan ke depan → saran; perintah baru memotong hitungan lanjutan
fn pekerja(a: &Mulai, rx: &Receiver<Perintah>, kini: &Mutex<Kini>, ctx: &egui::Context) -> Result<(), String> {
    let mut pj = a.pj.clone();
    if a.final_ && !ps_core::proyek_pit::staging_aktif(&pj) {
        // dijepit seperti Staging, dengan bentuk awal & isian RL yang sekarang
        pj["_final"] = serde_json::json!({});
    }
    let mut k = pit_final::konteks(&pj, None, None)?;
    if a.terpandu && a.kotak {
        k.kotak = true;
        k.corner = Sudut::Miter;
        k.sudut_cache = Sudut::Miter;
    }
    let op = Opsi::default();
    let mut ib = Ib::mulai(&k, &op)?;
    if a.terpandu {
        ib.lewati_udara()?;
    }
    let isi = |f: &mut dyn FnMut(&mut Kini)| {
        if let Ok(mut g) = kini.lock() {
            f(&mut g);
        }
        ctx.request_repaint();
    };
    let (mut tv, mut v0, mut hitung_pit) = (a.target, 0.0, true);
    let mut antre: Option<Perintah> = None;
    loop {
        let l = ib.lihat();
        let bentuk = if ib.up { Vec::new() } else { ib.bentuk_awal() };
        isi(&mut |g| {
            g.lihat = Some(l.clone());
            g.bentuk = bentuk.clone();
            g.pandang = None;
            g.saran.clear();
        });
        let mut ada = |antre: &mut Option<Perintah>| -> Result<bool, ()> {
            if antre.is_none() {
                match rx.try_recv() {
                    Ok(p) => *antre = Some(p),
                    Err(TryRecvError::Empty) => {}
                    Err(TryRecvError::Disconnected) => return Err(()),
                }
            }
            Ok(antre.is_some())
        };
        // langkah lanjutan, dihentikan begitu ada perintah baru
        'lanjut: {
            if hitung_pit {
                let (pit, w) = if l.n == 0 {
                    (None, String::new())
                } else {
                    match ib.hasil().and_then(|h| pit_final::rakit(&pj, &k, h, std::time::Instant::now())) {
                        Ok(p) => (Some(Arc::new(p)), String::new()),
                        Err(e) => (None, e),
                    }
                };
                v0 = pit.as_ref().map_or(0.0, |p| p.vol.tot);
                hitung_pit = false;
                isi(&mut |g| {
                    g.pit = Some(pit.clone());
                    g.v0 = v0;
                    g.galat = w.clone();
                });
            }
            match ada(&mut antre) {
                Err(()) => return Ok(()),
                Ok(true) => break 'lanjut,
                Ok(false) => {}
            }
            let Some(p) = ib.pandang() else { break 'lanjut };
            let s = ib.saran(&p, v0, tv);
            isi(&mut |g| {
                g.pandang = Some(p.clone());
                g.saran = s.clone();
            });
            for q in ib.pilihan(&p) {
                match ada(&mut antre) {
                    Err(()) => return Ok(()),
                    Ok(true) => break 'lanjut,
                    Ok(false) => {}
                }
                if let Some(s) = ib.bandingkan(&p, q) {
                    isi(&mut |g| g.saran.push(s.clone()));
                }
            }
        }
        if antre.is_none() {
            isi(&mut |g| g.sibuk = false);
        }
        let Some(p) = antre.take().or_else(|| rx.recv().ok()) else { return Ok(()) };
        isi(&mut |g| {
            g.sibuk = true;
            g.pesan.clear();
        });
        let n0 = ib.lihat().n;
        let r = match p {
            Perintah::Terima => ib.terima().map(|_| ()),
            Perintah::Batal => ib.batalkan().map(|_| ()),
            Perintah::Otomatis => ib.otomatis().map(|_| ()),
            Perintah::Aktif(i, v) => ib.ramp_aktif(i, v),
            Perintah::Pilih(p) => ib.ramp_pilih(p),
            Perintah::HapusSb(i) => ib.ramp_sb_hapus(i),
            Perintah::Sb(p) => ib.tambah_sb(p),
            Perintah::Arah(a, b) => ib.arah_jalan(a, b),
            Perintah::Zona(z) => ib.zona_tambah(z).and_then(|luar| if luar { Err("Titik jalan berada di luar zona turun: tarik ulang arah jalan di dalam zona.".into()) } else { Ok(()) }),
            Perintah::HapusZona(i) => ib.zona_hapus(i),
            Perintah::Bentuk(b) => ib.ubah_bentuk(b.as_deref()),
            Perintah::Target(v) => {
                tv = v;
                Ok(())
            }
        };
        hitung_pit |= ib.lihat().n != n0;
        isi(&mut |g| {
            g.selesai += 1;
            if let Err(e) = &r {
                g.pesan = e.clone();
            }
        });
    }
}

impl App {
    fn pd_kirim(&mut self, p: Perintah) {
        if let Some(k) = &mut self.pd.kerja
            && k.kirim.send(p).is_ok()
        {
            k.terkirim += 1;
            if let Ok(mut g) = k.kini.lock() {
                g.sibuk = true;
            }
        }
    }

    /// `ibStart`; `terpandu` = jendela persiapan a13 (garis lurus sejajar, bench di udara dilewati)
    pub(super) fn pd_mulai(&mut self, terpandu: bool, ctx: &egui::Context) {
        let Some(mut pj) = self.pit_kini() else { return };
        if self.pf.jalan.is_some() || !pj["base"].is_object() {
            return;
        }
        if terpandu {
            if !ps_core::proyek_pit::isi(&pj).topo.iter().any(|t| t.tampil) {
                self.pesan = t("Impor topografi dulu (butir 1).").into();
                return;
            }
            if pj["base"]["mode"] != "topo" {
                self.pesan = t("Gambar dulu batas bukaan di permukaan (butir 2).").into();
                return;
            }
            let zt = self.pd.zt;
            self.prm_set("pZmin", zt);
            pj = self.pit_kini().unwrap_or(pj);
        }
        let final_ = terpandu && (self.pd.final_ || self.staging()) && pj["fin"]["L"].as_array().is_some_and(|l| !l.is_empty());
        let a = Mulai { pj, terpandu, kotak: self.pd.kotak, final_, target: self.pd.target.unwrap_or(0.0) };
        let (kirim, rx) = channel();
        let kini = Arc::new(Mutex::new(Kini { sibuk: true, ..Default::default() }));
        let (k2, c2) = (kini.clone(), ctx.clone());
        std::thread::spawn(move || {
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| pekerja(&a, &rx, &k2, &c2))).unwrap_or_else(|_| Err(t("galat internal saat membuat pit").into()));
            if let Err(e) = r {
                let mut g = k2.lock().unwrap_or_else(|p| p.into_inner());
                g.galat = e;
                g.sibuk = false;
            }
            c2.request_repaint();
        });
        if self.pd.kerja.is_none() {
            self.pd.semula = self.pf.hasil.take();
        }
        self.pf.hasil = None;
        self.pf.galat.clear();
        self.pd.kerja = Some(Kerja { kirim, kini, terkirim: 0 });
        self.pd.ed = None;
        self.pd.siap = false;
        self.pd.buka = true;
        self.pilih = Pilih::PitFinal;
        self.kotor = true;
    }

    /// lepas desain bench demi bench tanpa mengubah hasil (`ibReset`)
    pub(super) fn pd_lepas(&mut self) {
        self.pd.kerja = None;
        self.pd.semula = None;
        self.pd.ed = None;
        self.pd.seret = None;
        self.pd.buka = false;
        if self.dig.aktif.is_some_and(|k| k.starts_with("pd")) {
            self.dig = Default::default();
        }
    }

    pub(super) fn pd_cek(&mut self, ctx: &egui::Context) {
        if self.pd.kembali && self.dig.aktif.is_none() {
            self.pd.kembali = false;
            self.pd.siap = true;
        }
        let Some(k) = &self.pd.kerja else { return };
        let (pit, n, sibuk) = {
            let Ok(mut g) = k.kini.lock() else { return };
            (g.pit.take(), g.lihat.as_ref().map(|l| l.n), g.sibuk)
        };
        if let Some(p) = pit {
            self.pf.hasil = p;
            self.kotor = true;
            self.hr_pit_baru();
        }
        if self.pd.ed.as_ref().is_some_and(|e| Some(e.1) != n) {
            self.pd.ed = None;
            self.pd.seret = None;
        }
        // kait uji: satu perintah tiap kali pekerja selesai
        if !sibuk && !self.pd.kait.is_empty() {
            let q = self.pd.kait.remove(0);
            self.pd_perintah_teks(&q);
            ctx.request_repaint();
        }
        // pintasan HTML: Enter terima · Backspace batalkan · R balik arah jalan A · S klik switchback
        if self.pd.buka && self.dig.aktif.is_none() && !ctx.egui_wants_keyboard_input() {
            let (e, b, r, s) = ctx.input(|i| (i.key_pressed(egui::Key::Enter), i.key_pressed(egui::Key::Backspace), i.key_pressed(egui::Key::R), i.key_pressed(egui::Key::S)));
            if e {
                self.pd_kirim(Perintah::Terima);
            } else if b {
                self.pd_kirim(Perintah::Batal);
            } else if r && self.pd_lihat(|g| g.lihat.as_ref().is_some_and(|l| !l.ramps.is_empty())) == Some(true) {
                self.pd_kirim(Perintah::Pilih(Pilihan::Balik(0)));
            } else if s {
                self.dig_mulai("pds");
            }
        }
    }

    fn pd_lihat<T>(&self, f: impl FnOnce(&Kini) -> T) -> Option<T> {
        self.pd.kerja.as_ref()?.kini.lock().ok().map(|g| f(&g))
    }

    /// kait uji `PITSTUDIO_PANDU="[bench;]zt=RL;tv=m3;terima;balik=0;sbu=0;sb=e,n;arah=e,n,e,n;zona=e,n,e,n,…;bentuk=c,i,dE,dN;batal;auto;selesai"`
    pub(super) fn pd_kait(&mut self, v: &str, ctx: &egui::Context) {
        let mut q: Vec<String> = v.split(';').map(|x| x.trim().to_string()).collect();
        let bench = q.first().is_some_and(|x| x == "bench");
        q.retain(|x| {
            let n = |p: &str| x.strip_prefix(p).and_then(|v| v.parse().ok());
            if let Some(z) = n("zt=") {
                self.pd.zt = Some(z);
            } else if let Some(z) = n("tv=") {
                self.pd.target = Some(z);
            } else {
                return x != "bench";
            }
            false
        });
        if q.first().is_some_and(|x| x == "siap") {
            self.pd.siap = true;
            return;
        }
        self.pd.kait = q;
        self.pd_mulai(!bench, ctx);
    }
    fn pd_perintah_teks(&mut self, q: &str) {
        let (k, v) = q.split_once('=').unwrap_or((q, ""));
        let a: Vec<f64> = v.split(',').filter_map(|x| x.trim().parse().ok()).collect();
        let i = a.first().map_or(0, |x| *x as usize);
        let p = match k {
            "terima" => Perintah::Terima,
            "batal" => Perintah::Batal,
            "auto" => Perintah::Otomatis,
            "balik" => Perintah::Pilih(Pilihan::Balik(i)),
            "sbu" => Perintah::Pilih(Pilihan::SbUjung(i)),
            "sb" if a.len() == 2 => Perintah::Sb([a[0], a[1]]),
            "arah" if a.len() == 4 => Perintah::Arah([a[0], a[1]], [a[2], a[3]]),
            "zona" => Perintah::Zona(a.chunks_exact(2).map(|c| [c[0], c[1]]).collect()),
            "bentuk" if a.len() == 4 => {
                self.pd_ed_mulai();
                let Some((r, _)) = self.pd.ed.as_mut() else { return };
                let Some(p) = r.get_mut(i).and_then(|c| c.get_mut(a[1] as usize)) else { return };
                *p = [p[0] + a[2], p[1] + a[3]];
                Perintah::Bentuk(Some(r.clone()))
            }
            "selesai" => {
                self.pd_selesai();
                return;
            }
            _ => return,
        };
        self.pd_kirim(p);
    }

    /// `ibend`: bench yang sudah diterima menjadi hasil Pit final
    fn pd_selesai(&mut self) {
        let Some(p) = self.pf.hasil.clone() else {
            self.pd_buang();
            return;
        };
        self.pesan = tr!("Desain terpandu selesai: {} bench · {} m³ galian · lantai RL {}", p.hasil.bench.len(), angka(p.vol.tot, 0), z1(p.hasil.zmin));
        self.pd_lepas();
        self.pf.sebelum = None;
    }
    pub(super) fn pd_buang(&mut self) {
        let s = self.pd.semula.take();
        self.pd_lepas();
        self.pf.hasil = s;
        self.kotor = true;
        self.hr_pit_baru();
    }

    /// hasil gambar 3D (`dig_selesai`): pda arah jalan utama · pdj arah jalan bench ini · pds titik switchback · pdz zona turun
    pub(super) fn pd_dig(&mut self, k: &str, pts: &[[f64; 3]]) {
        let p: Vec<P2> = pts.iter().map(|p| [p[0], p[1]]).collect();
        let Some(&a) = p.first() else { return };
        let b = p[p.len() - 1];
        match k {
            "pdz" if p.len() < 3 => {
                self.pesan = t("Poligon minimal 3 titik.").into();
                return;
            }
            "pda" | "pdj" | "pdx" if (b[0] - a[0]).hypot(b[1] - a[1]) < 2.0 => {
                self.pesan = t("Tarik garis lebih panjang (titik 2 terlalu dekat).").into();
                return;
            }
            "pdz" => self.pd_kirim(Perintah::Zona(p)),
            "pdj" => self.pd_kirim(Perintah::Arah(a, b)),
            "pdx" => self.jalan_tambah(a, b),
            "pds" => {
                // tetap siap mengeklik titik berikutnya (Esc = selesai)
                self.pd_kirim(Perintah::Sb(a));
                self.dig.pts.clear();
                return;
            }
            _ => {
                if let Some(pj) = self.pit.as_mut().filter(|p| p["base"].is_object()) {
                    pj["base"]["rs"] = serde_json::json!(a);
                    pj["base"]["rv"] = serde_json::json!([b[0] - a[0], b[1] - a[1]]);
                    pj["rOn"] = serde_json::json!(true);
                    if pj["rpat"] == "spiral" {
                        pj["rpat"] = serde_json::json!("zig");
                    }
                    self.pesan = t("Pintu masuk dan arah jalan utama disimpan.").into();
                }
            }
        }
        self.dig = Default::default();
    }

    // ------------------------------------------------------------ ubah bentuk bench
    fn pd_ed_mulai(&mut self) {
        self.pd.ed = self.pd_lihat(|g| g.lihat.as_ref().filter(|l| l.bench.is_some() && !l.up).map(|l| (g.bentuk.clone(), l.n))).flatten();
    }

    /// seret titik bentuk bench di 3D; `true` = kejadian dipakai
    pub(super) fn pd_masukan(&mut self, ui: &egui::Ui, resp: &egui::Response, rect: egui::Rect, vp: Mat4) -> bool {
        if self.pd.ed.is_none() || self.dig.aktif.is_some() {
            return false;
        }
        let Some(z) = self.pd_lihat(|g| g.lihat.as_ref()?.bench.as_ref().map(|b| b.zt)).flatten() else { return false };
        let o = self.proyek.pusat();
        let ke = |q: P2| -> Option<egui::Pos2> {
            let c = vp * Vec4::new((q[0] - o[0]) as f32, (q[1] - o[1]) as f32, (z - o[2]) as f32, 1.0);
            (c.w > 1e-6).then(|| egui::pos2(rect.left() + (c.x / c.w + 1.0) / 2.0 * rect.width(), rect.top() + (1.0 - c.y / c.w) / 2.0 * rect.height()))
        };
        let min = if self.dga.min_on { self.dga.min } else { 0.0 };
        let Some((ed, _)) = self.pd.ed.as_mut() else { return false };
        let (press, m) = ui.input(|i| (i.pointer.press_origin(), i.pointer.latest_pos()));
        if resp.drag_started_by(egui::PointerButton::Primary) || resp.clicked() {
            let Some(m) = press.or(resp.interact_pointer_pos()) else { return false };
            let kena = titik_kena(ed, m, &ke);
            let Some((r, i, titik)) = kena else { return false };
            if resp.clicked() {
                if titik && ui.input(|i| i.modifiers.shift) && ed[r].len() > 3 {
                    ed[r].remove(i);
                } else if !titik {
                    let n = ed[r].len();
                    let (a, b) = (ed[r][i], ed[r][(i + 1) % n]);
                    ed[r].insert(i + 1, [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0]);
                } else {
                    return true;
                }
                let e = ed.clone();
                self.pd_kirim(Perintah::Bentuk(Some(e)));
                return true;
            }
            self.pd.seret = Some(if titik {
                (r, i, Some(ed[r][i]))
            } else {
                let n = ed[r].len();
                let (a, b) = (ed[r][i], ed[r][(i + 1) % n]);
                ed[r].insert(i + 1, [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0]);
                (r, i + 1, None)
            });
        }
        let Some((r, i, p0)) = self.pd.seret else { return false };
        if let Some(m) = m {
            let nx = (m.x - rect.left()) / rect.width() * 2.0 - 1.0;
            let ny = 1.0 - (m.y - rect.top()) / rect.height() * 2.0;
            let inv = vp.inverse();
            let (a, b) = (inv * Vec4::new(nx, ny, 0.0, 1.0), inv * Vec4::new(nx, ny, 1.0, 1.0));
            let (a, b) = (a.truncate() / a.w, b.truncate() / b.w);
            let (d, zl) = (b - a, (z - o[2]) as f32);
            let s = (zl - a.z) / d.z;
            if d.z.abs() > 1e-6 && s > 0.0 {
                let q = a + d * s;
                let c = &mut ed[r];
                let lama = std::mem::replace(&mut c[i], [q.x as f64 + o[0], q.y as f64 + o[1]]);
                let n = c.len();
                let sudut = [n - 1, 0, 1].map(|k| sudut_di(c, (i + k) % n)).into_iter().fold(f64::MAX, f64::min);
                let tip = if min > 0.0 && sudut < min - 1e-6 {
                    c[i] = lama;
                    tr!("sudut minimum {}°: tidak bisa lebih lancip", angka(min, 0))
                } else {
                    let g = p0.map_or(String::new(), |p| tr!("geser {} m · ", z1((c[i][0] - p[0]).hypot(c[i][1] - p[1]))));
                    format!("{g}∠ {}°", angka(sudut_di(c, i), 0))
                };
                let g = ui.painter().layout_no_wrap(tip, egui::FontId::proportional(12.0), Color32::WHITE);
                let kotak = egui::Rect::from_min_size(m + egui::vec2(14.0, 10.0), g.size() + egui::vec2(8.0, 4.0));
                let p = ui.ctx().layer_painter(egui::LayerId::new(egui::Order::Tooltip, egui::Id::new("pd_tip")));
                p.rect_filled(kotak, 3.0, Color32::from_black_alpha(200));
                p.galley(kotak.min + egui::vec2(4.0, 2.0), g, Color32::WHITE);
            }
        }
        if resp.drag_stopped() || !ui.input(|i| i.pointer.primary_down()) {
            let e = ed.clone();
            self.pd.seret = None;
            self.pd_kirim(Perintah::Bentuk(Some(e)));
        }
        true
    }

    /// pratinjau bench, jalan, zona turun, lantai bila diteruskan, titik bentuk
    pub(super) fn pd_overlay(&self, p: &egui::Painter, ke: Ke) {
        let Some(k) = &self.pd.kerja else { return };
        let Ok(g) = k.kini.lock() else { return };
        let Some(l) = &g.lihat else { return };
        let label = |e: f64, n: f64, z: f64, s: &str, c: Color32| {
            if let Some(q) = ke(e, n, z) {
                let g = p.layout_no_wrap(s.into(), egui::FontId::proportional(12.0), Color32::WHITE);
                let r = egui::Align2::CENTER_BOTTOM.anchor_size(q, g.size() + egui::vec2(8.0, 4.0));
                p.rect_filled(r, 3.0, c);
                p.galley(r.min + egui::vec2(4.0, 2.0), g, Color32::WHITE);
            }
        };
        let cincin = |r: &[P2], z: f64, s: Stroke, putus: bool| {
            let q: Vec<egui::Pos2> = r.iter().chain(r.first()).filter_map(|c| ke(c[0], c[1], z)).collect();
            if putus {
                p.extend(egui::Shape::dashed_line(&q, s, 7.0, 4.0));
            } else if q.len() > 1 {
                p.add(egui::Shape::line(q, s));
            }
        };
        for (r, z) in &l.zona {
            cincin(r, z + 0.5, Stroke::new(2.0, hijau()), false);
            let n = r.len().max(1) as f64;
            let c = r.iter().fold([0.0, 0.0], |a, q| [a[0] + q[0] / n, a[1] + q[1] / n]);
            label(c[0], c[1], z + 2.0, &tr!("Zona turun · RL {}", z1(*z)), hijau());
        }
        if let Some(b) = &l.bench {
            let (tua, toe) = (if tema::gelap() { Color32::from_rgb(0xa5, 0xb4, 0xd8) } else { Color32::from_rgb(0x1b, 0x2a, 0x4e) }, Color32::from_rgb(0x2f, 0x8f, 0xe5));
            let (w1, w2) = if l.up { (1.5, 2.5) } else { (2.5, 1.5) };
            for r in &b.crest {
                cincin(r, b.zc + 0.15, Stroke::new(w2, tua), true);
            }
            for r in &b.toe {
                cincin(r, b.zt + 0.15, Stroke::new(w1, toe), true);
            }
            for (a, c) in &b.jalan {
                let n = a.len().min(c.len());
                for i in 1..n {
                    let q: Vec<egui::Pos2> = [a[i - 1], a[i], c[i], c[i - 1]].iter().filter_map(|v| ke(v[0], v[1], v[2] + 0.3)).collect();
                    if q.len() == 4 {
                        p.add(egui::Shape::convex_polygon(q, jingga().gamma_multiply(0.45), Stroke::NONE));
                    }
                }
                // panah arah naik di tengah jalan
                if n > 2 {
                    let t = |i: usize| [0, 1, 2].map(|k| (a[i][k] + c[i][k]) / 2.0);
                    let (u, v) = if a[0][2] <= a[n - 1][2] { (t(n / 3), t(2 * n / 3)) } else { (t(2 * n / 3), t(n / 3)) };
                    if let (Some(u), Some(v)) = (ke(u[0], u[1], u[2] + 0.5), ke(v[0], v[1], v[2] + 0.5)) {
                        p.arrow(u, v - u, Stroke::new(2.0, jingga()));
                    }
                }
            }
            if let Some(q) = (if l.up { &b.crest } else { &b.toe }).first().and_then(|r| r.first()) {
                label(q[0], q[1], b.zc + 2.0, &format!("Bench #{} · RL {} → {}", l.n + 1, z1(b.zt), z1(b.zc)), Color32::from_rgb(0x1b, 0x2a, 0x4e));
            }
        }
        if let Some(d) = g.pandang.as_ref().filter(|d| d.n > 0) {
            for r in &d.lantai {
                cincin(r, d.z + 0.3, Stroke::new(1.5, nila()), true);
            }
            if let Some(q) = d.lantai.first().and_then(|r| r.first()) {
                label(q[0], q[1], d.z + 2.0, &tr!("Lantai bila diteruskan · RL {}", z1(d.z)), nila());
            }
        }
        if let (Some((ed, _)), Some(b)) = (&self.pd.ed, &l.bench) {
            let z = b.zt + 0.45;
            for r in ed {
                cincin(r, z, Stroke::new(2.0, ungu()), false);
                for i in 0..r.len() {
                    let (a, b) = (r[i], r[(i + 1) % r.len()]);
                    if let Some(q) = ke((a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0, z) {
                        p.circle(q, 3.5, Color32::from_rgb(0xff, 0xd4, 0x3b), Stroke::new(1.0, ungu()));
                    }
                    if let Some(q) = ke(a[0], a[1], z) {
                        p.circle(q, 5.0, Color32::WHITE, Stroke::new(1.5, ungu()));
                    }
                }
            }
        }
    }

    // ------------------------------------------------------------ jendela
    /// persiapan (a13 `gw`)
    fn pd_jendela_siap(&mut self, ctx: &egui::Context) {
        let mut buka = true;
        let mut aksi = "";
        let topo: Vec<String> = self.pit_kini().map(|pj| ps_core::proyek_pit::isi(&pj).topo.iter().filter(|t| t.tampil).map(|t| t.nama.clone()).collect()).unwrap_or_default();
        let base = self.pit.as_ref().map(|p| &p["base"]);
        let batas = base.is_some_and(|b| b["mode"] == "topo" && b["src"].is_array());
        let arah = batas && base.is_some_and(|b| b["rv"].is_array());
        let fin = self.pit.as_ref().is_some_and(|p| p["fin"]["L"].as_array().is_some_and(|l| !l.is_empty()));
        let pn = ["pH", "pA", "pB", "pN", "pF", "rW", "rG"].map(|k| angka(self.prm_f(k).unwrap_or(0.0), 0));
        egui::Window::new(t("Desain terpandu: atas → bawah")).open(&mut buka).default_pos([252.0, 84.0]).default_size([430.0, 460.0]).vscroll(true).show(ctx, |ui| {
            ui.small(RichText::new(t("Anda menentukan bentuk dan letak pit; Pit Studio menghitung bench, jalan, dan volume, memberi pandangan ke depan, dan memberi saran. Satu langkah = satu bench turun, seperti urutan penambangan di lapangan.")).color(redup()));
            ui.add_space(4.0);
            {
                let mut baris = |ada: Option<bool>, n: &str, ket: String, tb: &str, on: bool| {
                    ui.horizontal(|ui| {
                        match ada {
                            Some(true) => ui.colored_label(hijau(), "✔"),
                            Some(false) => ui.colored_label(merah(), "✖"),
                            None => ui.colored_label(redup(), "○"),
                        };
                        ui.vertical(|ui| {
                            ui.label(tebal(n));
                            ui.small(ket);
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| ui.add_enabled(on, egui::Button::new(tb)).clicked()).inner
                    })
                    .inner
                };
                if baris(Some(!topo.is_empty()), t("1. Topografi"), if topo.is_empty() { t("belum ada").into() } else { topo.join(", ") }, t("Impor…"), true) {
                    aksi = "topo";
                }
                if baris(Some(batas), t("2. Batas bukaan di permukaan"), t(if batas { "sudah digambar" } else { "belum ada" }).into(), t(if batas { "Gambar ulang" } else { "Gambar" }), true) {
                    aksi = "batas";
                }
                if baris(arah.then_some(true), t("3. Pintu masuk jalan"), t(if arah { "sudah ditarik" } else { "belum ditarik (otomatis: bibir terendah)" }).into(), t("Tarik arah"), batas) {
                    aksi = "jalan";
                }
            }
            ui.add_space(4.0);
            ui.small(tr!("Dipakai: bench {} m · muka {}° · berm {} m tiap {} bench · lantai min {} m · jalan {} m @{}%. Ubah di panel Properti › Pit final.", pn[0], pn[1], pn[2], pn[3], pn[4], pn[5], pn[6]));
            if fin && self.staging() {
                ui.add_enabled(false, egui::Checkbox::new(&mut true, t("Galian tetap di dalam pit final")));
            } else if fin {
                ui.checkbox(&mut self.pd.final_, t("Galian tetap di dalam pit final")).on_hover_text(t("Bench dijepit ke batas pit final yang dimuat (sama dengan jenis desain Staging)"));
            } else {
                ui.small(RichText::new(t("Batas pit final: tidak dipakai (belum dimuat).")).color(redup()));
            }
            ui.add_space(4.0);
            egui::Grid::new("pd_isian").num_columns(2).spacing([8.0, 4.0]).show(ui, |ui| {
                opsional(ui, t("4. Target volume"), &mut self.pd.target, 100_000.0, " m³", t("Kosong = tanpa target. Selama mendesain tampil persen terhadap target."));
                opsional(ui, t("RL target (lantai)"), &mut self.pd.zt, 0.0, " m", t("RL lantai yang dituju. Kosong = turun sampai lantai minimum."));
                ui.checkbox(&mut self.dga.min_on, t("Sudut dalam minimum")).on_hover_text(t("Sudut terkecil yang boleh terbentuk di sudut bukaan dan saat mengubah bentuk bench, mis. 120 untuk sudut pit yang terbuka."));
                ui.add_enabled(self.dga.min_on, egui::DragValue::new(&mut self.dga.min).range(0.0..=179.0).suffix("°"));
                ui.end_row();
            });
            ui.checkbox(&mut self.pd.kotak, t("Garis bench lurus & sejajar, sudut tajam")).on_hover_text(t("Semua dinding dihitung dari satu RL acuan sehingga garis bench lurus dan sejajar, sudut denah tajam. Tanpa centang: dinding mengikuti naik-turun topografi di batas."));
            ui.add_space(6.0);
            if ui.add_enabled(!topo.is_empty() && batas && self.pf.jalan.is_none(), egui::Button::new(tebal(t("▶ Mulai desain terpandu")))).clicked() {
                aksi = "mulai";
            }
        });
        self.pd.siap = buka;
        match aksi {
            "topo" => self.impor_berkas(impor::Jenis::Topo),
            "batas" => {
                if self.pit.is_none() {
                    self.pit = Some(ps_core::proyek_pit::susun(None, t("Pit baru"), &[], None));
                }
                if let Some(pj) = self.pit.as_mut() {
                    pj["smode"] = "topo".into();
                    if pj["base"].is_object() {
                        pj["base"]["mode"] = "topo".into();
                    }
                }
                self.dig_mulai("poly");
                self.pd.kembali = self.dig.aktif.is_some();
                self.pd.siap = !self.pd.kembali;
            }
            "jalan" => {
                self.dig_mulai("pda");
                self.pd.kembali = true;
                self.pd.siap = false;
            }
            "mulai" => self.pd_mulai(true, ctx),
            _ => {}
        }
    }

    pub(super) fn jendela_pandu(&mut self, ctx: &egui::Context) {
        if self.pd.siap {
            self.pd_jendela_siap(ctx);
        }
        let Some(k) = self.pd.kerja.as_ref().filter(|_| self.pd.buka) else { return };
        let Ok(mut kini) = k.kini.lock().map(|g| Kini { lihat: g.lihat.clone(), bentuk: Vec::new(), pit: None, v0: g.v0, pandang: g.pandang.clone(), saran: g.saran.clone(), sibuk: g.sibuk || g.selesai < k.terkirim, selesai: 0, pesan: g.pesan.clone(), galat: g.galat.clone() }) else { return };
        let mut buka = true;
        let mut kirim: Option<Perintah> = None;
        let (mut dig, mut bentuk, mut selesai, mut buang) = ("", false, false, false);
        let tv = self.pd.target.unwrap_or(0.0);
        egui::Window::new(t("Desain terpandu · bench demi bench")).open(&mut buka).default_pos([252.0, 84.0]).default_size([400.0, 720.0]).min_width(360.0).vscroll(true).show(ctx, |ui| {
            if !kini.galat.is_empty() {
                ui.colored_label(merah(), tr!("⚠ {}", kini.galat));
            }
            let Some(l) = kini.lihat.take() else {
                if kini.galat.is_empty() {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label(t("Menghitung…"));
                    });
                } else if ui.button(t("Tutup")).clicked() {
                    buang = true;
                }
                return;
            };
            // pratinjau
            match &l.bench {
                Some(b) => {
                    ui.horizontal(|ui| {
                        ui.label(tebal(tr!("Pratinjau bench #{}: RL {} → {}", l.n + 1, z1(b.zt), z1(b.zc))));
                        if b.berm {
                            ui.label(tr!("berm {} m", angka(b.b, 0)));
                        }
                        if kini.sibuk {
                            ui.spinner();
                        }
                    });
                    if l.keluar {
                        ui.colored_label(hijau(), t("Crest bench ini sudah di atas permukaan: terima lalu Selesai."));
                    }
                    if l.stop == Some("lantai") {
                        ui.colored_label(jingga(), t("Lantai minimum tercapai setelah bench ini."));
                    }
                }
                None => {
                    ui.colored_label(jingga(), tr!("Tidak bisa membuat bench berikutnya ({}). Klik Selesai.", henti(l.stop.unwrap_or("habis"))));
                }
            }
            for w in l.warn.iter().chain((!kini.pesan.is_empty()).then_some(&kini.pesan)) {
                ui.colored_label(jingga(), tr!("⚠ {}", i18n::t_opsi(w).unwrap_or(w)));
            }
            ui.small(RichText::new(tr!("{} bench diterima.", l.n)).color(redup()));
            ui.separator();
            // angka
            ui.label(tr!("Volume: bench ini ±{} m³ · sudah diterima {} m³", angka(l.vol, 0), angka(kini.v0, 0)));
            ui.horizontal(|ui| {
                let lama = self.pd.target;
                opsional(ui, t("Target volume"), &mut self.pd.target, 100_000.0, " m³", t("Kosong = tanpa target. Selama mendesain tampil persen terhadap target."));
                if self.pd.target != lama {
                    kirim = Some(Perintah::Target(self.pd.target.unwrap_or(0.0)));
                }
            });
            if tv > 0.0 {
                let (p0, p1) = (100.0 * kini.v0 / tv, 100.0 * (kini.v0 + l.vol) / tv);
                let (r, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 8.0), egui::Sense::hover());
                let x = |p: f64| r.left() + r.width() * (p / 130.0).clamp(0.0, 1.0) as f32;
                let q = ui.painter();
                q.rect_filled(r, 4.0, redup().gamma_multiply(0.3));
                q.rect_filled(r.with_max_x(x(p1)), 4.0, Color32::from_rgb(0xa5, 0xd8, 0xff));
                q.rect_filled(r.with_max_x(x(p0)), 4.0, Color32::from_rgb(0x1f, 0x6f, 0xeb));
                q.vline(x(100.0), r.y_range(), Stroke::new(2.0, merah()));
                let w = if p1 > 100.0 + TOL { merah() } else if p1 >= 100.0 - TOL { hijau() } else { tx() };
                ui.colored_label(w, tr!("Sekarang {}% → bila bench ini diterima {}%", angka(p0, 0), angka(p1, 0)));
            }
            if !l.up {
                let mut s = tr!("RL sekarang {}", z1(l.z));
                if l.target_z.is_finite() {
                    s += &tr!(" · target {}", z1(l.target_z));
                    if l.z > l.target_z + 0.01 {
                        s += &tr!(" ({} bench lagi, ramp ±{} m)", angka(((l.z - l.target_z) / l.h - 1e-6).ceil(), 0), angka((l.z - l.target_z) / l.g, 0));
                    }
                }
                ui.label(s);
            }
            // jalan
            ui.separator();
            ui.label(tebal(t("Jalan di bench ini")));
            for (i, r) in l.ramps.iter().enumerate() {
                ui.horizontal(|ui| {
                    ui.label(tebal(tr!("Jalan {}", r.nm)));
                    ui.small(t(if r.dir > 0.0 { "berlawanan jarum jam" } else { "searah jarum jam" }));
                    let mut on = r.on;
                    if ui.checkbox(&mut on, t("aktif")).on_hover_text(t("Jalan turun di bench ini")).changed() {
                        kirim = Some(Perintah::Aktif(i, on));
                    }
                    if ui.small_button(t("⇄ Balik")).on_hover_text(t("Balik arah jalan mulai bench ini")).clicked() {
                        kirim = Some(Perintah::Pilih(Pilihan::Balik(i)));
                    }
                    let mut se = r.sb_end;
                    if ui.checkbox(&mut se, t("sb di ujung")).on_hover_text(t("Berbalik arah di akhir bench ini")).changed() {
                        kirim = Some(Perintah::Pilih(Pilihan::SbUjung(i)));
                    }
                    if r.sbs > 0 && ui.small_button(format!("{} sb ✕", r.sbs)).on_hover_text(t("Hapus switchback manual")).clicked() {
                        kirim = Some(Perintah::HapusSb(i));
                    }
                });
            }
            if l.ramps.is_empty() {
                ui.small(RichText::new(t("Tidak ada jalan. Tarik arah jalan untuk menambah jalan mulai bench ini.")).color(redup()));
            }
            let mut alat = |ui: &mut egui::Ui, k: &'static str, nm: &str, tip: &str| {
                let on = self.dig.aktif == Some(k);
                if ui.selectable_label(on, nm).on_hover_text(tip).clicked() {
                    dig = if on { "henti" } else { k };
                }
            };
            ui.horizontal_wrapped(|ui| {
                alat(ui, "pdj", t("↗ Tarik arah jalan (titik 1 → 2)"), t("Jalan terdekat (≤ 150 m dari titik 1) diarahkan ulang mulai bench ini; bila tidak ada, jalan baru ditambahkan"));
                alat(ui, "pds", t("↺ Klik titik switchback"), t("Klik di dinding bench yang dipratinjau: jalan berbalik arah di titik itu. Esc = selesai."));
            });
            // zona & bentuk
            if !l.up {
                ui.separator();
                ui.horizontal_wrapped(|ui| {
                    alat(ui, "pdz", t("▱ Gambar zona turun"), t("Bench Break: mulai bench berikutnya, penurunan hanya di dalam poligon zona; sisi lain berhenti (jadi lantai). Zona berlapis: penurunan hanya di irisan semua zona."));
                    for (i, z) in l.zona.iter().enumerate() {
                        if ui.small_button(format!("RL {} ✕", z1(z.1))).on_hover_text(t("Hapus zona ini")).clicked() {
                            kirim = Some(Perintah::HapusZona(i));
                        }
                    }
                });
                ui.horizontal_wrapped(|ui| {
                    ui.add_enabled_ui(l.bench.is_some(), |ui| {
                        bentuk = ui
                            .selectable_label(self.pd.ed.is_some(), t("✎ Ubah bentuk bench ini"))
                            .on_hover_text(t("Seret titik putih untuk memindah; klik atau seret titik kuning di tengah sisi untuk menambah titik; Shift+klik titik putih untuk menghapus. Hanya bisa mengecilkan ke arah dalam: batas geoteknik tetap dijaga."))
                            .clicked();
                    });
                    if ui.add_enabled(l.diubah, egui::Button::new(t("↺ Bentuk usulan"))).on_hover_text(t("Buang perubahan bentuk pada bench ini")).clicked() {
                        kirim = Some(Perintah::Bentuk(None));
                    }
                });
                if l.diubah {
                    ui.small(RichText::new(t("Bentuk bench ini sudah Anda ubah. Bagian yang keluar dari batas geoteknik tidak dipakai; badan jalan dipertahankan.")).color(redup()));
                }
                if let Some(g) = l.mask_gagal {
                    ui.colored_label(jingga(), tr!("Bentuk yang diubah terlalu kecil ({}): dipakai bentuk usulan.", henti(g)));
                }
            }
            // pandangan ke depan & saran
            if let Some(b) = l.bench.as_ref().filter(|_| !l.up) {
                ui.separator();
                ui.label(tebal(t("Pandangan ke depan"))).on_hover_text(t("Bila diteruskan apa adanya setelah bench ini"));
                match &kini.pandang {
                    None => {
                        ui.small(RichText::new(t("Menghitung…")).color(redup()));
                    }
                    Some(d) => {
                        if d.n > 0 {
                            ui.label(tr!("Masih bisa turun {} bench sampai lantai RL {}: berhenti karena {}.", d.n, z1(d.z), henti(d.stop)));
                            ui.label(tr!("Lantai: {} m², lebar ±{} m", angka(d.luas, 0), z1(d.lebar)));
                            if !d.jalan {
                                ui.colored_label(jingga(), t("Bench terakhir tanpa jalan."));
                            }
                        } else {
                            ui.label(tr!("Bench ini yang terakhir: {}. Lantai RL {}: {} m², lebar ±{} m.", henti(d.stop), z1(b.zt), angka(b.luas, 0), z1(b.lebar)));
                        }
                        if l.target_z.is_finite() {
                            if d.z > l.target_z + 0.01 {
                                ui.colored_label(merah(), tr!("RL target {} tidak tercapai dengan bentuk sekarang (kurang {} bench).", z1(l.target_z), angka((d.z - l.target_z) / l.h, 0)));
                            } else {
                                ui.colored_label(hijau(), tr!("RL target {} tercapai.", z1(l.target_z)));
                            }
                        }
                        if let Some(j) = d.jarak {
                            let s: Vec<String> = ["utara", "timur", "selatan", "barat"].iter().zip(j).filter(|q| q.1 < 1e8).map(|(n, d)| if d < 1.0 { format!("{} {}", t(n), t("menempel")) } else { format!("{} ±{} m", t(n), angka(d, 0)) }).collect();
                            ui.small(tr!("Jarak ke pit final di RL {}: {}", z1(b.zt), s.join(" · ")));
                        }
                    }
                }
                for s in &kini.saran {
                    egui::Frame::new().fill(jingga().gamma_multiply(0.12)).inner_margin(6).corner_radius(3).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(tr!("Saran: {}", kalimat(s, &l)));
                        if let Saran::JalanLain(p, ..) = s
                            && ui.small_button(t("Terapkan")).clicked()
                        {
                            kirim = Some(Perintah::Pilih(*p));
                        }
                    });
                }
            }
            // langkah
            ui.separator();
            let sibuk = self.pd.kerja.as_ref().is_some_and(|k| k.kini.lock().is_ok_and(|g| g.selesai < k.terkirim));
            if ui.add_enabled(l.bench.is_some() && !sibuk, egui::Button::new(tebal(t("✓ Terima bench ini & lanjut"))).min_size(egui::vec2(ui.available_width(), 28.0))).clicked() {
                kirim = Some(Perintah::Terima);
            }
            ui.horizontal_wrapped(|ui| {
                if ui.add_enabled(l.bisa_batal && !sibuk, egui::Button::new(t("↶ Batalkan bench terakhir"))).clicked() {
                    kirim = Some(Perintah::Batal);
                }
                if ui.add_enabled(l.bench.is_some() && !sibuk, egui::Button::new(t("▶ Otomatis sampai habis"))).clicked() {
                    kirim = Some(Perintah::Otomatis);
                }
            });
            ui.horizontal_wrapped(|ui| {
                selesai = ui.add_enabled(l.n > 0 && !sibuk && self.pf.hasil.is_some(), egui::Button::new(tebal(t("■ Selesai: jadikan hasil")))).clicked();
                buang = ui.button(t("✕ Buang desain ini")).on_hover_text(t("Kembali ke hasil Pit final sebelumnya")).clicked();
            });
            ui.small(RichText::new(t("Pintasan: Enter terima · Backspace batalkan · R balik arah jalan A · S klik switchback")).color(redup()));
        });
        self.pd.buka = buka;
        if let Some(p) = kirim {
            if matches!(p, Perintah::Bentuk(None)) {
                self.pd.ed = None;
            }
            self.pd_kirim(p);
        }
        match dig {
            "" => {}
            "henti" => self.dig = Default::default(),
            k => self.dig_mulai(if k == "pdj" { "pdj" } else if k == "pds" { "pds" } else { "pdz" }),
        }
        if bentuk {
            if self.pd.ed.take().is_none() {
                self.pd_ed_mulai();
            }
        }
        if selesai {
            self.pd_selesai();
        } else if buang {
            self.pd_buang();
        }
    }
}

/// isian angka yang boleh kosong
fn opsional(ui: &mut egui::Ui, nm: &str, v: &mut Option<f64>, awal: f64, suf: &str, tip: &str) {
    let mut on = v.is_some();
    ui.checkbox(&mut on, nm).on_hover_text(tip);
    let mut x = v.unwrap_or(awal);
    let laju = (x.abs() * 0.005).max(0.5);
    ui.add_enabled(on, egui::DragValue::new(&mut x).speed(laju).suffix(suf));
    *v = on.then_some(x);
    ui.end_row();
}

/// `gdHit`: titik (≤ 11 px) lebih dulu, lalu tengah sisi (≤ 9 px) → (cincin, indeks, apakah titik)
fn titik_kena(ed: &[Vec<P2>], m: egui::Pos2, ke: &dyn Fn(P2) -> Option<egui::Pos2>) -> Option<(usize, usize, bool)> {
    let cari = |titik: bool| {
        let mut b = (if titik { 11.0f32 } else { 9.0 }, None);
        for (r, c) in ed.iter().enumerate() {
            for i in 0..c.len() {
                let q = if titik { c[i] } else { [(c[i][0] + c[(i + 1) % c.len()][0]) / 2.0, (c[i][1] + c[(i + 1) % c.len()][1]) / 2.0] };
                if let Some(d) = ke(q).map(|q| q.distance(m)).filter(|&d| d < b.0) {
                    b = (d, Some((r, i, titik)));
                }
            }
        }
        b.1
    };
    cari(true).or_else(|| cari(false))
}
/// `angAt`: sudut (0–180°) di titik `i`
fn sudut_di(c: &[P2], i: usize) -> f64 {
    let n = c.len();
    let (a, b, d) = (c[(i + n - 1) % n], c[i], c[(i + 1) % n]);
    let (u, v) = ([a[0] - b[0], a[1] - b[1]], [d[0] - b[0], d[1] - b[1]]);
    (u[0] * v[1] - u[1] * v[0]).atan2(u[0] * v[0] + u[1] * v[1]).abs().to_degrees()
}

#[cfg(test)]
mod uji {
    use super::*;
    #[test]
    fn titik_lebih_dulu_dari_tengah_sisi() {
        let ed = vec![vec![[0.0, 0.0], [100.0, 0.0], [100.0, 100.0], [0.0, 100.0]]];
        let ke = |q: P2| Some(egui::pos2(q[0] as f32, q[1] as f32));
        assert_eq!(titik_kena(&ed, egui::pos2(98.0, 3.0), &ke), Some((0, 1, true)));
        assert_eq!(titik_kena(&ed, egui::pos2(52.0, 4.0), &ke), Some((0, 0, false)));
        assert_eq!(titik_kena(&ed, egui::pos2(3.0, 52.0), &ke), Some((0, 3, false)));
        assert_eq!(titik_kena(&ed, egui::pos2(50.0, 50.0), &ke), None);
    }
    #[test]
    fn sudut_persegi_dan_lancip() {
        let c = [[0.0, 0.0], [100.0, 0.0], [100.0, 100.0], [0.0, 100.0]];
        assert!((0..4).all(|i| (sudut_di(&c, i) - 90.0).abs() < 1e-9));
        assert!((sudut_di(&[[0.0, 0.0], [10.0, 0.0], [10.0, 10.0]], 0) - 45.0).abs() < 1e-9);
    }
}
