//! **Demo berkursor + perekam video** (alat pengembang, aktif hanya lewat variabel lingkungan):
//!   PITSTUDIO_NASKAH=jadwal      jalankan naskah demo Pit Schedule (`naskah_jadwal.rs`); =pit: bentuk pit final (`naskah_pit.rs`)
//!                                =pamer1|pamer2|pamer3: tiga video pamer (`naskah_pamer.rs`)
//!   PITSTUDIO_REKAM=video.mp4    rekam: tiap bingkai jam aplikasi maju tepat laju/fps detik, layar dialirkan ke ffmpeg
//!   PITSTUDIO_REKAM_FPS=30       PITSTUDIO_REKAM_LAJU=1.5   (kecepatan putar)
//!   PITSTUDIO_REKAM_CUPLIK=folder  simpan PNG tiap pergantian kartu (pemeriksaan)
//! Naskah memakai masukan asli egui (gerak penunjuk, klik, seret, ketik huruf demi huruf, roda), jadi setiap tombol dan
//! isian benar-benar dipakai. Letak widget dicari dari teksnya lewat pohon AccessKit bawaan egui (tanpa menambal egui).
//! Pola diambil dari `oreworks-rs` (ui_kursor.rs, ui_rekam.rs).

use super::*;
use crate::kursor::{Acak, Lintasan, jalur_seret, jerk, rencana};
use egui::{Event, Key, Modifiers, Pos2, Rect};
use std::collections::VecDeque;
use std::io::Write;
use std::process::{Child, Command, Stdio};
use std::sync::Mutex;

#[derive(Clone, Debug)]
struct Widget {
    r: Rect,
    teks: String,
    isian: bool,
    centang: bool,
}

pub type FnApp = Box<dyn FnOnce(&mut App)>;
type FnPos = Box<dyn Fn(&App) -> Option<Pos2>>;

pub enum Sasaran {
    /// widget berteks persis (lalu berawalan); kemunculan ke-n menurut urutan kiri → kanan, atas → bawah
    Teks(String, usize),
    /// seperti Teks, dibatasi di kanan / kiri x tertentu: (teks, x min, x maks) dalam bagian lebar layar 0..1
    Di(String, f32, f32),
    /// isian angka / pilihan pertama di kanan label yang sebaris
    Isian(String),
    /// isian ke-n di kanan label sebaris; geser x > 0 = sekian px di kiri isian itu (kotak centangnya)
    IsianKe(String, usize, f32),
    /// kotak centang di kiri nama lapisan (panel kiri bawah)
    Lapis(String),
    Hitung(FnPos),
}
pub fn teks(s: &str) -> Sasaran {
    Sasaran::Teks(s.into(), 0)
}

pub enum Op {
    /// (bab, judul, kalimat)
    Kartu(String, String, String),
    Ke(Sasaran),
    Klik(Sasaran),
    /// tekan di titik pertama, seret lewat titik berikutnya (px/s); tombol
    Seret(Vec<Pos2>, f64, egui::PointerButton),
    Ketik(String),
    Tombol(Key),
    /// roda di posisi sekarang: (langkah per takik, jumlah)
    Roda(f32, u32),
    Diam(f64),
    /// kamera bergerak halus ke sasaran selama ms, tanpa menahan langkah berikutnya
    Kamera(Box<dyn FnOnce(&App) -> Kamera>, f64),
    /// tunggu sampai syarat terpenuhi (maks ms)
    Tunggu(Box<dyn Fn(&App) -> bool>, f64),
    /// uji keadaan aplikasi (kasus regresi yang butuh jendela sungguhan): salah = dihitung gagal
    Periksa(&'static str, fn(&App) -> bool),
    /// pit final ditampilkan tergali dari RL pertama ke RL kedua selama ms, tanpa menahan langkah berikutnya
    Gali(f64, f64, f64),
    /// tunggu gerak kamera selesai
    TungguKamera,
    Jalan(FnApp),
    Rakit(Box<dyn FnOnce(&mut App) -> Vec<Op>>),
    /// judul besar di tengah area 3D selama ms
    Judul(String, String, f64),
}

#[derive(Default)]
struct Jalan {
    fase: u8,
    t0: f64,
    lin: Option<Lintasan>,
    p: Pos2,
    i: usize,
    tahan: f64,
}

#[derive(Default)]
pub struct Rekam {
    berkas: Option<String>,
    ff: Option<Child>,
    ukuran: Option<[usize; 2]>,
    /// bingkai yang sudah diminta (jam rekaman); tangkapannya tiba berurutan satu-dua bingkai kemudian
    minta: u64,
    bingkai: u64,
    selesai: bool,
    slot: Arc<Mutex<VecDeque<Arc<egui::ColorImage>>>>,
    cuplik: Option<String>,
    cuplik_no: usize,
    cuplik_pada: Vec<(u64, String)>,
}

pub struct Naskah {
    ops: VecDeque<Op>,
    jl: Option<Jalan>,
    acak: Acak,
    pub pos: Pos2,
    tekan: bool,
    keluar: Vec<Event>,
    riak: Vec<(Pos2, f64)>,
    w: Vec<Widget>,
    kartu: Option<(String, String, String, f64)>,
    kartu_lalu: Option<(String, String, String, f64)>,
    judul: Option<(String, String, f64, f64)>,
    kam: Option<(Kamera, Kamera, f64, f64)>,
    /// jam naskah (ms, jam aplikasi)
    t: f64,
    pub gagal: Vec<String>,
    akhir: Option<f64>,
    rekam: Rekam,
    fps: f64,
    pub laju: f64,
    /// diputar di jendela pengguna (Bantuan → Demo langsung), bukan direkam; Esc = berhenti
    pub langsung: bool,
    /// hanya menyiapkan keadaan awal video (tanpa kursor & kartu buatan), lalu aplikasi dilepas ke pengguna
    pub lepas: bool,
    berhenti: bool,
    /// keadaan panel / gulir pengguna, dipasang lagi saat demo selesai
    pub ingat: Option<egui::util::IdTypeMap>,
    dbg: bool,
    maks_ms: f64,
    lebar: f32,
    tinggi: f32,
    /// lama tampil minimum satu kartu (ms video, sesudah percepatan)
    pub kartu_min: f64,
    gali: Option<(f64, f64, f64, f64)>,
    hud: Option<(String, f64)>,
    kam_lalu: Option<Kamera>,
}

fn env_f(k: &str, d: f64) -> f64 {
    std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d)
}

