//! **Kursor demo** ("tangan" virtual): naskah demo dijalankan lewat masukan asli egui — gerak penunjuk, tekan /
//! lepas tombol, seret, roda, ketik huruf demi huruf, tombol keyboard — sehingga setiap tombol, menu, isian dan titik
//! digit benar-benar diklik seperti oleh pengguna. Posisi widget ditemukan dari teksnya lewat kait `egui::CATAT_WIDGET`
//! (patch vendor egui). Lintasan & tempo: `oreworks::kursor` (minimum-jerk, Fitts, lengkung & koreksi kecil).
//!
//! Masukan mouse asli diabaikan selama naskah berjalan; klik asli di luar kartu = jeda (kendali kembali ke pengguna),
//! penunjuk asli di atas kartu menahan naskah agar tombol kartu bisa diklik.

use crate::App;
use eframe::egui::{self, Color32, Event, Key, LayerId, Modifiers, Order, Pos2, Rect, Vec2};
use oreworks::kursor::{jalur_seret, rencana, Acak, Lintasan};
use std::collections::VecDeque;
use std::sync::Mutex;

// ---------------- pencatat widget ----------------

#[derive(Clone, Debug)]
pub struct Widget {
    pub r: Rect,
    pub lapis: LayerId,
    pub teks: String,
    #[allow(dead_code)] // untuk diagnosa (OW_DBG_NASKAH)
    pub peran: egui::Role,
}

impl Widget {
    /// teks persis — teks naskah (Indonesia) atau terjemahannya di bahasa antarmuka aktif
    fn sama(&self, s: &str) -> bool {
        self.teks == s || (crate::bahasa::aktif() != 0 && self.teks == crate::bahasa::t(s))
    }
    fn awal(&self, s: &str) -> bool {
        self.teks.starts_with(s) || (crate::bahasa::aktif() != 0 && self.teks.starts_with(crate::bahasa::t(s).as_str()))
    }
    fn memuat(&self, s: &str) -> bool {
        self.teks.contains(s) || (crate::bahasa::aktif() != 0 && self.teks.contains(crate::bahasa::t(s).as_str()))
    }
}

static CATAT: Mutex<Vec<Widget>> = Mutex::new(Vec::new());

/// berkas "dipilih" di dialog berkas selama demo berkursor (dialog sistem tidak dibuka); antrean FIFO
pub static BERKAS_DEMO: Mutex<VecDeque<std::path::PathBuf>> = Mutex::new(VecDeque::new());

pub fn berkas_demo() -> Option<std::path::PathBuf> {
    BERKAS_DEMO.lock().ok().and_then(|mut q| q.pop_front())
}

fn catat(r: Rect, lapis: LayerId, info: &egui::WidgetInfo) {
    let teks = info.label.clone().or_else(|| info.current_text_value.clone()).or_else(|| info.hint_text.clone()).unwrap_or_default();
    if let Ok(mut v) = CATAT.lock() {
        v.push(Widget { r, lapis, teks: teks.trim().to_string(), peran: info.role });
    }
}

fn urut_lapis(o: Order) -> u8 {
    match o {
        Order::Background => 0,
        Order::Middle => 1,
        Order::Foreground => 2,
        Order::Tooltip => 3,
        Order::Debug => 4,
    }
}

// ---------------- naskah ----------------

pub type FnApp = Box<dyn FnOnce(&mut App)>;
pub type Syarat = Box<dyn Fn(&App) -> bool>;

/// sasaran penunjuk
pub enum Sasaran {
    /// widget berteks persis / berawalan / memuat (urutan itu); `n` = kemunculan ke-n
    Teks(String, usize),
    /// widget berteks di lapisan (jendela / menu) yang memuat widget berteks `jendela`
    Di(String, String),
    /// widget ke-k sesudah widget berteks `label` di lapisan yang sama (isian di samping label)
    Sesudah(String, usize),
    /// widget tepat sebelum label (mis. kotak centang baris pohon)
    Sebelum(String, usize),
    /// butir di popup / menu yang sedang terbuka (lapisan Foreground ke atas)
    Popup(String),
    /// widget bertuliskan `.1` yang sebaris (terdekat secara tegak) dengan label `.0`
    Sebaris(String, String),
    /// titik kanvas penampang / Studio (koordinat kanvas: x sepanjang penampang, y = RL / N)
    Pn([f64; 2]),
    /// posisi layar langsung
    Layar(Pos2),
    /// posisi dihitung saat langkah dimulai
    Hitung(Box<dyn Fn(&App) -> Option<Pos2>>),
}