impl Naskah {
    pub fn baru(ops: Vec<Op>) -> Naskah {
        Naskah {
            ops: ops.into(),
            jl: None,
            acak: Acak::baru(0x5eed_0107),
            pos: Pos2::new(760.0, 640.0),
            tekan: false,
            keluar: Vec::new(),
            riak: Vec::new(),
            w: Vec::new(),
            kartu: None,
            kartu_lalu: None,
            judul: None,
            kam: None,
            t: 0.0,
            gagal: Vec::new(),
            akhir: None,
            rekam: Rekam { berkas: std::env::var("PITSTUDIO_REKAM").ok().filter(|s| !s.is_empty()), cuplik: std::env::var("PITSTUDIO_REKAM_CUPLIK").ok(), ..Default::default() },
            fps: env_f("PITSTUDIO_REKAM_FPS", 30.0),
            laju: env_f("PITSTUDIO_REKAM_LAJU", 1.5),
            langsung: false,
            lepas: false,
            berhenti: false,
            ingat: None,
            dbg: std::env::var_os("PITSTUDIO_NASKAH_DBG").is_some(),
            maks_ms: env_f("PITSTUDIO_NASKAH_MAKS", 1e12),
            lebar: 1600.0,
            tinggi: 900.0,
            kartu_min: 13_500.0,
            gali: None,
            hud: None,
            kam_lalu: None,
        }
    }

    /// widget tampak dari pohon AccessKit bingkai lalu
    pub fn terima_pohon(&mut self, o: &egui::FullOutput) {
        let Some(u) = &o.platform_output.accesskit_update else { return };
        self.w = u
            .nodes
            .iter()
            .filter_map(|(_, n)| {
                let b = n.bounds()?;
                let r = Rect::from_min_max(Pos2::new(b.x0 as f32, b.y0 as f32), Pos2::new(b.x1 as f32, b.y1 as f32));
                let s = n.label().or(n.value()).unwrap_or_default().replace('\u{2009}', "").trim().to_string();
                let rl = format!("{:?}", n.role());
                let isian = matches!(rl.as_str(), "SpinButton" | "ComboBox" | "TextInput");
                (r.is_positive() && (isian || !s.is_empty())).then_some(Widget { r, teks: s, isian, centang: rl == "CheckBox" })
            })
            .collect();
        self.w.sort_by(|a, b| a.r.top().total_cmp(&b.r.top()).then(a.r.left().total_cmp(&b.r.left())));
    }

    fn cari(&self, s: &str) -> Vec<&Widget> {
        let s = t_dyn(s).trim();
        let v: Vec<&Widget> = self.w.iter().filter(|w| w.teks == s).collect();
        if !v.is_empty() { v } else { self.w.iter().filter(|w| w.teks.starts_with(s)).collect() }
    }

    fn posisi(&mut self, app: &App, s: &Sasaran) -> Option<(Pos2, f64)> {
        let r = match s {
            Sasaran::Hitung(f) => return f(app).map(|p| (p, 14.0)),
            Sasaran::Teks(x, n) => self.cari(x).get(*n).map(|w| (w.r, w.centang))?,
            Sasaran::Di(x, a, b) => {
                let l = self.lebar;
                let di = |w: &&Widget| w.r.center().x >= a * l && w.r.center().x <= b * l;
                // teks persis di luar wilayah tidak boleh menutupi yang berawalan sama di dalamnya
                let (v, s) = (self.cari(x), t_dyn(x).trim());
                v.iter().copied().find(di).or_else(|| self.w.iter().filter(di).find(|w| w.teks.starts_with(s))).map(|w| (w.r, w.centang))?
            }
            Sasaran::Lapis(x) => {
                let r = self.cari(x).iter().filter(|w| w.r.center().x < 0.2 * self.lebar).last()?.r;
                return Some((Pos2::new(r.left() - 33.0, r.center().y), 14.0));
            }
            Sasaran::Isian(x) | Sasaran::IsianKe(x, ..) => {
                let l = self.cari(x).first()?.r;
                let y = l.center().y;
                let mut v: Vec<Rect> = self.w.iter().filter(|w| w.isian && (w.r.center().y - y).abs() < 14.0 && w.r.left() > l.right() - 4.0).map(|w| w.r).collect();
                v.sort_by(|a, b| a.left().total_cmp(&b.left()));
                // baris terlipat di jendela sempit: isiannya pindah ke awal baris berikutnya
                if v.is_empty() {
                    v.extend(self.w.iter().filter(|w| w.isian && (14.0..34.0).contains(&(w.r.center().y - y))).map(|w| w.r).min_by(|a, b| a.left().total_cmp(&b.left())));
                }
                match s {
                    Sasaran::IsianKe(_, n, dx) if *dx > 0.0 => return v.get(*n).map(|r| (Pos2::new(r.left() - dx, r.center().y), 14.0)),
                    Sasaran::IsianKe(_, n, _) => (*v.get(*n)?, false),
                    _ => (*v.first()?, false),
                }
            }
        };
        let (r, centang) = r;
        let c = if centang {
            Pos2::new(r.left() + 8.0, r.center().y)
        } else {
            let dx = self.acak.antara(-0.12, 0.12) as f32 * r.width().min(120.0);
            let dy = self.acak.antara(-0.1, 0.1) as f32 * r.height();
            r.center() + Vec2::new(dx, dy)
        };
        Some((c, r.width().min(r.height()) as f64))
    }

    /// titik `p` di panel kanan tersembunyi di luar bagian yang terlihat → (tempat memutar roda, langkah roda).
    /// Panel Pit Schedule berakhir di atas lini waktu; panel Properti sampai bilah status.
    fn gulir_ke(&self, app: &App, p: Pos2, sela: f32) -> Option<(Pos2, f32)> {
        let r = app.rect_3d;
        let properti = self.lebar - 300.0;
        let jadwal = app.ps_buka && p.x < properti;
        let (x, bawah) = if jadwal { (r.right() + 150.0, r.bottom()) } else { (properti.max(r.right()) + 150.0, self.tinggi - 24.0) };
        let d = if p.x <= r.right() {
            return None;
        } else if p.y > bawah - sela {
            -60.0
        } else if jadwal && p.y < r.top() {
            60.0
        } else {
            return None;
        };
        Some((Pos2::new(x, r.center().y), d))
    }

    fn pindah(&mut self, p: Pos2) {
        if (p - self.pos).length() > 0.01 {
            self.pos = p;
            self.keluar.push(Event::PointerMoved(p));
        }
    }
    fn tombol(&mut self, b: egui::PointerButton, d: bool) {
        self.tekan = d;
        self.keluar.push(Event::PointerButton { pos: self.pos, button: b, pressed: d, modifiers: Modifiers::NONE });
        if d {
            self.riak.push((self.pos, self.t));
        }
    }

    /// sebelum bingkai: jam tetap (saat merekam), tulis tangkapan, ganti masukan asli dengan masukan naskah
    pub fn masukan(&mut self, raw: &mut egui::RawInput) {
        let q = &mut self.rekam;
        if q.berkas.is_some() {
            let tiba: Vec<_> = q.slot.lock().map(|mut g| g.drain(..).collect()).unwrap_or_default();
            for img in &tiba {
                q.tulis(img, self.fps);
            }
            let dt = self.laju / self.fps;
            raw.time = Some(q.minta as f64 * dt);
            raw.predicted_dt = dt as f32;
        }
        raw.focused = true;
        if self.langsung {
            self.berhenti |= raw.events.iter().any(|e| matches!(e, Event::Key { key: Key::Escape, pressed: true, .. }));
            raw.dropped_files.clear();
            raw.events.retain(|e| !matches!(e, Event::Key { .. } | Event::Text(_) | Event::Paste(_) | Event::Copy | Event::Cut | Event::Ime(_) | Event::Zoom(_)));
        }
        raw.events.retain(|e| {
            !matches!(e, Event::PointerMoved(_) | Event::PointerButton { .. } | Event::MouseWheel { .. } | Event::PointerGone | Event::MouseMoved(_) | Event::Touch { .. } | Event::WindowFocused(_))
        });
        raw.events.append(&mut self.keluar);
    }