pub fn teks(s: &str) -> Sasaran {
    Sasaran::Teks(s.into(), 0)
}
pub fn di(s: &str, jendela: &str) -> Sasaran {
    Sasaran::Di(s.into(), jendela.into())
}

pub enum Op {
    /// ganti kartu keterangan (bab, judul, kalimat)
    Kartu(String, String, String),
    Ke(Sasaran),
    Klik(Sasaran, Modifiers),
    KlikKanan(Sasaran),
    KlikGanda(Sasaran),
    /// tekan di titik pertama, seret lewat titik-titik berikutnya, lepas (`v` px/s)
    Seret(Vec<Sasaran>, f64),
    /// ketik teks huruf demi huruf (isian harus sudah fokus); `ganti` = Ctrl+A dulu
    Ketik(String, bool),
    Tombol(Key, Modifiers),
    /// putar roda di posisi sekarang (langkah, + = perbesar)
    Roda(f32, u32),
    Diam(f64),
    Jalan(FnApp),
    /// tunggu sampai syarat terpenuhi (maks ms jam demo), lalu lanjut
    Tunggu(Syarat, f64),
    /// rakit op berikutnya saat langkah ini dicapai
    Rakit(Box<dyn FnOnce(&mut App) -> Vec<Op>>),
    /// jalankan `ops` hanya bila teks ini tidak tampak di layar
    BilaTakAda(String, Vec<Op>),
}

#[derive(Default)]
struct Jalan {
    fase: u8,
    t0: f64,
    lin: Option<Lintasan>,
    pts: Vec<Pos2>,
    i: usize,
    lebar: f64,
}

pub struct Naskah {
    pub ops: VecDeque<Op>,
    jl: Option<Jalan>,
    pub kartu: (String, String, String),
    pub no_kartu: usize,
    pub n_kartu: usize,
    acak: Acak,
    pub pos: Pos2,
    pub tekan: bool,
    mods: Modifiers,
    keluar: Vec<Event>,
    pub riak: Vec<(Pos2, f64)>,
    /// rect kartu (bingkai lalu) — penunjuk asli di sini menahan naskah
    pub kartu_r: Option<Rect>,
    pub tahan: bool,
    /// widget bingkai lalu
    w: Vec<Widget>,
    /// kunci widget bingkai sebelumnya (teks + kotak dibulatkan) untuk uji kestabilan
    w_lalu: std::collections::HashSet<(String, [i32; 4])>,
    pub gagal: Vec<String>,
}

impl Naskah {
    pub fn baru(ops: Vec<Op>, benih: u64) -> Naskah {
        let n_kartu = ops.iter().filter(|o| matches!(o, Op::Kartu(..))).count();
        Naskah {
            ops: ops.into(),
            jl: None,
            kartu: Default::default(),
            no_kartu: 0,
            n_kartu,
            acak: Acak::baru(benih),
            pos: Pos2::new(800.0, 500.0),
            tekan: false,
            mods: Modifiers::NONE,
            keluar: Vec::new(),
            riak: Vec::new(),
            kartu_r: None,
            tahan: false,
            w: Vec::new(),
            w_lalu: Default::default(),
            gagal: Vec::new(),
        }
    }

    fn cari_teks(&self, s: &str, lapis: Option<LayerId>) -> Vec<&Widget> {
        let kartu = self.kartu_r;
        let ok = |w: &&Widget| lapis.is_none_or(|l| w.lapis == l) && w.r.is_positive() && !kartu.is_some_and(|k| k.intersects(w.r));
        // persis / berawalan dulu (lapisan teratas menang: menu & jendela di atas panel); memuat hanya bila tak ada
        for uji in [0, 1] {
            let mut v: Vec<(u8, u8, &Widget)> = self
                .w
                .iter()
                .filter(ok)
                .filter_map(|w| {
                    let m = if uji == 0 {
                        if w.sama(s) {
                            0
                        } else if w.awal(s) {
                            1
                        } else {
                            return None;
                        }
                    } else if w.memuat(s) {
                        2
                    } else {
                        return None;
                    };
                    Some((urut_lapis(w.lapis.order), m, w))
                })
                .collect();
            if v.is_empty() {
                continue;
            }
            let top = v.iter().map(|x| x.0).max().unwrap();
            v.retain(|x| x.0 == top);
            let best = v.iter().map(|x| x.1).min().unwrap();
            v.retain(|x| x.1 == best);
            return v.into_iter().map(|x| x.2).collect();
        }
        Vec::new()
    }