    fn gagal_catat(&mut self, s: String) {
        eprintln!("NASKAH GAGAL: {s} · {:?}", self.kartu.as_ref().map(|k| &k.1));
        self.gagal.push(s);
    }

    /// jalankan satu op satu bingkai; (selesai, op untuk App)
    fn jalankan(&mut self, app: &App, op: &Op, jl: &mut Jalan) -> bool {
        let t = self.t;
        let dt = t - jl.t0;
        match op {
            Op::Diam(ms) => dt >= *ms * JEDA,
            Op::Tunggu(f, m) => f(app) || dt >= *m,
            Op::Periksa(nm, f) => {
                if !f(app) {
                    self.gagal_catat(format!("periksa: {nm}"));
                }
                true
            }
            Op::TungguKamera => self.kam.is_none(),
            Op::Judul(a, b, ms) => {
                if jl.fase == 0 {
                    jl.fase = 1;
                    self.judul = Some((a.clone(), b.clone(), t, *ms));
                }
                dt >= *ms
            }
            Op::Ke(s) | Op::Klik(s) => {
                match jl.fase {
                    // tunggu letak widget tenang (dua bingkai sama) lalu berangkat
                    // tombol di panel kanan yang tergulir keluar layar: kursor ke panel, roda diputar sampai tombolnya terlihat
                    10 => {
                        let l = jl.lin.as_ref().expect("lintasan");
                        if dt >= l.lama() {
                            self.pindah(jl.p);
                            jl.fase = 11;
                            jl.t0 = t;
                            jl.i = 0;
                        } else {
                            let p = l.at(dt);
                            self.pindah(Pos2::new(p[0] as f32, p[1] as f32));
                        }
                    }
                    11 if dt >= 60.0 => {
                        jl.t0 = t;
                        jl.i += 1;
                        match self.posisi(app, s).map(|q| (q.0, self.gulir_ke(app, q.0, 24.0))) {
                            Some((_, Some((_, d)))) if jl.i < 120 => self.keluar.push(roda(d)),
                            _ => {
                                jl.fase = 0;
                                // cukup sekali: bila tetap di luar, klik apa adanya
                                (jl.i, jl.tahan) = (0, -1.0);
                            }
                        }
                    }
                    0 => match self.posisi(app, s) {
                        Some((p, _)) if jl.tahan >= 0.0 && !matches!(s, Sasaran::Hitung(_)) && self.gulir_ke(app, p, 14.0).is_some() => {
                            jl.p = self.gulir_ke(app, p, 14.0).expect("arah gulir").0;
                            jl.lin = Some(rencana([self.pos.x as f64, self.pos.y as f64], [jl.p.x as f64, jl.p.y as f64], 20.0, &mut self.acak));
                            jl.fase = 10;
                            jl.t0 = t;
                        }
                        Some((p, w)) => {
                            let seb = std::mem::replace(&mut jl.p, p);
                            jl.i += 1;
                            if jl.i >= 2 && (seb - p).length() < 40.0 {
                                jl.lin = Some(rencana([self.pos.x as f64, self.pos.y as f64], [p.x as f64, p.y as f64], w, &mut self.acak));
                                jl.fase = 1;
                                jl.t0 = t;
                            }
                        }
                        None if dt > 4000.0 => {
                            let nm = match s {
                                Sasaran::Teks(x, _) | Sasaran::Di(x, ..) | Sasaran::Isian(x) | Sasaran::IsianKe(x, ..) | Sasaran::Lapis(x) => x.clone(),
                                _ => "posisi".into(),
                            };
                            self.gagal_catat(format!("\"{nm}\" tidak ditemukan"));
                            return true;
                        }
                        None => {}
                    },
                    1 => {
                        let l = jl.lin.as_ref().expect("lintasan");
                        if dt >= l.lama() {
                            self.pindah(jl.p);
                            if matches!(op, Op::Ke(_)) {
                                return true;
                            }
                            jl.fase = 2;
                            jl.t0 = t;
                            jl.tahan = self.acak.antara(110.0, 190.0);
                        } else {
                            let p = l.at(dt);
                            self.pindah(Pos2::new(p[0] as f32, p[1] as f32));
                        }
                    }
                    2 if dt >= jl.tahan => {
                        self.tombol(egui::PointerButton::Primary, true);
                        jl.fase = 3;
                        jl.t0 = t;
                        jl.tahan = self.acak.antara(80.0, 120.0);
                    }
                    3 if dt >= jl.tahan => {
                        self.tombol(egui::PointerButton::Primary, false);
                        jl.fase = 4;
                        jl.t0 = t;
                        jl.tahan = self.acak.antara(180.0, 300.0);
                    }
                    4 => return dt >= jl.tahan,
                    _ => {}
                }
                false
            }
            Op::Seret(l, v, b) => {
                match jl.fase {
                    0 => {
                        jl.lin = Some(rencana([self.pos.x as f64, self.pos.y as f64], [l[0].x as f64, l[0].y as f64], 20.0, &mut self.acak));
                        jl.fase = 1;
                        jl.t0 = t;
                    }
                    1 | 3 => {
                        let lin = jl.lin.as_ref().expect("lintasan");
                        if dt >= lin.lama() {
                            let p = if jl.fase == 1 { l[0] } else { *l.last().expect("titik") };
                            self.pindah(p);
                            jl.fase += 1;
                            jl.t0 = t;
                        } else {
                            let p = lin.at(dt);
                            self.pindah(Pos2::new(p[0] as f32, p[1] as f32));
                        }
                    }
                    2 if dt >= 110.0 => {
                        self.tombol(*b, true);
                        let p: Vec<[f64; 2]> = l.iter().map(|q| [q.x as f64, q.y as f64]).collect();
                        jl.lin = Some(jalur_seret(&p, *v));
                        jl.fase = 3;
                        jl.t0 = t;
                    }
                    4 if dt >= 90.0 => {
                        self.tombol(*b, false);
                        jl.fase = 5;
                        jl.t0 = t;
                    }
                    5 => return dt >= 160.0,
                    _ => {}
                }
                false
            }
            Op::Ketik(s) => {
                let c: Vec<char> = s.chars().collect();
                if jl.fase == 0 {
                    jl.fase = 1;
                    jl.t0 = t;
                    jl.tahan = 420.0;
                    return false;
                }
                if jl.i < c.len() {
                    if dt >= jl.tahan {
                        self.keluar.push(Event::Text(c[jl.i].to_string()));
                        jl.i += 1;
                        jl.t0 = t;
                        jl.tahan = self.acak.antara(230.0, 360.0);
                    }
                    return false;
                }
                dt >= 420.0
            }
            Op::Tombol(k) => {
                let e = |d| Event::Key { key: *k, physical_key: None, pressed: d, repeat: false, modifiers: Modifiers::NONE };
                match jl.fase {
                    0 => {
                        self.keluar.push(e(true));
                        jl.fase = 1;
                    }
                    1 if dt >= 80.0 => {
                        self.keluar.push(e(false));
                        jl.fase = 2;
                    }
                    2 => return dt >= 320.0,
                    _ => {}
                }
                false
            }
            Op::Roda(d, n) => {
                let k = ((dt / 60.0) as u32).min(*n);
                while (jl.i as u32) < k {
                    self.keluar.push(roda(*d));
                    jl.i += 1;
                }
                jl.i as u32 >= *n && dt >= 60.0 * *n as f64 + 300.0
            }
            // kartu sebelumnya harus sempat terbaca dulu
            Op::Kartu(..) => self.kartu.as_ref().is_none_or(|k| t - k.3 >= self.kartu_min * self.laju),
            Op::Kamera(..) | Op::Gali(..) | Op::Jalan(_) | Op::Rakit(_) => true,
        }
    }
}