    /// posisi & lebar sasaran; None = belum tampak
    fn posisi(&mut self, app: &App, s: &Sasaran) -> Option<(Pos2, f64)> {
        self.posisi_(app, s).filter(|(p, _)| p.x.is_finite() && p.y.is_finite())
    }

    fn posisi_(&mut self, app: &App, s: &Sasaran) -> Option<(Pos2, f64)> {
        let tengah = |r: Rect, a: &mut Acak| {
            // tangan tidak selalu tepat di tengah: sedikit acak di dalam 30 % tengah tombol
            let dx = (a.antara(-0.15, 0.15) as f32) * r.width().min(120.0);
            let dy = (a.antara(-0.12, 0.12) as f32) * r.height();
            (r.center() + Vec2::new(dx, dy), r.width().min(r.height()) as f64)
        };
        match s {
            Sasaran::Teks(t, n) => {
                let r = self.cari_teks(t, None).get(*n).map(|w| w.r)?;
                Some(tengah(r, &mut self.acak))
            }
            Sasaran::Di(t, j) => {
                let l = self.cari_teks(j, None).first().map(|w| w.lapis)?;
                let r = self.cari_teks(t, Some(l)).first().map(|w| w.r)?;
                Some(tengah(r, &mut self.acak))
            }
            Sasaran::Sesudah(t, k) => {
                // label persis di lapisan teratas (jendela di atas panel), lalu yang berawalan
                let top = |f: &dyn Fn(&Widget) -> bool| self.w.iter().enumerate().filter(|(_, w)| f(w) && w.r.is_positive()).max_by(|(_, a), (_, b)| urut_lapis(a.lapis.order).cmp(&urut_lapis(b.lapis.order)).then(b.r.left().total_cmp(&a.r.left())).then(b.r.top().total_cmp(&a.r.top()))).map(|(i, _)| i);
                let i = top(&|w: &Widget| w.sama(t)).or_else(|| top(&|w: &Widget| w.awal(t)))?;
                let l = self.w[i].lapis;
                let r = self.w[i + 1..].iter().filter(|w| w.lapis == l && w.r.is_positive()).nth(*k).map(|w| w.r)?;
                Some(tengah(r, &mut self.acak))
            }
            Sasaran::Sebelum(t, k) => {
                // baris paling kiri (pohon Project / daftar di jendela), bukan legenda di kanan
                let i = self.w.iter().enumerate().filter(|(_, w)| w.sama(t) && w.r.is_positive()).min_by(|a, b| a.1.r.left().total_cmp(&b.1.r.left())).map(|(i, _)| i)?;
                let l = self.w[i].lapis;
                let r = self.w[..i].iter().rev().filter(|w| w.lapis == l && w.r.is_positive()).nth(*k).map(|w| w.r)?;
                Some((r.center(), r.width().min(r.height()) as f64))
            }
            Sasaran::Sebaris(l, t) => {
                let a = self.w.iter().filter(|w| w.sama(l) && w.r.is_positive()).min_by(|a, b| a.r.left().total_cmp(&b.r.left()))?.r;
                let r = self.w.iter().filter(|w| w.sama(t) && w.r.is_positive() && w.lapis == self.w.iter().find(|x| x.r == a).map(|x| x.lapis).unwrap_or(w.lapis)).min_by(|x, y| (x.r.center().y - a.center().y).abs().total_cmp(&(y.r.center().y - a.center().y).abs()))?.r;
                Some(tengah(r, &mut self.acak))
            }
            Sasaran::Popup(t) => {
                let ok = |w: &&Widget| urut_lapis(w.lapis.order) >= 2 && w.r.is_positive() && !self.kartu_r.is_some_and(|k| k.intersects(w.r));
                let r = self.w.iter().filter(ok).find(|w| w.sama(t)).or_else(|| self.w.iter().filter(ok).find(|w| w.awal(t))).map(|w| w.r)?;
                Some(tengah(r, &mut self.acak))
            }
            Sasaran::Pn(p) => app.pn_layar(*p).map(|q| (q, 10.0)),
            Sasaran::Layar(p) => Some((*p, 14.0)),
            Sasaran::Hitung(f) => f(app).map(|q| (q, 12.0)),
        }
    }

    fn gagal_catat(&mut self, s: String) {
        if std::env::var_os("OW_DBG_NASKAH").is_some() {
            eprintln!("   GAGAL: {s} · kartu \"{}\"", self.kartu.1);
        }
        self.gagal.push(s);
    }

    fn gerak_ke(&mut self, b: Pos2, w: f64) -> Lintasan {
        rencana([self.pos.x as f64, self.pos.y as f64], [b.x as f64, b.y as f64], w, &mut self.acak)
    }

    fn pindah(&mut self, p: Pos2) {
        if (p - self.pos).length() > 0.01 {
            self.pos = p;
            self.keluar.push(Event::PointerMoved(p));
        }
    }

    fn tombol(&mut self, b: egui::PointerButton, ditekan: bool) {
        self.tekan = ditekan;
        self.keluar.push(Event::PointerButton { pos: self.pos, button: b, pressed: ditekan, modifiers: self.mods });
    }

    /// bingkai baru: kirim masukan virtual ke egui (dipanggil dari `raw_input_hook`).
    /// true = pengguna mengklik di luar kartu → demo dijeda, kendali kembali ke pengguna
    pub fn suntik(&mut self, raw: &mut egui::RawInput, jeda: bool) -> bool {
        // widget bingkai lalu
        if let Ok(mut v) = CATAT.lock() {
            // hanya widget yang kotaknya sama dengan bingkai sebelumnya (jendela / popup baru
            // muncul dulu di posisi sementara saat pass penentuan ukuran; animasi gulir)
            let baru = std::mem::take(&mut *v);
            let kunci = |w: &Widget| (w.teks.clone(), [w.r.min.x.round() as i32, w.r.min.y.round() as i32, w.r.max.x.round() as i32, w.r.max.y.round() as i32]);
            let lalu: std::collections::HashSet<(String, [i32; 4])> = baru.iter().map(kunci).collect();
            self.w = baru.into_iter().filter(|w| self.w_lalu.contains(&kunci(w))).collect();
            self.w_lalu = lalu;
        }
        // masukan mouse asli
        let mut klik_asli = false;
        let mut asli_di_kartu = false;
        for e in &raw.events {
            match e {
                Event::PointerMoved(p) | Event::PointerButton { pos: p, .. } => {
                    if self.kartu_r.is_some_and(|r| r.expand(6.0).contains(*p)) {
                        asli_di_kartu = true;
                    }
                    if matches!(e, Event::PointerButton { pressed: true, .. }) && !asli_di_kartu {
                        klik_asli = true;
                    }
                }
                _ => {}
            }
        }
        if std::env::var_os("OW_DBG_NASKAH").is_some() && (asli_di_kartu || klik_asli) {
            eprintln!("   masukan asli: kartu={asli_di_kartu} klik={klik_asli} {:?}", raw.events.iter().filter(|e| matches!(e, Event::PointerMoved(_) | Event::PointerButton { .. })).collect::<Vec<_>>());
        }
        if jeda {
            self.tahan = false;
            return false;
        }
        if asli_di_kartu {
            // pengguna menuju tombol kartu: biarkan masukan asli lewat, naskah ditahan
            self.tahan = true;
            return false;
        }
        if klik_asli {
            // klik asli di luar kartu: serahkan kendali (masukan asli lewat apa adanya)
            self.keluar.clear();
            if self.tekan {
                self.tekan = false;
                raw.events.insert(0, Event::PointerButton { pos: self.pos, button: egui::PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE });
            }
            self.mods = Modifiers::NONE;
            return true;
        }
        if self.tahan {
            // penunjuk asli meninggalkan kartu → kembalikan posisi virtual
            self.tahan = false;
            self.keluar.insert(0, Event::PointerMoved(self.pos));
        }
        raw.events.retain(|e| !matches!(e, Event::PointerMoved(_) | Event::PointerButton { .. } | Event::MouseWheel { .. } | Event::PointerGone | Event::MouseMoved(_) | Event::Touch { .. }));
        raw.events.append(&mut self.keluar);
        false
    }