fn roda(d: f32) -> Event {
    Event::MouseWheel { unit: egui::MouseWheelUnit::Point, delta: Vec2::new(0.0, d), phase: egui::TouchPhase::Move, modifiers: Modifiers::NONE, source: egui::MouseWheelSource::Wheel }
}

/// terjemahan teks naskah (kunci Indonesia) ke bahasa antarmuka
fn t_dyn(s: &str) -> &str {
    i18n::t_opsi(s).unwrap_or(s)
}

/// pengali jeda antar-aksi; penonton perlu waktu melihat akibat tiap klik
const JEDA: f64 = 2.0;

impl Rekam {
    fn tulis(&mut self, img: &egui::ColorImage, fps: f64) {
        let [w, h] = img.resolution();
        if self.ff.is_none() {
            let f = self.berkas.clone().unwrap_or_default();
            let c = Command::new("ffmpeg")
                .args(["-loglevel", "error", "-y", "-f", "rawvideo", "-pix_fmt", "rgba", "-s", &format!("{w}x{h}"), "-r", &format!("{fps}"), "-i", "-"])
                .args(["-c:v", "libx264", "-preset", "veryfast", "-crf", "14", "-pix_fmt", "yuv420p", &f])
                .stdin(Stdio::piped())
                .spawn();
            match c {
                Ok(c) => {
                    self.ff = Some(c);
                    self.ukuran = Some([w, h]);
                }
                Err(e) => {
                    eprintln!("ffmpeg tidak dapat dijalankan: {e}");
                    self.selesai = true;
                    return;
                }
            }
        }
        if self.ukuran == Some([w, h])
            && let Some(i) = self.ff.as_mut().and_then(|c| c.stdin.as_mut())
            && i.write_all(img.as_raw()).is_err()
        {
            eprintln!("ffmpeg berhenti menerima bingkai");
            self.selesai = true;
        }
        if let Some(d) = self.cuplik.clone() {
            let b = self.bingkai;
            for (_, nm) in self.cuplik_pada.extract_if(.., |q| q.0 <= b) {
                if let Ok(f) = std::fs::File::create(format!("{d}/{nm}.png")) {
                    let mut e = png::Encoder::new(std::io::BufWriter::new(f), w as u32, h as u32);
                    e.set_color(png::ColorType::Rgba);
                    e.set_depth(png::BitDepth::Eight);
                    e.set_compression(png::Compression::Fast);
                    let _ = e.write_header().and_then(|mut z| z.write_image_data(img.as_raw()));
                }
            }
        }
        self.bingkai += 1;
    }
}