    /// satu bingkai naskah pada jam demo `t` (ms); true = naskah habis
    pub fn langkah(app: &mut App, t: f64, cepat: bool) -> bool {
        loop {
            let Some(mut n) = app.dm.naskah.take() else { return true };
            if n.tahan {
                app.dm.naskah = Some(n);
                return false;
            }
            let Some(op) = n.ops.pop_front() else {
                app.dm.naskah = Some(n);
                return true;
            };
            let mut jl = n.jl.take().unwrap_or_else(|| Jalan { t0: t, ..Default::default() });
            if std::env::var_os("OW_DBG_OP").is_some() && jl.fase == 0 && jl.t0 == t {
                let nm = match &op { Op::Kartu(..) => "Kartu", Op::Ke(_) => "Ke", Op::Klik(..) => "Klik", Op::KlikKanan(_) => "KlikKanan", Op::KlikGanda(_) => "KlikGanda", Op::Seret(..) => "Seret", Op::Ketik(..) => "Ketik", Op::Tombol(..) => "Tombol", Op::Roda(..) => "Roda", Op::Diam(_) => "Diam", Op::Jalan(_) => "Jalan", Op::Tunggu(..) => "Tunggu", Op::Rakit(_) => "Rakit", Op::BilaTakAda(..) => "BilaTakAda" };
                eprintln!("   op {nm} @{:.1}s", t / 1000.0);
            }
            let (selesai, op) = n.jalankan(app, op, &mut jl, t, cepat);
            match op {
                // op sekali jalan yang mengubah App: dijalankan di luar pinjaman naskah
                Some(Op::Jalan(f)) => {
                    app.dm.naskah = Some(n);
                    f(app);
                    continue;
                }
                Some(Op::BilaTakAda(x, ops)) => {
                    if !n.w.iter().any(|w| w.sama(&x) && w.r.is_positive()) {
                        for o in ops.into_iter().rev() {
                            n.ops.push_front(o);
                        }
                    }
                    app.dm.naskah = Some(n);
                    continue;
                }
                Some(Op::Rakit(f)) => {
                    let baru = f(app);
                    for o in baru.into_iter().rev() {
                        n.n_kartu += matches!(o, Op::Kartu(..)) as usize;
                        n.ops.push_front(o);
                    }
                    app.dm.naskah = Some(n);
                    continue;
                }
                Some(op) if !selesai => {
                    n.ops.push_front(op);
                    n.jl = Some(jl);
                    app.dm.naskah = Some(n);
                    return false;
                }
                _ => {
                    n.jl = None;
                    app.dm.naskah = Some(n);
                    // op instan (kartu, jalan) → lanjut di bingkai yang sama
                    continue;
                }
            }
        }
    }