impl App {
    /// satu bingkai naskah: maju, gambar kartu, kursor, dan minta tangkapan
    pub(super) fn tick_naskah(&mut self, ctx: &egui::Context) {
        let Some(mut n) = self.naskah.take() else { return };
        ctx.enable_accesskit();
        ctx.request_repaint();
        if n.rekam.berkas.is_some() {
            // persiapan sebelum kartu / judul pertama tidak direkam; menunggu hitungan mesin: hanya 1,5 dtk pertama direkam
            // pemutaran lini masa memakai jam rekaman: jangan ditahan
            let tahan = match n.ops.front() {
                Some(Op::Tunggu(f, _)) if !self.putar && !f(self) => (n.kartu.is_none() && n.judul.is_none()) || n.jl.as_ref().is_some_and(|j| n.t - j.t0 > 1500.0 * n.laju),
                _ => false,
            };
            if tahan {
                std::thread::sleep(std::time::Duration::from_millis(30));
                n.gambar(ctx, self.rect_3d);
                self.naskah = Some(n);
                return;
            }
            n.rekam.minta += 1;
            let slot = n.rekam.slot.clone();
            ctx.request_screenshot(move |img| {
                if let Ok(mut g) = slot.lock() {
                    g.push_back(img);
                }
            });
        }
        n.t = ctx.input(|i| i.time) * 1000.0;
        n.lebar = ctx.content_rect().width();
        n.tinggi = ctx.content_rect().height();
        // lompatan kamera dari aplikasi (mis. "Lihat di 3D") dijadikan gerak halus
        if let (Some(l), None) = (n.kam_lalu, n.kam) {
            let q = self.kam;
            if (q.yaw - l.yaw).abs() > 0.25 || (q.pitch - l.pitch).abs() > 0.25 || (q.jarak / l.jarak).ln().abs() > 0.3 {
                let p2 = std::f32::consts::TAU;
                let yaw = l.yaw + (q.yaw - l.yaw + p2 / 2.0).rem_euclid(p2) - p2 / 2.0;
                n.kam = Some((l, Kamera { yaw, ..q }, n.t, 1500.0));
            }
        }
        if let Some((a, b, t0, ms)) = n.kam {
            let u = ((n.t - t0) / ms).clamp(0.0, 1.0);
            let e = jerk(u) as f32;
            self.kam = Kamera { yaw: a.yaw + (b.yaw - a.yaw) * e, pitch: a.pitch + (b.pitch - a.pitch) * e, jarak: a.jarak * (b.jarak / a.jarak).powf(e), target: a.target.lerp(b.target, e) };
            if u >= 1.0 {
                n.kam = None;
            }
        }
        n.kam_lalu = Some(self.kam);
        if let Some((a, b, t0, ms)) = n.gali {
            let u = ((n.t - t0) / ms).clamp(0.0, 1.0);
            let rl = a + (b - a) * u;
            (self.pf.sampai, self.kotor) = (Some(rl), true);
            if let Some(h) = &self.pf.hasil {
                n.hud = Some((format!("{}     {}", tr!("Galian RL {}", angka(rl, 0)), tr!("{} juta m³", angka(h.galian_sampai(rl) / 1e6, 1))), n.t));
            }
            if u >= 1.0 {
                n.gali = None;
            }
        }
        while let Some(op) = n.ops.pop_front() {
            let mut jl = n.jl.take().unwrap_or(Jalan { t0: n.t, ..Default::default() });
            if !n.jalankan(self, &op, &mut jl) {
                n.ops.push_front(op);
                n.jl = Some(jl);
                break;
            }
            match op {
                Op::Kartu(a, b, c) => {
                    if n.dbg {
                        eprintln!("[{:7.1} s video] {a} · {b}", n.t / 1000.0 / n.laju);
                    }
                    n.kartu_lalu = n.kartu.take();
                    if let Some(k) = &mut n.kartu_lalu {
                        k.3 = n.t;
                    }
                    n.rekam.cuplik_no += 1;
                    let (no, f) = (n.rekam.cuplik_no, n.rekam.minta);
                    let d = (n.fps / n.laju) as u64;
                    n.rekam.cuplik_pada.push((f + d * 2, format!("{no:02}a")));
                    n.rekam.cuplik_pada.push((f + d * 6, format!("{no:02}b")));
                    n.kartu = Some((a, b, c, n.t));
                }
                Op::Kamera(f, ms) => {
                    let mut b = f(self);
                    // yaw lewat jalur terpendek
                    let p2 = std::f32::consts::TAU;
                    b.yaw = self.kam.yaw + (b.yaw - self.kam.yaw + p2 / 2.0).rem_euclid(p2) - p2 / 2.0;
                    n.kam = Some((self.kam, b, n.t, ms));
                }
                Op::Gali(a, b, ms) => n.gali = Some((a, b, n.t, ms)),
                Op::Jalan(f) => f(self),
                Op::Rakit(f) => {
                    for o in f(self).into_iter().rev() {
                        n.ops.push_front(o);
                    }
                }
                _ => {}
            }
        }
        if n.lepas {
            if !n.ops.is_empty() {
                self.naskah = Some(n);
            }
            return;
        }
        n.gambar(ctx, self.rect_3d);
        if (n.ops.is_empty() || n.t > n.maks_ms) && n.akhir.is_none() {
            n.akhir = Some(n.t);
        }
        if n.langsung && (n.berhenti || n.akhir.is_some_and(|a| n.t > a + 900.0)) {
            if n.dbg {
                eprintln!("demo langsung selesai: {} gagal", n.gagal.len());
            }
            if let Some(d) = n.ingat.take() {
                ctx.data_mut(|q| *q = d);
            }
            self.tutup_demo();
            return;
        }
        if n.akhir.is_some_and(|a| n.t > a + 900.0) || n.rekam.selesai {
            if let Some(mut c) = n.rekam.ff.take() {
                drop(c.stdin.take());
                let _ = c.wait();
            }
            eprintln!("naskah selesai: {} bingkai · {} gagal", n.rekam.bingkai, n.gagal.len());
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }
        self.naskah = Some(n);
    }
}