    /// jalankan op satu bingkai. Kembali (selesai, op) — op dikembalikan bila belum selesai atau perlu App.
    fn jalankan(&mut self, app: &App, op: Op, jl: &mut Jalan, t: f64, cepat: bool) -> (bool, Option<Op>) {
        let dt = t - jl.t0;
        let tempo = |a: &mut Acak, lo: f64, hi: f64| if cepat { 0.0 } else { a.antara(lo, hi) };
        match op {
            Op::Kartu(a, b, c) => {
                if std::env::var_os("OW_DBG_NASKAH").is_some() {
                    eprintln!("[{:7.1}s] {a} · {b}", t / 1000.0);
                }
                self.kartu = (a, b, c);
                self.no_kartu += 1;
                (true, None)
            }
            Op::Jalan(_) | Op::Rakit(_) | Op::BilaTakAda(..) => (true, Some(op)),
            Op::Diam(ms) => (cepat || dt >= ms, Some(op)),
            Op::Tunggu(ref f, maks) => {
                if f(app) {
                    return (true, None);
                }
                if dt > maks {
                    self.gagal_catat(format!("tunggu > {maks} ms"));
                    return (true, None);
                }
                (false, Some(op))
            }
            Op::Ke(ref s) | Op::Klik(ref s, _) | Op::KlikKanan(ref s) | Op::KlikGanda(ref s) => {
                let tombol = match op {
                    Op::KlikKanan(_) => egui::PointerButton::Secondary,
                    _ => egui::PointerButton::Primary,
                };
                let mods = if let Op::Klik(_, m) = op { m } else { Modifiers::NONE };
                match jl.fase {
                    // cari sasaran (tunggu sampai tampak, maks 4 s)
                    0 => {
                        match self.posisi(app, s) {
                            Some((p, w)) => {
                                if std::env::var_os("OW_DBG_NASKAH").is_some() {
                                    if let Sasaran::Teks(x, _) | Sasaran::Di(x, _) | Sasaran::Sesudah(x, _) | Sasaran::Sebelum(x, _) | Sasaran::Popup(x) | Sasaran::Sebaris(_, x) = s {
                                        let nm = self.w.iter().filter(|q| q.r.contains(p)).map(|q| q.teks.clone()).collect::<Vec<_>>().join(" | ");
                                        eprintln!("      klik \"{x}\" @ ({:.0},{:.0}) → [{nm}]", p.x, p.y);
                                    }
                                }
                                jl.lin = Some(if cepat { Lintasan::default() } else { self.gerak_ke(p, w) });
                                jl.pts = vec![p];
                                jl.lebar = w;
                                jl.fase = 1;
                                jl.t0 = t;
                            }
                            None if dt > 4000.0 || cepat && dt > 1500.0 => {
                                self.gagal_catat(match s {
                                    Sasaran::Teks(x, _) | Sasaran::Di(x, _) | Sasaran::Sesudah(x, _) | Sasaran::Sebelum(x, _) | Sasaran::Popup(x) | Sasaran::Sebaris(_, x) => format!("\"{x}\" tidak ditemukan"),
                                    _ => "sasaran tidak tampak".into(),
                                });
                                return (true, None);
                            }
                            None => {}
                        }
                        (false, Some(op))
                    }
                    1 => {
                        let lin = jl.lin.as_ref().unwrap();
                        if cepat || dt >= lin.lama() {
                            self.pindah(jl.pts[0]);
                            if matches!(op, Op::Ke(_)) {
                                return (true, None);
                            }
                            jl.fase = 2;
                            jl.t0 = t;
                            jl.lebar = tempo(&mut self.acak, 70.0, 150.0);
                        } else {
                            let p = lin.at(dt);
                            self.pindah(Pos2::new(p[0] as f32, p[1] as f32));
                        }
                        (false, Some(op))
                    }
                    // diam sejenak di atas sasaran, lalu tekan
                    2 => {
                        if dt >= jl.lebar {
                            self.mods = mods;
                            self.keluar.push(Event::ModifiersChanged(mods));
                            self.tombol(tombol, true);
                            self.riak.push((self.pos, t));
                            jl.fase = 3;
                            jl.t0 = t;
                            jl.lebar = tempo(&mut self.acak, 70.0, 115.0).max(20.0);
                        }
                        (false, Some(op))
                    }
                    3 => {
                        if dt >= jl.lebar {
                            self.tombol(tombol, false);
                            if matches!(op, Op::KlikGanda(_)) && jl.i == 0 {
                                jl.i = 1;
                                jl.fase = 2;
                                jl.t0 = t;
                                jl.lebar = tempo(&mut self.acak, 70.0, 100.0).max(20.0);
                                return (false, Some(op));
                            }
                            jl.fase = 4;
                            jl.t0 = t;
                            jl.lebar = tempo(&mut self.acak, 110.0, 220.0);
                        }
                        (false, Some(op))
                    }
                    _ => {
                        if dt >= jl.lebar {
                            if self.mods != Modifiers::NONE {
                                self.mods = Modifiers::NONE;
                                self.keluar.push(Event::ModifiersChanged(Modifiers::NONE));
                            }
                            return (true, None);
                        }
                        (false, Some(op))
                    }
                }
            }
            Op::Seret(ref l, v) => match jl.fase {
                0 => {
                    let mut pts = Vec::new();
                    for s in l {
                        match self.posisi(app, s) {
                            Some((p, _)) => pts.push(p),
                            None => {
                                if dt > 4000.0 {
                                    self.gagal_catat("titik seret tidak tampak".into());
                                    return (true, None);
                                }
                                return (false, Some(op));
                            }
                        }
                    }
                    jl.lin = Some(if cepat { Lintasan::default() } else { self.gerak_ke(pts[0], 10.0) });
                    jl.pts = pts;
                    jl.fase = 1;
                    jl.t0 = t;
                    (false, Some(op))
                }
                1 => {
                    let lin = jl.lin.as_ref().unwrap();
                    if cepat || dt >= lin.lama() {
                        self.pindah(jl.pts[0]);
                        jl.fase = 2;
                        jl.t0 = t;
                    } else {
                        let p = lin.at(dt);
                        self.pindah(Pos2::new(p[0] as f32, p[1] as f32));
                    }
                    (false, Some(op))
                }
                2 => {
                    if cepat || dt >= 110.0 {
                        self.tombol(egui::PointerButton::Primary, true);
                        self.riak.push((self.pos, t));
                        let p: Vec<[f64; 2]> = jl.pts.iter().map(|q| [q.x as f64, q.y as f64]).collect();
                        jl.lin = Some(jalur_seret(&p, v));
                        jl.fase = 3;
                        jl.t0 = t;
                    }
                    (false, Some(op))
                }
                3 => {
                    let lin = jl.lin.as_ref().unwrap();
                    if cepat || dt >= lin.lama() {
                        self.pindah(*jl.pts.last().unwrap());
                        jl.fase = 4;
                        jl.t0 = t;
                    } else {
                        let p = lin.at(dt);
                        self.pindah(Pos2::new(p[0] as f32, p[1] as f32));
                    }
                    (false, Some(op))
                }
                4 => {
                    if cepat || dt >= 90.0 {
                        self.tombol(egui::PointerButton::Primary, false);
                        jl.fase = 5;
                        jl.t0 = t;
                    }
                    (false, Some(op))
                }
                _ => (cepat || dt >= 140.0, Some(op)),
            },
            Op::Ketik(ref s, ganti) => {
                if jl.fase == 0 {
                    if ganti {
                        let m = Modifiers::COMMAND;
                        self.keluar.push(Event::Key { key: Key::A, physical_key: None, pressed: true, repeat: false, modifiers: m });
                        self.keluar.push(Event::Key { key: Key::A, physical_key: None, pressed: false, repeat: false, modifiers: m });
                    }
                    jl.fase = 1;
                    jl.t0 = t;
                    jl.lebar = 140.0;
                    return (false, Some(op));
                }
                let c: Vec<char> = s.chars().collect();
                // satu huruf tiap 55–150 ms, sesekali jeda berpikir di spasi
                while jl.i < c.len() && (cepat || dt >= jl.lebar) {
                    self.keluar.push(Event::Text(c[jl.i].to_string()));
                    jl.i += 1;
                    jl.t0 = t;
                    jl.lebar = if c[jl.i - 1] == ' ' { self.acak.antara(160.0, 280.0) } else { self.acak.antara(55.0, 150.0) };
                    if !cepat {
                        break;
                    }
                }
                (jl.i >= c.len() && (cepat || dt >= 120.0), Some(op))
            }
            Op::Tombol(k, m) => {
                match jl.fase {
                    0 => {
                        self.keluar.push(Event::Key { key: k, physical_key: None, pressed: true, repeat: false, modifiers: m });
                        jl.fase = 1;
                        jl.t0 = t;
                    }
                    1 => {
                        if cepat || dt >= 80.0 {
                            self.keluar.push(Event::Key { key: k, physical_key: None, pressed: false, repeat: false, modifiers: m });
                            jl.fase = 2;
                            jl.t0 = t;
                        }
                    }
                    _ => return (cepat || dt >= 160.0, None),
                }
                (false, Some(op))
            }
            Op::Roda(d, n) => {
                // satu takik tiap ~70 ms
                let k = if cepat { n } else { ((dt / 70.0) as u32).min(n) };
                while (jl.i as u32) < k {
                    self.keluar.push(Event::MouseWheel { unit: egui::MouseWheelUnit::Line, delta: Vec2::new(0.0, d), phase: egui::TouchPhase::Move, source: egui::MouseWheelSource::Wheel, modifiers: Modifiers::NONE });
                    jl.i += 1;
                }
                (jl.i as u32 >= n && (cepat || dt >= 70.0 * n as f64 + 120.0), Some(op))
            }
        }
    }
}

impl App {
    /// pasang / lepas kait pencatat widget
    pub(crate) fn kursor_kait(on: bool) {
        if let Ok(mut f) = egui::CATAT_WIDGET.write() {
            *f = if on { Some(catat) } else { None };
        }
        if !on {
            if let Ok(mut v) = CATAT.lock() {
                v.clear();
            }
        }
    }

    /// titik kanvas penampang → layar (transformasi bingkai lalu)
    /// kanvas → layar tanpa batas tampak
    pub(crate) fn pn_layar_bebas(&self, p: [f64; 2]) -> Option<Pos2> {
        let (r, ve, v) = self.pn.xf?;
        let (w, h) = (r.width() as f64, r.height() as f64);
        Some(Pos2::new((r.left() as f64 + w / 2.0 + 20.0 + (p[0] - v.cx) * v.s) as f32, (r.top() as f64 + h / 2.0 - 12.0 - (p[1] - v.cy) * v.s * ve) as f32))
    }

    /// bagian kanvas penampang yang tidak tertutup jendela Studio Implisit / Intip 3D
    pub(crate) fn pn_tampak(&self) -> Option<Rect> {
        let (r, _, _) = self.pn.xf?;
        let mut v = r.shrink(36.0);
        if let Some(w) = self.im.r_win.filter(|_| self.im.buka) {
            if w.left() > v.center().x - 200.0 {
                v.max.x = v.max.x.min(w.left() - 24.0);
            }
        }
        if let Some(p) = self.ms.r_pip.filter(|_| self.tab_vp == crate::TabVp::Studio) {
            v.min.y = v.min.y.max(p.bottom() + 12.0);
        }
        Some(v)
    }