impl Naskah {
    fn gambar(&mut self, ctx: &egui::Context, r3: Rect) {
        let t = self.t;
        let lerp = |t0: f64, ms: f64| jerk(((t - t0) / ms).clamp(0.0, 1.0)) as f32;
        // kartu keterangan tembus pandang di ruang kosong panel kiri (Project Tree) → area 3D tidak tertutup
        let dasar = self.cari(&t_dyn("Lapisan").to_uppercase()).first().map_or(ctx.content_rect().bottom() - 180.0, |w| w.r.top() - 14.0);
        // layar pendek: kartu menimpa daftar Project Tree, jadi dasarnya dibuat pekat supaya terbaca
        let [pr, pg, pb, _] = panel().to_array();
        let isi = if self.tinggi < 900.0 { Color32::from_rgb(pr, pg, pb) } else { Color32::from_rgba_unmultiplied(120, 150, 190, 22) };
        let kartu = |k: &(String, String, String, f64), a: f32, id: &str| {
            if a <= 0.01 {
                return;
            }
            let w = r3.left() - 24.0;
            egui::Area::new(egui::Id::unique(id)).order(egui::Order::Foreground).interactable(false).pivot(egui::Align2::LEFT_BOTTOM).fixed_pos(Pos2::new(12.0, dasar - 8.0 + 6.0 * (1.0 - a))).show(ctx, |ui| {
                ui.set_opacity(a);
                Frame::new()
                    .fill(isi)
                    .stroke(Stroke::new(1.0, Color32::from_rgba_unmultiplied(150, 180, 220, 46)))
                    .corner_radius(8)
                    .inner_margin(Margin::same(10))
                    .show(ui, |ui| {
                        ui.set_width(w - 20.0);
                        ui.spacing_mut().item_spacing.y = 4.0;
                        ui.label(RichText::new(&k.0).size(10.5).color(redup()));
                        ui.label(tebal(&k.1).size(14.5).color(pri()));
                        ui.label(RichText::new(&k.2).size(12.8).color(tx().gamma_multiply(0.92)));
                        if self.langsung {
                            ui.label(RichText::new(i18n::t("Esc = tutup demo")).size(10.5).color(redup()));
                        }
                    });
            });
        };
        if let Some(k) = &self.kartu_lalu {
            kartu(k, 1.0 - lerp(k.3, 260.0), "naskah_kartu_lalu");
        }
        if let Some(k) = &self.kartu {
            kartu(k, lerp(k.3 + 240.0, 420.0), "naskah_kartu");
        }
        let p = ctx.layer_painter(egui::LayerId::new(egui::Order::Debug, egui::Id::new("naskah_kursor")));
        if let Some((a, b, t0, ms)) = &self.judul {
            let al = lerp(*t0 + 300.0, 700.0) * (1.0 - lerp(t0 + ms - 800.0, 700.0));
            if al > 0.01 {
                let c = Pos2::new(r3.center().x, r3.top() + r3.height() * 0.2);
                let warna = |v: f32| Color32::from_white_alpha((v * al) as u8);
                p.text(c, egui::Align2::CENTER_CENTER, a, egui::FontId::new(40.0, egui::FontFamily::Name(TEBAL.into())), warna(240.0));
                p.text(c + Vec2::new(0.0, 38.0), egui::Align2::CENTER_CENTER, b, egui::FontId::proportional(18.0), warna(190.0));
            }
        }
        // data dimuat dan pit dihitung sebelum kartu pertama
        if self.langsung && self.kartu.is_none() && self.judul.is_none() {
            p.text(r3.center(), egui::Align2::CENTER_CENTER, i18n::t("Menyiapkan demo… (Esc = batal)"), egui::FontId::proportional(18.0), Color32::from_white_alpha(200));
        }
        // angka galian berjalan: kecil dan tembus pandang di bawah area 3D
        if let Some((s, t0)) = &self.hud {
            let al = 1.0 - lerp(t0 + 1500.0, 800.0);
            if al > 0.01 {
                let g = p.layout_no_wrap(s.clone(), egui::FontId::proportional(14.0), Color32::from_white_alpha((215.0 * al) as u8));
                let r = Rect::from_center_size(Pos2::new(r3.center().x, r3.bottom() - 34.0), g.size() + Vec2::new(24.0, 10.0));
                p.rect_filled(r, 6.0, Color32::from_black_alpha((70.0 * al) as u8));
                p.galley(r.min + Vec2::new(12.0, 5.0), g, Color32::WHITE);
            }
        }
        // kursor + riak klik
        self.riak.retain(|(_, t0)| t - t0 < 620.0);
        for (q, t0) in &self.riak {
            let u = ((t - t0) / 620.0) as f32;
            let a = (1.0 - u).powf(1.6);
            p.circle_stroke(*q, 6.0 + 20.0 * u, Stroke::new(2.0, Color32::from_rgba_unmultiplied(255, 176, 32, (190.0 * a) as u8)));
        }
        let s = if self.tekan { 1.05 } else { 1.2 };
        let o = self.pos;
        let b: Vec<Pos2> = [[0.0, 0.0], [0.0, 17.0], [4.2, 13.2], [7.2, 19.6], [10.0, 18.4], [7.1, 12.1], [12.4, 12.1]].iter().map(|b: &[f32; 2]| o + Vec2::new(b[0], b[1]) * s).collect();
        let isi = |v: Vec<Pos2>, c| egui::Shape::convex_polygon(v, c, Stroke::NONE);
        let by = |v: &[usize]| v.iter().map(|&i| b[i] + Vec2::new(1.5, 2.0)).collect::<Vec<_>>();
        p.add(isi(by(&[0, 1, 2, 5, 6]), Color32::from_black_alpha(60)));
        p.add(isi(vec![b[0], b[1], b[2], b[5], b[6]], Color32::WHITE));
        p.add(isi(vec![b[2], b[3], b[4], b[5]], Color32::WHITE));
        p.add(egui::Shape::closed_line(b, Stroke::new(1.3, Color32::from_rgb(20, 24, 32))));
        ctx.set_cursor_icon(egui::CursorIcon::None);
        if self.langsung {
            return;
        }
        // buka / tutup dengan pudar dari hitam
        let g = (1.0 - lerp(0.0, 900.0)).max(self.akhir.map_or(0.0, |a| lerp(a, 800.0)));
        if g > 0.0 {
            p.rect_filled(ctx.content_rect(), 0.0, Color32::from_black_alpha((255.0 * g) as u8));
        }
    }
}