    pub(crate) fn pn_layar(&self, p: [f64; 2]) -> Option<Pos2> {
        let (r, ve, v) = self.pn.xf?;
        let (w, h) = (r.width() as f64, r.height() as f64);
        let q = Pos2::new((r.left() as f64 + w / 2.0 + 20.0 + (p[0] - v.cx) * v.s) as f32, (r.top() as f64 + h / 2.0 - 12.0 - (p[1] - v.cy) * v.s * ve) as f32);
        let tutup = (self.tab_vp == crate::TabVp::Studio && self.ms.r_pip.is_some_and(|r| r.expand(6.0).contains(q))) || (self.im.buka && self.im.r_win.is_some_and(|r| r.expand(6.0).contains(q)));
        (r.shrink(4.0).contains(q) && !tutup).then_some(q)
    }

    /// gambar kursor virtual + riak klik (lapisan teratas)
    pub(crate) fn kursor_gambar(&mut self, ctx: &egui::Context) {
        let t = self.dm.t;
        let Some(n) = self.dm.naskah.as_mut() else { return };
        let p = ctx.layer_painter(LayerId::new(Order::Debug, egui::Id::unique("kursor-demo")));
        n.riak.retain(|(_, t0)| t - t0 < 520.0);
        for (q, t0) in &n.riak {
            let u = ((t - t0) / 520.0) as f32;
            let a = (1.0 - u).powf(1.6);
            p.circle_stroke(*q, 6.0 + 20.0 * u, egui::Stroke::new(2.0, Color32::from_rgba_unmultiplied(255, 176, 32, (190.0 * a) as u8)));
            p.circle_filled(*q, 5.0 * (1.0 - u), Color32::from_rgba_unmultiplied(255, 176, 32, (120.0 * a) as u8));
        }
        // panah penunjuk klasik: isi putih, garis tepi gelap, bayangan lembut; mengecil sedikit saat ditekan
        let s = if n.tekan { 0.9 } else { 1.0 };
        let o = n.pos;
        let bentuk: [[f32; 2]; 7] = [[0.0, 0.0], [0.0, 17.0], [4.2, 13.2], [7.2, 19.6], [10.0, 18.4], [7.1, 12.1], [12.4, 12.1]];
        let titik = |d: Vec2| bentuk.iter().map(|b| o + d + Vec2::new(b[0], b[1]) * s).collect::<Vec<_>>();
        p.add(egui::Shape::convex_polygon(titik(Vec2::new(1.4, 1.8)), Color32::from_black_alpha(55), egui::Stroke::NONE));
        p.add(egui::Shape::closed_line(titik(Vec2::ZERO), egui::Stroke::new(1.6, Color32::from_rgb(20, 24, 32))));
        // isi: dua segitiga cembung (badan + ekor) agar tidak tumpah keluar bentuk cekung
        let isi = Color32::WHITE;
        let b = titik(Vec2::ZERO);
        p.add(egui::Shape::convex_polygon(vec![b[0], b[1], b[2], b[5], b[6]], isi, egui::Stroke::NONE));
        p.add(egui::Shape::convex_polygon(vec![b[2], b[3], b[4], b[5]], isi, egui::Stroke::NONE));
        p.add(egui::Shape::closed_line(b, egui::Stroke::new(1.3, Color32::from_rgb(20, 24, 32))));
        ctx.set_cursor_icon(egui::CursorIcon::None);
    }
}
