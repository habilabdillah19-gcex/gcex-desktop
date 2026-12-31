//! Tab **Studio Pemetaan** (HTML 0.34.0, F8): meja gambar 2D tampak atas (plan) atau muka dinding (penampang tegak
//! sejajar garis dinding). Alat V 1–8 M W: pilih / ubah, vein, channel, kontak, struktur, poligon, grab, strike/dip,
//! observasi, ukur, garis dinding. Latar: kontur topografi, ortofoto, string pit, pick-up, lubang bor, fitur, strike/dip.
//! RL titik dari topografi / pick-up terdekat / RL tetap, filter RL (PgUp / PgDn), snap, ortho, urungkan sendiri,
//! daftar fitur + atribut di kanan, Intip 3D (Tab). Datanya tetap `pemetaan.F` dan titik struktur.

use crate::ui_pemetaan::c32;
use crate::{tema, App, Kunci, TabVp};
use eframe::egui::{self, Color32, Pos2, Rect, RichText, Stroke};
use oreworks::pemetaan as fm;
use oreworks::struktur::Stp;
use oreworks::studio_peta::{self as sp, Dinding, Pandang};
use serde_json::{json, Value as J};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

const AKSEN: Color32 = Color32::from_rgb(0x17, 0x80, 0x6b);
const EMAS: Color32 = Color32::from_rgb(0xb5, 0x89, 0x3e);

/// alat: (kunci, label, tombol, petunjuk)
pub const ALAT: [(&str, &str, &str, egui::Key); 12] = [
    ("sel", "Pilih", "V", egui::Key::V),
    ("vein", "Vein", "1", egui::Key::Num1),
    ("ch", "Channel", "2", egui::Key::Num2),
    ("kon", "Kontak", "3", egui::Key::Num3),
    ("sl", "Struktur", "4", egui::Key::Num4),
    ("pol", "Poligon", "5", egui::Key::Num5),
    ("grab", "Grab", "6", egui::Key::Num6),
    ("sd", "Strike/dip", "7", egui::Key::Num7),
    ("obs", "Observasi", "8", egui::Key::Num8),
    ("ukur", "Ukur", "M", egui::Key::M),
    ("wl", "Dinding", "W", egui::Key::W),
    ("", "", "", egui::Key::F35),
];

fn is_dig(t: &str) -> bool {
    matches!(t, "vein" | "ch" | "kon" | "sl" | "pol" | "grab" | "obs")
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Sel {
    F(usize),
    S(usize),
}

#[derive(Clone)]
pub struct Snap {
    f: J,
    id: J,
    s: Vec<Stp>,
    sid: u64,
}

pub struct Lapis {
    pub kontur: bool,
    pub orto: bool,
    pub pit: bool,
    pub pick: bool,
    pub bor: bool,
    pub fit: bool,
    pub stp: bool,
    pub samar: bool,
}

struct Seret {
    asal: Pos2,
    v0: Pandang,
    vtx: Option<usize>,
    pts: Vec<[f64; 3]>,
    sd: Option<[f64; 3]>,
    gerak: bool,
    snap: Option<Snap>,
}

/// kontur satu permukaan (garis + RL) dan interval
pub struct KonturSp {
    d: f64,
    l: Vec<(f64, Vec<[f64; 2]>, [f64; 4])>,
}

pub struct StateSp {
    pub v_plan: Option<Pandang>,
    pub v_wall: Option<Pandang>,
    pub dinding: bool,
    pub wall: Option<Dinding>,
    pub wpend: Option<[f64; 3]>,
    pub alat: &'static str,
    pub cur: Vec<[f64; 3]>,
    pub meas: Vec<[f64; 3]>,
    pub sel: Option<Sel>,
    /// 0 topografi, 1 pick-up, 2 RL tetap
    pub zsrc: u8,
    pub rl_tetap: String,
    pub rl_on: bool,
    pub rl: f64,
    pub rl_t: f64,
    pub rl_step: f64,
    pub snap: bool,
    pub ortho: bool,
    pub grid: bool,
    pub lay: Lapis,
    pub latar: bool,
    undo: Vec<Snap>,
    redo: Vec<Snap>,
    pub dip: String,
    pub sdj: String,
    pub stk: String,
    pub q: String,
    pub di_layar: bool,
    pub tutup: HashSet<String>,
    pub layer: String,
    pub wt: String,
    pub pesan: String,
    pub gelap: bool,
    seret: Option<Seret>,
    klik_akhir: Option<(f64, Pos2)>,
    kontur: HashMap<(usize, usize), Arc<KonturSp>>,
    orto_tex: HashMap<(usize, usize), Option<egui::TextureHandle>>,
    pub hov: Option<([f64; 3], String)>,
    pub besar3: bool,
    pub pip_min: bool,
    pub at_sel: Option<Sel>,
    pub at: HashMap<String, String>,
    pub rect_cv: Rect,
}

impl Default for StateSp {
    fn default() -> Self {
        StateSp {
            v_plan: None,
            v_wall: None,
            dinding: false,
            wall: None,
            wpend: None,
            alat: "vein",
            cur: Vec::new(),
            meas: Vec::new(),
            sel: None,
            zsrc: 0,
            rl_tetap: String::new(),
            rl_on: false,
            rl: f64::NAN,
            rl_t: 5.0,
            rl_step: 5.0,
            snap: true,
            ortho: false,
            grid: true,
            lay: Lapis { kontur: true, orto: true, pit: true, pick: true, bor: true, fit: true, stp: true, samar: true },
            latar: false,
            undo: Vec::new(),
            redo: Vec::new(),
            dip: "60".into(),
            sdj: "Vein".into(),
            stk: String::new(),
            q: String::new(),
            di_layar: false,
            tutup: HashSet::new(),
            layer: String::new(),
            wt: "5".into(),
            pesan: String::new(),
            gelap: tema::p().gelap_mode(),
            seret: None,
            klik_akhir: None,
            kontur: HashMap::new(),
            orto_tex: HashMap::new(),
            hov: None,
            besar3: false,
            pip_min: false,
            at_sel: None,
            at: HashMap::new(),
            rect_cv: Rect::NOTHING,
        }
    }
}

impl StateSp {
    /// project baru: buang cache & riwayat
    pub fn kosongkan(&mut self) {
        let simpan = (self.gelap, self.snap, self.grid, self.zsrc, std::mem::replace(&mut self.dip, String::new()), std::mem::take(&mut self.sdj));
        *self = StateSp::default();
        (self.gelap, self.snap, self.grid, self.zsrc, self.dip, self.sdj) = simpan;
    }
    fn v(&self) -> Option<Pandang> {
        if self.dinding { self.v_wall } else { self.v_plan }
    }
    fn v_mut(&mut self) -> &mut Option<Pandang> {
        if self.dinding { &mut self.v_wall } else { &mut self.v_plan }
    }
    fn wall(&self) -> Option<&Dinding> {
        if self.dinding { self.wall.as_ref() } else { None }
    }
    fn in_rl(&self, z: f64) -> bool {
        !self.rl_on || !self.rl.is_finite() || !z.is_finite() || (z - self.rl).abs() <= self.rl_t
    }
    /// titik terlihat (dinding: dalam tebal; plan: dalam rentang RL)
    fn vis(&self, p: [f64; 3]) -> bool {
        match self.wall() {
            Some(w) => w.tegak(p[0], p[1]).abs() <= w.t,
            None => self.in_rl(p[2]),
        }
    }
}

/// warna kanvas: (latar, grid, kontur, kontur indeks, teks, redup)
fn palet(gelap: bool) -> [Color32; 6] {
    let h = |x: u32| Color32::from_rgb((x >> 16) as u8, (x >> 8) as u8, x as u8);
    if gelap && tema::p().tema == tema::Tema::Native {
        [h(0x161616), h(0x2a2a2a), h(0x4a4a4a), h(0x6a6a6a), h(0xe2e2e2), h(0xa4a8ad)]
    } else if gelap {
        [h(0x0f161d), h(0x1c2834), h(0x3c4b58), h(0x5b6d7e), h(0xedebe6), h(0xa3afbd)]
    } else {
        [h(0xfbfaf6), h(0xe6e1d7), h(0xcbbfa9), h(0xa99c86), h(0x1c2733), h(0x5c6672)]
    }
}

/// bilangan bulat bertanda dengan pemisah ribuan
fn ribu(x: f64) -> String {
    let v = x.round() as i64;
    format!("{}{}", if v < 0 { "-" } else { "" }, crate::fmt_ribu(v.unsigned_abs() as usize))
}

fn fmt1(x: f64) -> String {
    crate::fmt_angka(x, 1)
}

/// teks berhalo (`txt`)
fn teks(p: &egui::Painter, pos: Pos2, t: &str, col: Color32, sz: f32, tebal: bool, bg: Color32, anchor: egui::Align2) {
    let f = egui::FontId::proportional(if tebal { sz + 0.5 } else { sz });
    // huruf gelap di kanvas gelap: halo dibalik jadi terang
    let bg = if col.intensity().max(bg.intensity()) < 0.5 { Color32::from_gray(0xe2) } else { bg };
    for d in [egui::vec2(-1.0, 0.0), egui::vec2(1.0, 0.0), egui::vec2(0.0, -1.0), egui::vec2(0.0, 1.0)] {
        p.text(pos + d, anchor, t, f.clone(), bg);
    }
    p.text(pos, anchor, t, f, col);
}

impl App {
    fn sp_snap0(&self) -> Snap {
        let j = self.fm_json();
        Snap { f: j.get("F").cloned().unwrap_or(json!([])), id: j.get("id").cloned().unwrap_or(J::Null), s: self.stp_list().to_vec(), sid: self.st.id }
    }
    pub(crate) fn sp_catat(&mut self) {
        let s = self.sp_snap0();
        self.sp.undo.push(s);
        if self.sp.undo.len() > 60 {
            self.sp.undo.remove(0);
        }
        self.sp.redo.clear();
    }
    fn sp_pulih(&mut self, s: Snap) {
        self.fm_ubah(|j| {
            j["F"] = s.f;
            if !s.id.is_null() {
                j["id"] = s.id;
            }
        });
        if let Some(x) = self.stp_mut() {
            *x = s.s;
        }
        self.st.id = self.st.id.max(s.sid);
        self.item.remove(&Kunci::Stp);
        self.sp.sel = None;
        self.kotor = true;
    }
    pub(crate) fn sp_urung(&mut self) {
        match self.sp.undo.pop() {
            Some(s) => {
                let k = self.sp_snap0();
                self.sp.redo.push(k);
                self.sp_pulih(s);
                self.sp.pesan = "Diurungkan.".into();
            }
            None => self.sp.pesan = "Tidak ada yang bisa diurungkan.".into(),
        }
    }
    fn sp_ulang(&mut self) {
        if let Some(s) = self.sp.redo.pop() {
            let k = self.sp_snap0();
            self.sp.undo.push(k);
            self.sp_pulih(s);
            self.sp.pesan = "Diulangi.".into();
        }
    }

    /// buka / tutup (F8)
    pub(crate) fn sp_buka(&mut self, on: bool) {
        if on {
            if self.proj.is_none() {
                return;
            }
            self.fm.dig = false;
            if self.sp.layer.is_empty() {
                self.sp.layer = self.fm.grp.clone();
            }
            self.tab_vp = TabVp::Peta;
        } else {
            self.sp.cur.clear();
            self.sp.meas.clear();
            self.sp.wpend = None;
            if self.tab_vp == TabVp::Peta {
                self.tab_vp = TabVp::Tiga;
            }
        }
        self.kotor = true;
    }

    pub(crate) fn sp_alat(&mut self, t: &'static str) {
        if !self.sp.cur.is_empty() && t != self.sp.alat {
            let min = if self.sp.alat == "pol" { 3 } else { 2 };
            if is_dig(self.sp.alat) && self.sp.cur.len() >= min {
                self.sp_selesai();
            } else {
                self.sp.cur.clear();
            }
        }
        self.sp.alat = t;
        self.sp.meas.clear();
        self.sp.wpend = None;
    }

    pub(crate) fn sp_mode(&mut self, dinding: bool) {
        if dinding && self.sp.wall.is_none() {
            self.sp.dinding = false;
            self.sp_alat("wl");
            self.sp.pesan = "Klik dua titik di plan sejajar dinding yang dipetakan.".into();
            return;
        }
        self.sp.dinding = dinding;
        self.sp.cur.clear();
        self.sp.meas.clear();
        if dinding && self.sp.alat == "wl" {
            self.sp_alat("vein");
        }
    }

    /// pick-up tampil (E, N, Z, id)
    pub(crate) fn sp_pick(&self) -> Vec<([f64; 3], String)> {
        let Some(p) = &self.proj else { return vec![] };
        let mut o = Vec::new();
        for (i, t) in p.lap.pemetaan.titik.iter().enumerate() {
            if self.on_(Kunci::Titik(i)) {
                o.extend(t.p.iter().map(|q| (q.1, q.0.clone())));
            }
        }
        o
    }

    /// RL titik di plan (`snapAt` bagian Z)
    pub(crate) fn sp_z(&self, e: f64, n: f64, pick: &[([f64; 3], String)], dr: &oreworks::medan::Drape) -> f64 {
        let s = &self.sp;
        if s.zsrc == 2 {
            let z = oreworks::pemetaan::fm_num(&s.rl_tetap);
            if z.is_finite() && !s.rl_tetap.trim().is_empty() {
                return z;
            }
            if s.rl_on && s.rl.is_finite() {
                return s.rl;
            }
            return dr.z_permukaan(e, n);
        }
        let mut z = f64::NAN;
        if s.zsrc == 1 {
            let mut bd = 8.0;
            for (q, _) in pick {
                if s.rl_on && !s.in_rl(q[2]) {
                    continue;
                }
                let d = (q[0] - e).hypot(q[1] - n);
                if d < bd {
                    bd = d;
                    z = q[2];
                }
            }
        }
        if !z.is_finite() {
            z = dr.z_permukaan(e, n);
        }
        if !z.is_finite() {
            z = s.cur.last().map(|l| l[2]).unwrap_or(if s.rl_on && s.rl.is_finite() { s.rl } else { self.proj.as_ref().map(|p| p.origin[2]).unwrap_or(0.0) });
        }
        z
    }

    /// `snapAt`: titik pick-up / verteks / titik digit (≤ 12 px), lalu ortho, lalu RL
    fn sp_snap_at(&self, pos: Pos2, alt: bool, shift: bool, skip: Option<(usize, usize)>, pick: &[([f64; 3], String)], dr: &oreworks::medan::Drape) -> ([f64; 3], String) {
        let s = &self.sp;
        let r = s.rect_cv;
        let Some(v) = s.v() else { return ([f64::NAN; 3], String::new()) };
        let w2s = |q: [f64; 3]| {
            let a = sp::w2s(&v, s.wall(), r.width() as f64, r.height() as f64, q);
            Pos2::new(r.left() + a[0] as f32, r.top() + a[1] as f32)
        };
        let ok = |q: [f64; 3]| if s.dinding { s.vis(q) } else { !s.rl_on || s.in_rl(q[2]) };
        let mut best = 12f32;
        let mut res: Option<([f64; 3], String)> = None;
        let mut uji = |q: [f64; 3], how: String| {
            if !ok(q) {
                return;
            }
            let d = w2s(q).distance(pos);
            if d < best {
                best = d;
                res = Some((q, how));
            }
        };
        if !alt && s.snap {
            if s.lay.pick {
                for (q, id) in pick {
                    uji(*q, format!("pick-up {id}"));
                }
            }
            if s.lay.fit {
                if let Some(p) = &self.proj {
                    for (i, f) in p.lap.pemetaan.fitur.iter().enumerate() {
                        if !self.on_(Kunci::Fitur(i)) {
                            continue;
                        }
                        let n = f.pts.len();
                        for (j, q) in f.pts.iter().enumerate() {
                            if skip == Some((i, j)) {
                                continue;
                            }
                            uji(*q, format!("{}{}", f.nm, if j == 0 || j + 1 == n { " (ujung)" } else { "" }));
                        }
                    }
                }
            }
            s.cur.iter().for_each(|q| uji(*q, "titik digit".into()));
            s.meas.iter().for_each(|q| uji(*q, "titik ukur".into()));
        }
        if let Some(x) = res {
            return x;
        }
        let (mut q, u) = sp::s2w(&v, s.wall(), r.width() as f64, r.height() as f64, (pos.x - r.left()) as f64, (pos.y - r.top()) as f64);
        if s.ortho || shift {
            if let Some(a) = s.cur.last().or(s.meas.last()) {
                match s.wall() {
                    None => {
                        let o = sp::ortho([a[0], a[1]], [q[0], q[1]]);
                        q[0] = o[0];
                        q[1] = o[1];
                    }
                    Some(w) => {
                        let o = sp::ortho([w.u(a[0], a[1]), a[2]], [u, q[2]]);
                        let e = w.di(o[0]);
                        q = [e[0], e[1], o[1]];
                    }
                }
            }
        }
        if !s.dinding {
            q[2] = self.sp_z(q[0], q[1], pick, dr);
        }
        (q, "bebas".into())
    }

    /// `finish`
    pub(crate) fn sp_selesai(&mut self) {
        let k = self.sp.alat;
        if !is_dig(k) || self.sp.cur.is_empty() {
            return;
        }
        let mut p: Vec<[f64; 3]> = Vec::new();
        for q in &self.sp.cur {
            if p.last().is_none_or(|l| ((l[0] - q[0]).powi(2) + (l[1] - q[1]).powi(2) + (l[2] - q[2]).powi(2)).sqrt() > 1e-3) {
                p.push(*q);
            }
        }
        let g = fm::fmk(k).2;
        let min = match g {
            "poly" => 3,
            "pt" => 1,
            _ => 2,
        };
        if p.len() < min {
            self.sp.pesan = if g == "poly" { "Poligon butuh minimal 3 titik.".into() } else { "Garis butuh minimal 2 titik.".into() };
            return;
        }
        self.sp.cur.clear();
        let r3 = |x: f64| (x * 1000.0).round() / 1000.0;
        let p: Vec<[f64; 3]> = p.iter().map(|q| [r3(q[0]), r3(q[1]), r3(q[2])]).collect();
        self.sp_catat();
        let grp = self.sp.layer.trim().to_string();
        let hari = crate::ui_impor::waktu_iso()[..10].to_string();
        let mut idx = 0;
        self.fm_ubah(|j| idx = fm::fitur_baru(j, k, &p, &grp, &hari));
        self.sp.sel = Some(Sel::F(idx));
        let nm = self.fm_f().get(idx).map(|f| oreworks::plan::teks(&f["nm"])).unwrap_or_default();
        self.sp.pesan = format!("✓ {} {} dibuat ({} titik).", fm::fmk(k).1, nm, p.len());
        self.sp_intip(*p.last().unwrap());
    }

    /// titik strike / dip baru (`mkSD`)
    pub(crate) fn sp_sd(&mut self, p: [f64; 3], az: f64) {
        self.sp_catat();
        let dip = fm::fm_num(&self.sp.dip);
        let j = self.sp.sdj.clone();
        let kos = self.sp.stk.trim().is_empty();
        let mut stk = if az.is_finite() { az } else if kos { f64::NAN } else { fm::fm_num(&self.sp.stk) };
        let mut dari = String::new();
        if !stk.is_finite() {
            match self.stp_list().iter().rev().find(|q| q.lain.get("src").and_then(|v| v.as_str()) == Some("studio") && q.dd.is_finite()) {
                Some(l) => {
                    stk = (l.dd + 270.0) % 360.0;
                    dari = format!(" (strike dari titik terakhir {})", l.nm);
                }
                None => {
                    stk = 0.0;
                    dari = " (strike belum diisi: ubah Dip direction di panel Atribut)".into();
                }
            }
        }
        let vein = oreworks::struktur::JENIS_VEIN.contains(&j.as_str()) && !oreworks::struktur::JENIS_GEO.contains(&j.as_str());
        let r3 = |x: f64| (x * 1000.0).round() / 1000.0;
        let s = Stp { e: r3(p[0]), n: r3(p[1]), z: r3(p[2]), dip: if dip.is_finite() { dip.clamp(0.0, 90.0) } else { 60.0 }, dd: sp::dd_dari_strike(stk), jenis: j, kat: if vein { "vein".into() } else { "geologi".into() }, ..Stp::default() };
        let mut s = s;
        s.lain.insert("src".into(), json!("studio"));
        let mut id = self.st.id;
        let mut l = self.stp_list().to_vec();
        let i = oreworks::struktur::tambah(&mut l, &mut id, s);
        self.st.id = id;
        self.sp.pesan = format!("✓ Titik struktur {} {} dibuat{dari}. Klik lagi untuk titik berikutnya.", l[i].nm, l[i].fmt());
        if let Some(x) = self.stp_mut() {
            *x = l;
        }
        self.item.remove(&Kunci::Stp);
        self.sp.sel = Some(Sel::S(i));
        self.sp_intip(p);
    }

    fn sp_hapus_sel(&mut self) {
        let Some(s) = self.sp.sel else { return };
        self.sp_catat();
        match s {
            Sel::F(i) => {
                self.fm.edit = None;
                self.fm.geom = None;
                self.fm_ubah(|j| {
                    if let Some(a) = j["F"].as_array_mut() {
                        if i < a.len() {
                            a.remove(i);
                        }
                    }
                });
            }
            Sel::S(i) => {
                if let Some(x) = self.stp_mut() {
                    if i < x.len() {
                        x.remove(i);
                    }
                }
                self.item.remove(&Kunci::Stp);
            }
        }
        self.sp.sel = None;
        self.sp.pesan = "Dihapus. Ctrl+Z = urungkan.".into();
    }

    /// ubah titik satu fitur
    pub(crate) fn sp_set_pts(&mut self, i: usize, p: Vec<[f64; 3]>) {
        self.fm_ubah(|j| {
            if let Some(f) = j["F"].get_mut(i) {
                fm::set_pts(f, &p);
                fm::geom_done(f);
            }
        });
    }

    /// Intip 3D: kamera mengarah ke titik
    pub(crate) fn sp_intip(&mut self, q: [f64; 3]) {
        if let Some(p) = &self.proj {
            let o = p.origin;
            self.kam.target = glam::Vec3::new((q[0] - o[0]) as f32, (q[1] - o[1]) as f32, (q[2] - o[2]) as f32);
            self.kam.jarak = self.kam.jarak.clamp(30.0, 220.0);
            self.kotor = true;
        }
    }

    /// kontur permukaan topografi (cache)
    fn sp_kontur(&mut self, i: usize) -> Option<Arc<KonturSp>> {
        let p = self.proj.clone()?;
        let s = p.permukaan.get(i)?;
        let key = (i, s.garis.len() + s.tri.as_ref().map(|t| t.len()).unwrap_or(0));
        if let Some(k) = self.sp.kontur.get(&key) {
            return Some(k.clone());
        }
        let t = self.cache.as_ref()?.tin(&p, i).ok()?;
        let h = oreworks::kontur::kontur_permukaan(s, &t).unwrap_or_else(|| oreworks::kontur::kontur_tin(&t.x, &t.y, &t.z, &t.t, oreworks::kontur::Opsi { d: 0.0, max_e: s.max_e, halus: 0, tutup: false, min_l: None }));
        let mut l = Vec::new();
        for k in &h.k {
            let mut q: Vec<[f64; 2]> = Vec::with_capacity(k.pts.len());
            let mut bb = [f64::MAX, f64::MAX, f64::MIN, f64::MIN];
            for (j, p) in k.pts.iter().enumerate() {
                if k.b.get(j).copied().unwrap_or(false) {
                    // titik batas area: putus garis
                    if q.len() > 1 {
                        l.push((k.z, std::mem::take(&mut q), bb));
                    }
                    q.clear();
                    bb = [f64::MAX, f64::MAX, f64::MIN, f64::MIN];
                    continue;
                }
                q.push([p[0], p[1]]);
                bb = [bb[0].min(p[0]), bb[1].min(p[1]), bb[2].max(p[0]), bb[3].max(p[1])];
            }
            if k.tutup && q.len() > 2 {
                q.push(q[0]);
            }
            if q.len() > 1 {
                l.push((k.z, q, bb));
            }
        }
        let r = Arc::new(KonturSp { d: h.d, l });
        self.sp.kontur.insert(key, r.clone());
        Some(r)
    }

    fn sp_orto_tex(&mut self, ctx: &egui::Context, i: usize) -> Option<egui::TextureHandle> {
        let p = self.proj.clone()?;
        let g = p.lap.orto.get(i)?;
        let key = (i, g.src.len());
        if let Some(t) = self.sp.orto_tex.get(&key) {
            return t.clone();
        }
        let t = oreworks::scene_lapangan::dekode_orto(g, 2048).ok().and_then(|gm| {
            let (w, h, px) = gm.mips.into_iter().next()?;
            let img = egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &px);
            Some(ctx.load_texture(format!("sp-orto-{i}"), img, egui::TextureOptions::LINEAR))
        });
        self.sp.orto_tex.insert(key, t.clone());
        t
    }

    /// pas ke semua data (`fit`)
    fn sp_pas(&mut self) {
        let r = self.sp.rect_cv;
        let Some(p) = self.proj.clone() else { return };
        let mut pts: Vec<[f64; 3]> = self.sp_pick().into_iter().map(|x| x.0).collect();
        for f in &p.lap.pemetaan.fitur {
            pts.extend(f.pts.iter().copied());
        }
        for s in self.stp_list() {
            if s.e.is_finite() {
                pts.push([s.e, s.n, s.z]);
            }
        }
        let o = p.origin;
        if pts.is_empty() {
            for d in &p.dataset {
                for h in &d.lubang {
                    if let Some(c) = h.p.first() {
                        pts.push([c[0] + o[0], c[1] + o[1], c[2] + o[2]]);
                    }
                }
            }
        }
        if pts.is_empty() {
            for s in &p.permukaan {
                for l in &s.garis {
                    pts.extend(l.iter().copied());
                }
            }
        }
        if pts.is_empty() {
            pts.push(o);
        }
        let (w, h) = (r.width().max(100.0) as f64, r.height().max(100.0) as f64);
        match self.sp.wall {
            Some(wl) if self.sp.dinding => {
                let mut b: Vec<[f64; 2]> = vec![];
                let dr = self.drape_sekarang();
                for q in &pts {
                    if wl.tegak(q[0], q[1]).abs() <= wl.t * 4.0 {
                        b.push([wl.u(q[0], q[1]), q[2]]);
                    }
                }
                let mut u = 0.0;
                while u <= wl.len {
                    let e = wl.di(u);
                    let z = dr.z_permukaan(e[0], e[1]);
                    if z.is_finite() {
                        b.push([u, z]);
                    }
                    u += (wl.len / 40.0).max(1.0);
                }
                b.push([0.0, b.first().map(|x| x[1]).unwrap_or(o[2])]);
                b.push([wl.len, b.first().map(|x| x[1]).unwrap_or(o[2])]);
                let mut v = sp::pas(&b, w, h, 1.4, 10.0).unwrap();
                v.sc = v.sc.clamp(0.05, 60.0);
                self.sp.v_wall = Some(v);
            }
            _ => {
                let b: Vec<[f64; 2]> = pts.iter().map(|q| [q[0], q[1]]).collect();
                self.sp.v_plan = sp::pas(&b, w, h, 1.15, 20.0);
            }
        }
    }

    fn sp_tengah(&mut self, pts: &[[f64; 3]]) {
        if pts.is_empty() {
            return;
        }
        if self.sp.dinding && !pts.iter().any(|q| self.sp.vis(*q)) {
            self.sp_mode(false);
        }
        let r = self.sp.rect_cv;
        let wall = self.sp.wall().copied();
        let Some(v) = self.sp.v_mut() else { return };
        let (mut a, mut b) = (0.0, 0.0);
        for q in pts {
            match &wall {
                None => {
                    a += q[0];
                    b += q[1];
                }
                Some(w) => {
                    a += w.u(q[0], q[1]);
                    b += q[2];
                }
            }
        }
        v.cx = a / pts.len() as f64;
        v.cy = b / pts.len() as f64;
        if pts.len() > 1 && wall.is_none() {
            let rr = pts.iter().fold(5f64, |m, q| m.max((q[0] - v.cx).hypot(q[1] - v.cy)));
            v.sc = v.sc.min((r.width().min(r.height()) as f64) / (rr * 2.6));
        }
    }

    /// tab Studio Pemetaan
    pub(crate) fn tab_studio_peta(&mut self, ui: &mut egui::Ui, frame: &eframe::Frame, rect: Rect) {
        let pal = palet(self.sp.gelap);
        if self.proj.is_none() {
            return self.tab_tanpa_project(ui, rect, "Buka project untuk memakai Studio Pemetaan");
        }
        let fokus_teks = ui.ctx().egui_wants_keyboard_input();
        self.sp_papan_ketik(ui, fokus_teks);
        let (r_hd, r) = rect.split_top_bottom_at_y(rect.top() + 34.0);
        let (r_top, r) = r.split_top_bottom_at_y(r.top() + 34.0);
        let (r, r_st) = r.split_top_bottom_at_y(r.bottom() - 24.0);
        let (r_tool, r) = r.split_left_right_at_x(r.left() + 56.0);
        let (r_cv, r_rt) = r.split_left_right_at_x(r.right() - 300.0);
        self.sp.rect_cv = r_cv;
        if self.sp.v().is_none() {
            if self.sp.dinding && self.sp.wall.is_none() {
                self.sp.dinding = false;
            }
            self.sp_pas();
        }
        let pn = ui.painter().clone();
        let pnl = tema::panel();
        // ---- kepala
        pn.rect_filled(r_hd, 0.0, tema::gelap());
        {
            let mut hu = ui.new_child(egui::UiBuilder::new().max_rect(r_hd.shrink2(egui::vec2(10.0, 0.0))).layout(egui::Layout::left_to_right(egui::Align::Center)));
            hu.label(RichText::new("Studio Pemetaan").strong().color(Color32::from_rgb(0xe9, 0xb4, 0x5a)));
            hu.label(RichText::new(self.sp_sub()).size(12.0).color(Color32::from_rgb(0xa3, 0xaf, 0xbd)));
            hu.with_layout(egui::Layout::right_to_left(egui::Align::Center), |hu| {
                let tb = |t: &str| egui::Button::new(RichText::new(t).size(12.0).color(Color32::WHITE)).fill(tema::p().tombol_judul[0]).stroke(Stroke::new(1.0, Color32::from_rgb(0x36, 0x48, 0x5b)));
                if hu.add(tb("✕ Tutup")).on_hover_text("Tutup (F8)").clicked() {
                    self.sp_buka(false);
                }
                if hu.add(tb("Layar penuh")).on_hover_text("Sembunyikan panel kiri / kanan (F11)").clicked() {
                    let penuh = !self.panel_kiri && !self.panel_kanan;
                    self.panel_kiri = penuh;
                    self.panel_kanan = penuh;
                }
                if hu.add(tb("◐ Tema")).on_hover_text("Tema terang / gelap").clicked() {
                    self.sp.gelap = !self.sp.gelap;
                }
                let demo = egui::Button::new(RichText::new("▶ Demo").size(12.0).strong().color(Color32::from_rgb(0x2a, 0x1d, 0x00))).fill(Color32::from_rgb(0xff, 0xb3, 0x00));
                if hu.add(demo).on_hover_text("Demo otomatis Studio Pemetaan dengan data simulasi (untuk pemula)").clicked() {
                    self.demo_mulai("peta");
                }
            });
        }
        // ---- bilah atas
        pn.rect_filled(r_top, 0.0, pnl);
        {
            let mut tu = ui.new_child(egui::UiBuilder::new().max_rect(r_top.shrink2(egui::vec2(8.0, 0.0))).layout(egui::Layout::left_to_right(egui::Align::Center)));
            egui::ScrollArea::horizontal().id_salt("sp-bar").show(&mut tu, |tu| self.sp_bilah(tu));
        }
        // ---- alat
        pn.rect_filled(r_tool, 0.0, pnl);
        {
            let mut au = ui.new_child(egui::UiBuilder::new().max_rect(r_tool.shrink(3.0)).layout(egui::Layout::top_down(egui::Align::Center)));
            for (k, nm, t, _) in ALAT {
                if k.is_empty() {
                    continue;
                }
                if k == "ukur" || k == "vein" {
                    au.separator();
                }
                let on = self.sp.alat == k;
                let b = egui::Button::new(RichText::new(format!("{nm}\n{t}")).size(10.0).color(if on { Color32::WHITE } else { pal[5] })).fill(if on { AKSEN } else { Color32::TRANSPARENT }).min_size(egui::vec2(48.0, 30.0));
                let tip = match k {
                    "sel" => "Pilih / ubah — klik fitur · seret titik · Ctrl+klik garis = sisip titik · klik kanan titik = hapus titik · Delete = hapus fitur · seret latar = geser".to_string(),
                    "sd" => "Strike / dip — klik = titik baru · Ctrl+seret dari titik = strike ke arah seret (dip ke kanan) · dip & jenis di bilah atas".into(),
                    "ukur" => "Ukur — klik titik demi titik: jarak datar, miring, azimut, beda tinggi · klik kanan / Esc = ulang".into(),
                    "wl" => "Garis dinding — klik dua titik sejajar dinding; tampilan pindah ke Muka dinding".into(),
                    _ => format!("Digit {} ({t})", fm::fmk(k).1),
                };
                if au.add(b).on_hover_text(tip).clicked() {
                    self.sp_alat(k);
                }
            }
        }
        // ---- kanvas
        self.sp_kanvas(ui, r_cv, &pal);
        // ---- panel kanan
        pn.rect_filled(r_rt, 0.0, pnl);
        pn.line_segment([r_rt.left_top(), r_rt.left_bottom()], Stroke::new(1.0, tema::garis()));
        {
            let mut ru = ui.new_child(egui::UiBuilder::new().max_rect(r_rt.shrink2(egui::vec2(6.0, 4.0))).layout(egui::Layout::top_down(egui::Align::Min)));
            self.sp_kanan(&mut ru);
        }
        // ---- status
        pn.rect_filled(r_st, 0.0, tema::gelap());
        {
            let mut su = ui.new_child(egui::UiBuilder::new().max_rect(r_st.shrink2(egui::vec2(10.0, 0.0))).layout(egui::Layout::left_to_right(egui::Align::Center)));
            let c = Color32::from_rgb(0xcf, 0xd6, 0xde);
            let xy = match &self.sp.hov {
                Some((q, how)) => format!("E {} · N {} · RL {}{}", fmt1(q[0]), fmt1(q[1]), if q[2].is_finite() { fmt1(q[2]) } else { "–".into() }, if how != "bebas" { format!(" ({how})") } else { String::new() }),
                None => "arahkan kursor ke peta".into(),
            };
            su.label(RichText::new(xy).size(12.0).color(Color32::from_rgb(0x7f, 0xe0, 0xc4)));
            su.label(RichText::new(&self.sp.pesan).size(12.0).color(c));
            su.with_layout(egui::Layout::right_to_left(egui::Align::Center), |su| {
                su.label(RichText::new("F8 tutup · Tab intip 3D · Enter selesai · Esc batal").size(11.0).color(c));
                let n = self.proj.as_ref().map(|p| p.lap.pemetaan.fitur.len()).unwrap_or(0);
                su.label(RichText::new(format!("{n} fitur · {} strike/dip · {} pick-up", self.stp_list().len(), self.sp_pick().len())).size(11.0).color(c));
            });
        }
        // ---- Intip 3D
        if self.sp.besar3 || !self.sp.pip_min {
            let r3 = if self.sp.besar3 {
                Rect::from_min_max(r_cv.min + egui::vec2(0.0, 24.0), r_cv.max)
            } else {
                let w = (r_cv.width() * 0.3).clamp(220.0, 300.0);
                Rect::from_min_size(Pos2::new(r_cv.left() + 10.0, r_cv.bottom() - 10.0 - w * 0.6), egui::vec2(w, w * 0.6))
            };
            self.tampilan_3d(ui, frame, r3);
            self.rect_vp = Rect::NOTHING;
            let hd = Rect::from_min_size(r3.min - egui::vec2(0.0, 24.0), egui::vec2(r3.width(), 24.0));
            pn.rect_filled(hd, 0.0, tema::gelap());
            let mut pu = ui.new_child(egui::UiBuilder::new().max_rect(hd.shrink2(egui::vec2(8.0, 0.0))).layout(egui::Layout::left_to_right(egui::Align::Center)));
            pu.label(RichText::new("Intip 3D").strong().size(12.0).color(Color32::WHITE));
            pu.label(RichText::new(if self.sp.besar3 { "Tab = kembali" } else { "Tab = besar" }).size(11.0).color(Color32::from_rgb(0xa3, 0xaf, 0xbd)));
            pu.with_layout(egui::Layout::right_to_left(egui::Align::Center), |pu| {
                if pu.add(egui::Button::new(RichText::new("−").color(Color32::WHITE)).fill(tema::p().tombol_judul[0])).on_hover_text("Sembunyikan").clicked() {
                    self.sp.besar3 = false;
                    self.sp.pip_min = true;
                }
            });
        } else {
            let b = Rect::from_min_size(Pos2::new(r_cv.left() + 10.0, r_cv.bottom() - 34.0), egui::vec2(90.0, 24.0));
            if ui.put(b, egui::Button::new(RichText::new("Intip 3D +").size(12.0).color(Color32::WHITE)).fill(tema::gelap())).clicked() {
                self.sp.pip_min = false;
            }
        }
        if self.sp.latar {
            self.sp_latar(ui, r_cv);
        }
    }

    fn sp_sub(&self) -> String {
        let s = &self.sp;
        let mut t = match s.wall() {
            None => format!("Plan di atas {}", ["topografi", "pick-up", "RL tetap"][s.zsrc as usize % 3]),
            Some(w) => format!("Muka dinding az {}° ±{} m", fmt1(w.az), fmt1(w.t)),
        };
        if s.rl_on && s.rl.is_finite() {
            t += &format!(" · RL {} ±{}", fmt1(s.rl), fmt1(s.rl_t));
        }
        if !s.layer.trim().is_empty() {
            t += &format!(" · Layer {}", s.layer.trim());
        }
        t
    }

    fn sp_papan_ketik(&mut self, ui: &egui::Ui, fokus_teks: bool) {
        let (esc, enter) = ui.input(|i| (i.key_pressed(egui::Key::Escape), i.key_pressed(egui::Key::Enter)));
        if esc {
            if !self.sp.cur.is_empty() || !self.sp.meas.is_empty() || self.sp.wpend.is_some() {
                self.sp.cur.clear();
                self.sp.meas.clear();
                self.sp.wpend = None;
            } else {
                self.sp.sel = None;
            }
        }
        if fokus_teks {
            return;
        }
        let m = ui.input(|i| i.modifiers);
        if m.command {
            if ui.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::Z)) {
                self.sp_urung();
            }
            if ui.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::Y)) {
                self.sp_ulang();
            }
            return;
        }
        if m.alt {
            return;
        }
        for (k, _, _, key) in ALAT {
            if !k.is_empty() && ui.input(|i| i.key_pressed(key)) {
                self.sp_alat(k);
            }
        }
        if enter {
            self.sp_selesai();
        }
        let (bs, del, pu, pd, f, plus, min, tab, f11) = ui.input(|i| {
            (
                i.key_pressed(egui::Key::Backspace),
                i.key_pressed(egui::Key::Delete),
                i.key_pressed(egui::Key::PageUp),
                i.key_pressed(egui::Key::PageDown),
                i.key_pressed(egui::Key::F),
                i.key_pressed(egui::Key::Plus) || i.key_pressed(egui::Key::Equals),
                i.key_pressed(egui::Key::Minus),
                i.key_pressed(egui::Key::Tab),
                i.key_pressed(egui::Key::F11),
            )
        });
        if bs {
            self.sp.cur.pop();
        }
        if del {
            self.sp_hapus_sel();
        }
        if (pu || pd) && self.sp.rl_on {
            let s = &mut self.sp;
            s.rl = if s.rl.is_finite() { s.rl } else { 0.0 } + if pu { s.rl_step } else { -s.rl_step };
        }
        if f {
            self.sp_pas();
        }
        let r = self.sp.rect_cv;
        if plus || min {
            if let Some(v) = self.sp.v_mut() {
                sp::zoom(v, if plus { 1.25 } else { 0.8 }, r.width() as f64, r.height() as f64, r.width() as f64 / 2.0, r.height() as f64 / 2.0);
            }
        }
        if tab {
            self.sp.besar3 = !self.sp.besar3;
            self.sp.pip_min = false;
        }
        if f11 {
            let penuh = !self.panel_kiri && !self.panel_kanan;
            self.panel_kiri = penuh;
            self.panel_kanan = penuh;
        }
    }

    fn sp_bilah(&mut self, ui: &mut egui::Ui) {
        let chip = |ui: &mut egui::Ui, on: bool, t: &str, tip: &str| ui.add(egui::Button::new(RichText::new(t).size(12.0)).selected(on)).on_hover_text(tip).clicked();
        ui.label("Layer");
        ui.add(egui::TextEdit::singleline(&mut self.sp.layer).desired_width(96.0).hint_text("mis. VN_2001")).on_hover_text("Fitur baru masuk layer ini (kolom Layer di Pemetaan)");
        if ui.button("Sesi").on_hover_text("Sesi lapangan: tanggal, geolog, lokasi/bench untuk semua fitur baru").clicked() {
            self.fm_aksi(vec![crate::ui_fitur::AksiF::Sesi]);
        }
        ui.label("Kategori");
        let kat = if self.sp.alat == "sd" { "Titik strike / dip".to_string() } else if is_dig(self.sp.alat) { fm::fmk(self.sp.alat).1.to_string() } else { "—".into() };
        let mut pilih: Option<&'static str> = None;
        egui::ComboBox::from_id_salt("sp-kat").selected_text(kat).width(150.0).show_ui(ui, |ui| {
            for (k, ..) in ALAT.iter().filter(|a| is_dig(a.0) || a.0 == "sd") {
                let nm = if *k == "sd" { "Titik strike / dip" } else { fm::fmk(k).1 };
                if ui.selectable_label(self.sp.alat == *k, nm).clicked() {
                    pilih = Some(k);
                }
            }
        });
        if let Some(k) = pilih {
            self.sp_alat(k);
        }
        ui.separator();
        ui.label("Tampilan");
        if chip(ui, !self.sp.dinding, "Plan", "Tampak atas") {
            self.sp_mode(false);
        }
        if chip(ui, self.sp.dinding, "Muka dinding", "Penampang tegak sejajar garis dinding (alat W)") {
            self.sp_mode(true);
        }
        if self.sp.wall.is_some() && ui.button("✕ Garis dinding").on_hover_text("Hapus garis dinding (gambar ulang dengan alat W)").clicked() {
            self.sp.wall = None;
            self.sp.wpend = None;
            self.sp.v_wall = None;
            self.sp_mode(false);
            self.sp.pesan = "Garis dinding dihapus. Alat W untuk membuat yang baru.".into();
        }
        if let (true, Some(w)) = (self.sp.dinding, self.sp.wall) {
            ui.label(RichText::new(format!("az {}° · {} m", fmt1(w.az), w.len.round())).small());
            ui.label("tebal ±");
            if ui.add(egui::TextEdit::singleline(&mut self.sp.wt).desired_width(36.0)).changed() {
                let t = fm::fm_num(&self.sp.wt);
                if let Some(w) = &mut self.sp.wall {
                    w.t = if t.is_finite() { t.max(0.5) } else { 5.0 };
                }
            }
            ui.label("m");
        } else {
            ui.separator();
            ui.label("RL titik");
            for (z, t, tip) in [(0u8, "Topografi", "RL titik = permukaan topografi (bila tidak ada: desain pit)"), (1, "◉ Pick-up", "RL dari titik pick-up terdekat (≤ 8 m); bila tidak ada, topografi"), (2, "RL tetap", "Semua titik di RL yang diisi")] {
                if chip(ui, self.sp.zsrc == z, t, tip) {
                    self.sp.zsrc = z;
                }
            }
            if self.sp.zsrc == 2 {
                ui.add(egui::TextEdit::singleline(&mut self.sp.rl_tetap).desired_width(56.0).hint_text("RL"));
            }
            ui.separator();
            if ui.checkbox(&mut self.sp.rl_on, "Filter RL").on_hover_text("Hanya untuk pit bertingkat: titik / fitur di luar rentang RL disamarkan dan tidak di-snap").changed() && self.sp.rl_on && !self.sp.rl.is_finite() {
                let mut z: Vec<f64> = self.sp_pick().iter().map(|x| x.0[2]).collect();
                z.sort_by(|a, b| a.total_cmp(b));
                self.sp.rl = z.get(z.len() / 2).copied().unwrap_or_else(|| self.proj.as_ref().map(|p| p.origin[2]).unwrap_or(0.0)).round();
            }
            if self.sp.rl_on {
                if ui.button("◀").on_hover_text("RL turun (PgDn)").clicked() {
                    self.sp.rl -= self.sp.rl_step;
                }
                ui.add(egui::DragValue::new(&mut self.sp.rl).speed(0.5).max_decimals(1));
                if ui.button("▶").on_hover_text("RL naik (PgUp)").clicked() {
                    self.sp.rl += self.sp.rl_step;
                }
                ui.label("±");
                ui.add(egui::DragValue::new(&mut self.sp.rl_t).speed(0.1).range(0.1..=500.0));
                ui.label("langkah");
                ui.add(egui::DragValue::new(&mut self.sp.rl_step).speed(0.1).range(0.1..=500.0));
            }
        }
        if self.sp.alat == "sd" {
            ui.separator();
            ui.label("Jenis");
            let mut jj: Vec<&str> = oreworks::struktur::JENIS_VEIN.to_vec();
            for j in oreworks::struktur::JENIS_GEO {
                if !jj.contains(&j) {
                    jj.push(j);
                }
            }
            egui::ComboBox::from_id_salt("sp-sdj").selected_text(self.sp.sdj.clone()).width(110.0).show_ui(ui, |ui| {
                for j in jj {
                    ui.selectable_value(&mut self.sp.sdj, j.to_string(), j);
                }
            });
            ui.label("Dip");
            ui.add(egui::TextEdit::singleline(&mut self.sp.dip).desired_width(40.0));
            ui.label("strike");
            ui.add(egui::TextEdit::singleline(&mut self.sp.stk).desired_width(48.0).hint_text("auto")).on_hover_text("Kosong = strike titik strike/dip terakhir");
        }
        ui.separator();
        if chip(ui, self.sp.snap, "Snap", "Menempel ke titik pick-up, verteks fitur, ujung garis (Alt = sementara tanpa snap)") {
            self.sp.snap = !self.sp.snap;
        }
        if chip(ui, self.sp.ortho, "Ortho", "Kunci arah 0/45/90° (atau tahan Shift)") {
            self.sp.ortho = !self.sp.ortho;
        }
        if chip(ui, self.sp.grid, "Grid", "Grid koordinat") {
            self.sp.grid = !self.sp.grid;
        }
        if ui.button("Pas").on_hover_text("Zoom ke semua data (F)").clicked() {
            self.sp_pas();
        }
        let r = self.sp.rect_cv;
        for (t, k) in [("−", 0.8), ("+", 1.25)] {
            if ui.button(t).clicked() {
                if let Some(v) = self.sp.v_mut() {
                    sp::zoom(v, k, r.width() as f64, r.height() as f64, r.width() as f64 / 2.0, r.height() as f64 / 2.0);
                }
            }
        }
        ui.separator();
        if chip(ui, self.sp.latar, "☰ Latar", "Lapisan latar peta") {
            self.sp.latar = !self.sp.latar;
        }
        if ui.add_enabled(!self.sp.undo.is_empty(), egui::Button::new("↶")).on_hover_text("Urungkan (Ctrl+Z)").clicked() {
            self.sp_urung();
        }
        if ui.add_enabled(!self.sp.redo.is_empty(), egui::Button::new("↷")).on_hover_text("Ulangi (Ctrl+Y)").clicked() {
            self.sp_ulang();
        }
    }

    fn sp_latar(&mut self, ui: &mut egui::Ui, r_cv: Rect) {
        let mut buka = true;
        let p = self.proj.clone();
        let n = |f: &dyn Fn(&oreworks::model::Project) -> usize| p.as_ref().map(|p| f(p)).filter(|x| *x > 0).map(|x| x.to_string()).unwrap_or_else(|| "–".into());
        let ket = [
            n(&|p| p.permukaan.iter().filter(|s| s.jenis == oreworks::model::JenisPermukaan::Topo).count()),
            n(&|p| p.lap.orto.iter().filter(|o| !o.dihapus).count()),
            n(&|p| p.permukaan.iter().filter(|s| s.jenis == oreworks::model::JenisPermukaan::Pit).count()),
            self.sp_pick().len().to_string(),
            n(&|p| p.dataset.iter().map(|d| d.lubang.len()).sum()),
            n(&|p| p.lap.pemetaan.fitur.len()),
            self.stp_list().len().to_string(),
            String::new(),
        ];
        egui::Window::new("Latar peta").id(egui::Id::unique("sp-latar")).open(&mut buka).default_pos(r_cv.right_top() + egui::vec2(-230.0, 40.0)).resizable(false).collapsible(false).show(ui.ctx(), |ui| {
            let l = &mut self.sp.lay;
            for (i, (b, t)) in [(&mut l.kontur, "Kontur topografi"), (&mut l.orto, "Ortofoto / gambar"), (&mut l.pit, "String desain pit"), (&mut l.pick, "Titik pick-up"), (&mut l.bor, "Lubang bor / channel"), (&mut l.fit, "Fitur pemetaan"), (&mut l.stp, "Titik strike / dip"), (&mut l.samar, "Di luar RL / tebal: samar")].into_iter().enumerate() {
                ui.horizontal(|ui| {
                    ui.checkbox(b, t);
                    ui.label(RichText::new(&ket[i]).small().color(tema::redup()));
                });
            }
        });
        if !buka {
            self.sp.latar = false;
        }
    }

    /// kanvas: gambar + masukan
    fn sp_kanvas(&mut self, ui: &mut egui::Ui, r: Rect, pal: &[Color32; 6]) {
        let resp = ui.interact(r, ui.make_persistent_id("sp-kanvas"), egui::Sense::click_and_drag());
        let Some(p) = self.proj.clone() else { return };
        let o = p.origin;
        let dr = self.drape_sekarang();
        let pick = self.sp_pick();
        let (alt, shift, ctrl) = ui.input(|i| (i.modifiers.alt, i.modifiers.shift, i.modifiers.command));
        // ---- masukan
        if let Some(pos) = resp.hover_pos() {
            let sc = ui.input(|i| i.smooth_scroll_delta.y);
            if sc.abs() > 0.1 {
                let k = if sc > 0.0 { 1.2 } else { 1.0 / 1.2 };
                if let Some(v) = self.sp.v_mut() {
                    sp::zoom(v, k, r.width() as f64, r.height() as f64, (pos.x - r.left()) as f64, (pos.y - r.top()) as f64);
                }
            }
        }
        if resp.drag_started_by(egui::PointerButton::Primary) {
            if let (Some(pos), Some(v)) = (ui.input(|i| i.pointer.press_origin()), self.sp.v()) {
                let mut sr = Seret { asal: pos, v0: v, vtx: None, pts: vec![], sd: None, gerak: true, snap: None };
                if self.sp.alat == "sel" {
                    if let Some(Sel::F(i)) = self.sp.sel {
                        if let Some(f) = p.lap.pemetaan.fitur.get(i) {
                            if let Some(k) = self.sp_vtx(&f.pts, pos) {
                                sr.vtx = Some(k);
                                sr.pts = f.pts.clone();
                                sr.snap = Some(self.sp_snap0());
                            }
                        }
                    }
                }
                if self.sp.alat == "sd" && ctrl {
                    sr.sd = Some(self.sp_snap_at(pos, alt, false, None, &pick, &dr).0);
                }
                self.sp.seret = Some(sr);
            }
        }
        let pos_now = resp.hover_pos().or(ui.input(|i| i.pointer.interact_pos()));
        match pos_now {
            Some(pos) if r.contains(pos) || self.sp.seret.is_some() => {
                let skip = match (&self.sp.seret, self.sp.sel) {
                    (Some(Seret { vtx: Some(k), .. }), Some(Sel::F(i))) => Some((i, *k)),
                    _ => None,
                };
                let h = self.sp_snap_at(pos, alt, shift, skip, &pick, &dr);
                self.sp.hov = Some(h);
            }
            _ => self.sp.hov = None,
        }
        if resp.dragged_by(egui::PointerButton::Primary) {
            if let (Some(sr), Some(pos)) = (&mut self.sp.seret, ui.input(|i| i.pointer.interact_pos())) {
                if let Some(k) = sr.vtx {
                    if let Some((q, how)) = self.sp.hov.clone() {
                        let mut q = q;
                        if how == "bebas" && !self.sp.dinding && self.sp.zsrc == 2 {
                            q[2] = sr.pts[k][2];
                        }
                        sr.pts[k] = q;
                    }
                } else if sr.sd.is_none() {
                    let v0 = sr.v0;
                    let d = pos - sr.asal;
                    if let Some(v) = self.sp.v_mut() {
                        v.cx = v0.cx - d.x as f64 / v0.sc;
                        v.cy = v0.cy + d.y as f64 / v0.sc;
                    }
                }
            }
        }
        if resp.drag_stopped() {
            if let Some(sr) = self.sp.seret.take() {
                let pos = ui.input(|i| i.pointer.interact_pos()).unwrap_or(sr.asal);
                if let (Some(k), Some(Sel::F(i)), Some(s)) = (sr.vtx, self.sp.sel, sr.snap) {
                    self.sp.undo.push(s);
                    self.sp.redo.clear();
                    let q = sr.pts[k];
                    self.sp_set_pts(i, sr.pts);
                    self.sp_intip(q);
                } else if let Some(a) = sr.sd {
                    let az = match self.sp.wall() {
                        None => {
                            let v = self.sp.v().unwrap();
                            let (q, _) = sp::s2w(&v, None, r.width() as f64, r.height() as f64, (pos.x - r.left()) as f64, (pos.y - r.top()) as f64);
                            sp::azimut([a[0], a[1]], [q[0], q[1]])
                        }
                        Some(w) => w.az,
                    };
                    self.sp_sd(a, az);
                }
            }
        }
        if resp.clicked_by(egui::PointerButton::Primary) {
            if let Some(pos) = resp.interact_pointer_pos() {
                self.sp_klik(ui, pos, alt, shift, ctrl, &pick, &dr);
            }
        }
        if resp.secondary_clicked() {
            if let Some(pos) = resp.interact_pointer_pos() {
                self.sp_klik_kanan(pos);
            }
        }
        self.sp_gambar(ui, r, pal, &p, o, &pick, &dr);
    }

    fn sp_w2s(&self, q: [f64; 3]) -> Pos2 {
        let r = self.sp.rect_cv;
        let Some(v) = self.sp.v() else { return Pos2::ZERO };
        let a = sp::w2s(&v, self.sp.wall(), r.width() as f64, r.height() as f64, q);
        Pos2::new(r.left() + a[0] as f32, r.top() + a[1] as f32)
    }

    fn sp_vtx(&self, pts: &[[f64; 3]], pos: Pos2) -> Option<usize> {
        let mut best = 9f32;
        let mut k = None;
        for (i, q) in pts.iter().enumerate() {
            let d = self.sp_w2s(*q).distance(pos);
            if d < best {
                best = d;
                k = Some(i);
            }
        }
        k
    }

    /// uji kena (`hit`)
    fn sp_kena(&self, pos: Pos2) -> Option<Sel> {
        let p = self.proj.as_ref()?;
        let mut best = 8f64;
        let mut res = None;
        if self.sp.lay.stp {
            for (i, s) in self.stp_list().iter().enumerate() {
                if !s.on || !s.e.is_finite() || (self.sp.dinding && !self.sp.vis([s.e, s.n, s.z])) {
                    continue;
                }
                let d = self.sp_w2s([s.e, s.n, s.z]).distance(pos) as f64;
                if d < best + 4.0 {
                    best = d - 4.0;
                    res = Some(Sel::S(i));
                }
            }
        }
        if self.sp.lay.fit {
            let pp = [pos.x as f64, pos.y as f64];
            for (i, f) in p.lap.pemetaan.fitur.iter().enumerate() {
                if !self.on_(Kunci::Fitur(i)) || f.pts.is_empty() || (self.sp.dinding && !f.pts.iter().any(|q| self.sp.vis(*q))) {
                    continue;
                }
                let g = fm::fmk(&f.k).2;
                if g == "pt" {
                    let d = self.sp_w2s(f.pts[0]).distance(pos) as f64;
                    if d < best + 3.0 {
                        best = d - 3.0;
                        res = Some(Sel::F(i));
                    }
                    continue;
                }
                let mut pt = f.pts.clone();
                if g == "poly" {
                    pt.push(pt[0]);
                }
                for w in pt.windows(2) {
                    let (a, b) = (self.sp_w2s(w[0]), self.sp_w2s(w[1]));
                    let d = sp::d_seg(pp, [a.x as f64, a.y as f64], [b.x as f64, b.y as f64]).0;
                    if d < best {
                        best = d;
                        res = Some(Sel::F(i));
                    }
                }
                if res.is_none() && g == "poly" && !self.sp.dinding {
                    if let Some(v) = self.sp.v() {
                        let r = self.sp.rect_cv;
                        let (q, _) = sp::s2w(&v, None, r.width() as f64, r.height() as f64, (pos.x - r.left()) as f64, (pos.y - r.top()) as f64);
                        let pl: Vec<[f64; 2]> = f.pts.iter().map(|x| [x[0], x[1]]).collect();
                        if sp::dalam([q[0], q[1]], &pl) && !f.hol.iter().any(|h| sp::dalam([q[0], q[1]], &h.iter().map(|x| [x[0], x[1]]).collect::<Vec<_>>())) {
                            res = Some(Sel::F(i));
                        }
                    }
                }
            }
        }
        res
    }

    fn sp_klik(&mut self, ui: &egui::Ui, pos: Pos2, alt: bool, shift: bool, ctrl: bool, pick: &[([f64; 3], String)], dr: &oreworks::medan::Drape) {
        let now = ui.input(|i| i.time);
        let dbl = self.sp.klik_akhir.is_some_and(|(t, p)| now - t < 0.32 && p.distance(pos) < 6.0);
        self.sp.klik_akhir = Some((now, pos));
        let t = self.sp.alat;
        if t == "sel" {
            if ctrl {
                if let Some(Sel::F(i)) = self.sp.sel {
                    let Some(f) = self.proj.as_ref().and_then(|p| p.lap.pemetaan.fitur.get(i)).cloned() else { return };
                    let g = fm::fmk(&f.k).2;
                    if g != "pt" {
                        let mut pt = f.pts.clone();
                        if g == "poly" {
                            pt.push(pt[0]);
                        }
                        let (mut bi, mut bd, mut bt) = (0usize, 8f64, 0f64);
                        for k in 1..pt.len() {
                            let (a, b) = (self.sp_w2s(pt[k - 1]), self.sp_w2s(pt[k]));
                            let (d, tt) = sp::d_seg([pos.x as f64, pos.y as f64], [a.x as f64, a.y as f64], [b.x as f64, b.y as f64]);
                            if d < bd {
                                bd = d;
                                bi = k;
                                bt = tt;
                            }
                        }
                        if bi > 0 {
                            self.sp_catat();
                            let (a, b) = (pt[bi - 1], pt[bi]);
                            let mut np = f.pts.clone();
                            np.insert(bi, [a[0] + (b[0] - a[0]) * bt, a[1] + (b[1] - a[1]) * bt, a[2] + (b[2] - a[2]) * bt]);
                            self.sp_set_pts(i, np);
                            self.sp.pesan = "Titik disisipkan.".into();
                        }
                        return;
                    }
                }
            }
            self.sp.sel = self.sp_kena(pos);
            match self.sp.sel {
                Some(Sel::F(i)) => {
                    if let Some(q) = self.proj.as_ref().and_then(|p| p.lap.pemetaan.fitur.get(i)).and_then(|f| f.pts.first().copied()) {
                        self.sp_intip(q);
                    }
                }
                Some(Sel::S(i)) => {
                    if let Some(s) = self.stp_list().get(i) {
                        let q = [s.e, s.n, s.z];
                        self.sp_intip(q);
                    }
                }
                None => {}
            }
            return;
        }
        let (q, _) = self.sp_snap_at(pos, alt, shift, None, pick, dr);
        if !q[0].is_finite() {
            return;
        }
        match t {
            "sd" => self.sp_sd(q, f64::NAN),
            "ukur" => self.sp.meas.push(q),
            "wl" => {
                if self.sp.dinding {
                    return;
                }
                match self.sp.wpend.take() {
                    None => {
                        self.sp.wpend = Some(q);
                        self.sp.pesan = "Klik titik kedua garis dinding.".into();
                    }
                    Some(a) => {
                        let t = fm::fm_num(&self.sp.wt);
                        match Dinding::baru([a[0], a[1]], [q[0], q[1]], if t.is_finite() { t } else { 5.0 }) {
                            Some(w) => {
                                self.sp.wall = Some(w);
                                self.sp.v_wall = None;
                                self.sp_mode(true);
                                self.sp.pesan = format!("Muka dinding az {}°: titik yang diklik jatuh di bidang dinding; snap ke pick-up dalam tebal ±{} m.", fmt1(w.az), fmt1(w.t));
                            }
                            None => self.sp.pesan = "Garis dinding terlalu pendek.".into(),
                        }
                    }
                }
            }
            k if is_dig(k) => {
                if fm::fmk(k).2 == "pt" {
                    self.sp.cur = vec![q];
                    self.sp_selesai();
                    return;
                }
                if dbl && !self.sp.cur.is_empty() {
                    self.sp_selesai();
                    return;
                }
                if k == "pol" && self.sp.cur.len() > 2 && self.sp_w2s(self.sp.cur[0]).distance(pos) < 9.0 {
                    self.sp_selesai();
                    return;
                }
                self.sp.cur.push(q);
            }
            _ => {}
        }
    }

    fn sp_klik_kanan(&mut self, pos: Pos2) {
        if self.sp.alat == "sel" {
            if let Some(Sel::F(i)) = self.sp.sel {
                let Some(f) = self.proj.as_ref().and_then(|p| p.lap.pemetaan.fitur.get(i)).cloned() else { return };
                let min = match fm::fmk(&f.k).2 {
                    "poly" => 3,
                    "pt" => 1,
                    _ => 2,
                };
                if let Some(k) = self.sp_vtx(&f.pts, pos) {
                    if f.pts.len() > min {
                        self.sp_catat();
                        let mut np = f.pts.clone();
                        np.remove(k);
                        self.sp_set_pts(i, np);
                    }
                }
            }
            return;
        }
        if self.sp.cur.pop().is_none() {
            self.sp.meas.clear();
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn sp_gambar(&mut self, ui: &mut egui::Ui, r: Rect, pal: &[Color32; 6], p: &Arc<oreworks::model::Project>, o: [f64; 3], pick: &[([f64; 3], String)], dr: &oreworks::medan::Drape) {
        let Some(v) = self.sp.v() else { return };
        let pn = ui.painter_at(r);
        pn.rect_filled(r, 0.0, pal[0]);
        let plan = !self.sp.dinding;
        let wall = self.sp.wall().copied();
        let (w, h) = (r.width() as f64, r.height() as f64);
        let ke = |q: [f64; 3]| {
            let a = sp::w2s(&v, wall.as_ref(), w, h, q);
            Pos2::new(r.left() + a[0] as f32, r.top() + a[1] as f32)
        };
        let (a0, _) = sp::s2w(&v, None, w, h, 0.0, h);
        let (b0, _) = sp::s2w(&v, None, w, h, w, 0.0);
        let (vx0, vy0, vx1, vy1) = (a0[0], a0[1], b0[0], b0[1]);
        let garis = |pts: &[Pos2], c: Color32, wd: f32| {
            if pts.len() > 1 {
                pn.add(egui::Shape::line(pts.to_vec(), Stroke::new(wd, c)));
            }
        };
        let samar_on = self.sp.lay.samar;
        let samar = |vis: bool| if vis || !samar_on { 1.0 } else { 0.28 };
        // ortofoto
        if plan && self.sp.lay.orto {
            for (i, g) in p.lap.orto.iter().enumerate() {
                if !self.on_(Kunci::Orto(i)) || g.dihapus {
                    continue;
                }
                let Some(t) = self.sp_orto_tex(ui.ctx(), i) else { continue };
                let [a, d, b, e, c, f] = g.aff;
                let wd = |px: f64, py: f64| ke([a * px + b * py + c, d * px + e * py + f, 0.0]);
                let (gw, gh) = (g.w as f64, g.h as f64);
                let al = (g.op.min(1.0) * if self.sp.gelap { 0.7 } else { 0.85 } * 255.0) as u8;
                let tint = Color32::from_white_alpha(al);
                let mut m = egui::Mesh::with_texture(t.id());
                for (pp, uv) in [((-0.5, -0.5), (0.0, 0.0)), ((gw - 0.5, -0.5), (1.0, 0.0)), ((gw - 0.5, gh - 0.5), (1.0, 1.0)), ((-0.5, gh - 0.5), (0.0, 1.0))] {
                    m.vertices.push(egui::epaint::Vertex { pos: wd(pp.0, pp.1), uv: egui::pos2(uv.0, uv.1), color: tint });
                }
                m.add_triangle(0, 1, 2);
                m.add_triangle(0, 2, 3);
                pn.add(m);
            }
        }
        // grid
        if self.sp.grid {
            let st = sp::nice(90.0 / v.sc);
            let (xa, xb, ya, yb) = if plan { (vx0, vx1, vy0, vy1) } else {
                let (_, ua) = sp::s2w(&v, wall.as_ref(), w, h, 0.0, 0.0);
                let (_, ub) = sp::s2w(&v, wall.as_ref(), w, h, w, 0.0);
                (ua, ub, v.cy - h / 2.0 / v.sc, v.cy + h / 2.0 / v.sc)
            };
            let sx = |x: f64| r.left() + (w / 2.0 + (x - v.cx) * v.sc) as f32;
            let sy = |y: f64| r.top() + (h / 2.0 - (y - v.cy) * v.sc) as f32;
            let mut x = (xa / st).ceil() * st;
            while x <= xb {
                pn.line_segment([Pos2::new(sx(x), r.top()), Pos2::new(sx(x), r.bottom())], Stroke::new(1.0, pal[1]));
                teks(&pn, Pos2::new(sx(x) + 3.0, r.bottom() - 5.0), &format!("{}{}", if plan { "E " } else { "" }, ribu(x)), pal[5], 10.0, false, pal[0], egui::Align2::LEFT_BOTTOM);
                x += st;
            }
            let mut y = (ya / st).ceil() * st;
            while y <= yb {
                pn.line_segment([Pos2::new(r.left(), sy(y)), Pos2::new(r.right(), sy(y))], Stroke::new(1.0, pal[1]));
                teks(&pn, Pos2::new(r.left() + 4.0, sy(y) - 3.0), &format!("{}{}", if plan { "N " } else { "RL " }, ribu(y)), pal[5], 10.0, false, pal[0], egui::Align2::LEFT_BOTTOM);
                y += st;
            }
        }
        // kontur & desain pit
        if plan {
            if self.sp.lay.kontur {
                for (i, s) in p.permukaan.iter().enumerate() {
                    if s.jenis != oreworks::model::JenisPermukaan::Topo || !self.on_(Kunci::Permukaan(i)) {
                        continue;
                    }
                    let Some(k) = self.sp_kontur(i) else { continue };
                    let mj = k.d * 5.0;
                    let lab = v.sc * k.d > 6.0;
                    let mut n_lab = 0;
                    let mut seen: HashSet<(i64, i32, i32)> = HashSet::new();
                    for (z, l, bb) in &k.l {
                        if bb[2] < vx0 || bb[0] > vx1 || bb[3] < vy0 || bb[1] > vy1 {
                            continue;
                        }
                        let major = ((z / mj) - (z / mj).round()).abs() < 1e-6;
                        let inr = self.sp.rl_on && self.sp.rl.is_finite() && (z - self.sp.rl).abs() < k.d / 2.0;
                        let (c, wd) = if inr { (Color32::from_rgb(0xe8, 0x59, 0x0c), 2.0) } else if major { (pal[3], 1.3) } else { (pal[2], 0.8) };
                        let c = if self.sp.rl_on && !inr && self.sp.lay.samar { c.gamma_multiply(0.5) } else { c };
                        let pts: Vec<Pos2> = l.iter().map(|q| ke([q[0], q[1], 0.0])).collect();
                        garis(&pts, c, wd);
                        if lab && major && n_lab < 60 {
                            if let Some(q) = pts.iter().find(|q| r.shrink(20.0).contains(**q)) {
                                let key = ((z * 100.0) as i64, (q.x / 220.0) as i32, (q.y / 220.0) as i32);
                                if seen.insert(key) {
                                    n_lab += 1;
                                    teks(&pn, *q, &crate::fmt_angka(*z, 2).trim_end_matches('0').trim_end_matches(',').to_string(), pal[3], 10.0, false, pal[0], egui::Align2::CENTER_CENTER);
                                }
                            }
                        }
                    }
                }
            }
            if self.sp.lay.pit {
                for (i, s) in p.permukaan.iter().enumerate() {
                    if s.jenis != oreworks::model::JenisPermukaan::Pit || !self.on_(Kunci::Permukaan(i)) {
                        continue;
                    }
                    let c = Color32::from_rgb(s.warna[0], s.warna[1], s.warna[2]);
                    for l in &s.garis {
                        let z = l.iter().map(|q| q[2]).sum::<f64>() / l.len().max(1) as f64;
                        let inr = self.sp.rl_on && self.sp.rl.is_finite() && (z - self.sp.rl).abs() <= self.sp.rl_t;
                        let pts: Vec<Pos2> = l.iter().map(|q| ke(*q)).collect();
                        let c = if inr { Color32::from_rgb(0xe8, 0x59, 0x0c) } else if self.sp.rl_on && self.sp.lay.samar { c.gamma_multiply(0.45) } else { c };
                        garis(&pts, c, if inr { 2.0 } else { 1.4 });
                    }
                }
            }
        } else if let Some(wl) = wall {
            let (_, u0) = sp::s2w(&v, Some(&wl), w, h, 0.0, 0.0);
            let (_, u1) = sp::s2w(&v, Some(&wl), w, h, w, 0.0);
            let stp = (3.0 / v.sc).max(0.5);
            let prof = |f: &dyn Fn(f64, f64) -> f64, c: Color32, wd: f32| {
                let mut seg: Vec<Pos2> = vec![];
                let mut u = u0;
                while u <= u1 {
                    let e = wl.di(u);
                    let z = f(e[0], e[1]);
                    if z.is_finite() {
                        seg.push(ke([e[0], e[1], z]));
                    } else {
                        garis(&seg, c, wd);
                        seg.clear();
                    }
                    u += stp;
                }
                garis(&seg, c, wd);
            };
            if self.sp.lay.kontur {
                prof(&|e, n| dr.z_permukaan(e, n), Color32::from_rgb(0x8a, 0x6d, 0x3b), 2.0);
            }
            if self.sp.lay.pit {
                for m in &dr.pit {
                    prof(&|e, n| m.z(e, n), Color32::from_rgb(0xc0, 0x39, 0x2b), 1.6);
                }
            }
            teks(&pn, Pos2::new(r.left() + 10.0, r.bottom() - 20.0), &format!("◀ {}°  muka dinding  (tebal ±{} m)", fmt1(wl.az), fmt1(wl.t)), pal[5], 11.0, false, pal[0], egui::Align2::LEFT_BOTTOM);
        }
        // lubang bor
        if self.sp.lay.bor {
            let (gc, pdh) = (self.lp("gc"), self.lp("pdh"));
            let banyak = p.dataset.iter().map(|d| d.lubang.len()).sum::<usize>() > 400;
            for (di, d) in p.dataset.iter().enumerate() {
                if !self.tampil(Kunci::Dataset(di)) {
                    continue;
                }
                for hl in &d.lubang {
                    if hl.p.len() < 2 || !(if hl.src == "EKS" { pdh } else { gc }) || !self.fl.lolos(hl, &p.lap.kampanye, &self.kp_on) {
                        continue;
                    }
                    let ab: Vec<[f64; 3]> = hl.p.iter().map(|q| [q[0] + o[0], q[1] + o[1], q[2] + o[2]]).collect();
                    if plan {
                        let c = ab[0];
                        if c[0] < vx0 - 50.0 && ab.iter().all(|q| q[0] < vx0) || c[0] > vx1 + 50.0 && ab.iter().all(|q| q[0] > vx1) {
                            continue;
                        }
                        garis(&ab.iter().map(|q| ke(*q)).collect::<Vec<_>>(), Color32::from_rgb(0x7d, 0x87, 0x93).gamma_multiply(0.7), 1.0);
                        if self.sp.rl_on {
                            let mut seg = vec![];
                            for q in &ab {
                                if self.sp.in_rl(q[2]) {
                                    seg.push(ke(*q));
                                } else {
                                    garis(&seg, pal[4], 2.5);
                                    seg.clear();
                                }
                            }
                            garis(&seg, pal[4], 2.5);
                        }
                        let s = ke(c);
                        pn.circle(s, 3.2, Color32::WHITE, Stroke::new(1.3, pal[4]));
                        if v.sc > 1.2 && !banyak || v.sc > 4.0 {
                            teks(&pn, s + egui::vec2(5.0, -4.0), &hl.id, pal[5], 10.0, false, pal[0], egui::Align2::LEFT_BOTTOM);
                        }
                    } else {
                        let mut seg = vec![];
                        for q in &ab {
                            if self.sp.vis(*q) {
                                seg.push(ke(*q));
                            } else {
                                garis(&seg, Color32::from_rgb(0x3b, 0x46, 0x52), 2.2);
                                seg.clear();
                            }
                        }
                        garis(&seg, Color32::from_rgb(0x3b, 0x46, 0x52), 2.2);
                        if let Some(q) = ab.iter().find(|q| self.sp.vis(**q)) {
                            if v.sc > 1.0 {
                                teks(&pn, ke(*q) + egui::vec2(4.0, -4.0), &hl.id, pal[5], 10.0, false, pal[0], egui::Align2::LEFT_BOTTOM);
                            }
                        }
                    }
                }
            }
        }
        // pick-up
        if self.sp.lay.pick {
            let lab = v.sc > 2.2 || pick.len() < 60;
            let biru = Color32::from_rgb(0x2f, 0x7f, 0xd6);
            for (q, id) in pick {
                if self.sp.dinding && !self.sp.vis(*q) {
                    continue;
                }
                let s = ke(*q);
                if !r.expand(10.0).contains(s) {
                    continue;
                }
                let al = samar(self.sp.vis(*q));
                if al < 1.0 {
                    pn.circle_filled(s, 3.0, biru.gamma_multiply(al));
                } else {
                    pn.rect_filled(Rect::from_center_size(s, egui::vec2(5.0, 5.0)), 0.0, biru);
                }
                if lab && al > 0.5 {
                    teks(&pn, s + egui::vec2(5.0, -4.0), &format!("{id}{}", if v.sc > 5.0 { format!(" {}", fmt1(q[2])) } else { String::new() }), Color32::from_rgb(0x18, 0x5f, 0xa5), 10.0, false, pal[0], egui::Align2::LEFT_BOTTOM);
                }
            }
        }
        // fitur
        let sel = self.sp.sel;
        let seret_pts = match (&self.sp.seret, sel) {
            (Some(Seret { vtx: Some(_), pts, gerak: true, .. }), Some(Sel::F(i))) => Some((i, pts.clone())),
            _ => None,
        };
        if self.sp.lay.fit {
            let pm = &p.lap.pemetaan;
            for (i, f) in pm.fitur.iter().enumerate() {
                if !self.on_(Kunci::Fitur(i)) || f.pts.is_empty() {
                    continue;
                }
                let pts: &[[f64; 3]] = match &seret_pts {
                    Some((j, q)) if *j == i => q,
                    _ => &f.pts,
                };
                let (nm_k, g) = (fm::fmk(&f.k), fm::fmk(&f.k).2);
                let _ = nm_k;
                let cc = pm.warna(f);
                let col = Color32::from_rgb(cc[0], cc[1], cc[2]);
                let fv = if self.sp.dinding { pts.iter().any(|q| self.sp.vis(*q)) } else { !self.sp.rl_on || pts.iter().any(|q| self.sp.in_rl(q[2])) };
                let is_sel = sel == Some(Sel::F(i));
                if self.sp.dinding && !fv && !is_sel {
                    continue;
                }
                let al = samar(fv);
                let col = col.gamma_multiply(al);
                if g == "pt" {
                    let s = ke(pts[0]);
                    if f.k == "obs" {
                        pn.rect_filled(Rect::from_center_size(s, egui::vec2(14.0, 10.0)), 0.0, EMAS.gamma_multiply(al));
                        pn.circle_filled(s, 2.6, Color32::WHITE);
                    } else {
                        pn.circle(s, 5.5, col, Stroke::new(1.2, pal[4]));
                    }
                    if is_sel {
                        pn.circle_stroke(s, 10.0, Stroke::new(2.5, AKSEN));
                    }
                    if v.sc > 0.6 || is_sel {
                        let nm = if f.k == "grab" && !f.attr_s("sid").is_empty() { f.attr_s("sid") } else { f.nm.clone() };
                        teks(&pn, s + egui::vec2(8.0, 4.0), &nm, pal[4], 10.0, false, pal[0], egui::Align2::LEFT_CENTER);
                    }
                    continue;
                }
                let mut pp: Vec<Pos2> = pts.iter().map(|q| ke(*q)).collect();
                if g == "poly" {
                    // isi (earcut, mendukung cekung + lubang)
                    let luar: Vec<[f64; 2]> = pp.iter().map(|q| [q.x as f64, q.y as f64]).collect();
                    let lub: Vec<Vec<[f64; 2]>> = f.hol.iter().map(|hh| hh.iter().map(|q| { let s = ke(*q); [s.x as f64, s.y as f64] }).collect()).collect();
                    let idx = oreworks::scene_lapangan::earcut2(&luar, &lub);
                    let semua: Vec<Pos2> = luar.iter().chain(lub.iter().flatten()).map(|q| Pos2::new(q[0] as f32, q[1] as f32)).collect();
                    let op = if f.k == "pol" { pm.opasitas_poligon(f) } else { 0.22 };
                    let mut m = egui::Mesh::default();
                    let fc = Color32::from_rgb(cc[0], cc[1], cc[2]).gamma_multiply(op * al);
                    for q in &semua {
                        m.colored_vertex(*q, fc);
                    }
                    for t in idx.chunks(3) {
                        if t.len() == 3 {
                            m.add_triangle(t[0] as u32, t[1] as u32, t[2] as u32);
                        }
                    }
                    pn.add(m);
                    pp.push(pp[0]);
                }
                if is_sel {
                    garis(&pp, Color32::from_rgb(0x7f, 0xe0, 0xc4).gamma_multiply(0.7), if f.k == "vein" { 9.0 } else { 7.0 });
                }
                let wd = match f.k.as_str() {
                    "vein" => 3.5,
                    "kon" => 2.0,
                    "ch" => 4.0,
                    _ => 2.2,
                };
                let putus = (f.k == "sl" && f.attr_s("jenis").to_lowercase().contains("dugaan")) || (f.k == "kon" && f.attr_s("jenis").to_lowercase().contains("tidak pasti"));
                if putus {
                    pn.extend(egui::Shape::dashed_line(&pp, Stroke::new(wd, col), 8.0, 5.0));
                } else {
                    garis(&pp, col, wd);
                }
                for hh in &f.hol {
                    let mut q: Vec<Pos2> = hh.iter().map(|x| ke(*x)).collect();
                    if let Some(a) = q.first().copied() {
                        q.push(a);
                    }
                    garis(&q, col, 2.2);
                }
                if (f.k == "sl" || f.k == "vein") && plan && pts.len() > 1 {
                    let dd = fm::fm_num(&f.attr_s("dd"));
                    if dd.is_finite() && !f.attr_s("dd").is_empty() {
                        let m0 = (pts.len() - 1) / 2;
                        let (a, b) = (pts[m0], pts[(m0 + 1).min(pts.len() - 1)]);
                        let s2 = ke([(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0, 0.0]);
                        let t = dd.to_radians() as f32;
                        pn.line_segment([s2, s2 + egui::vec2(t.sin() * 9.0, -t.cos() * 9.0)], Stroke::new(2.0, col));
                        let dip = f.attr_s("dip");
                        if !dip.is_empty() {
                            teks(&pn, s2 + egui::vec2(t.sin() * 12.0, -t.cos() * 12.0 + 4.0), &dip, col, 10.0, true, pal[0], egui::Align2::CENTER_CENTER);
                        }
                    }
                }
                if is_sel {
                    for (k, q) in pts.iter().enumerate() {
                        let s = ke(*q);
                        pn.rect(Rect::from_center_size(s, egui::vec2(8.0, 8.0)), 0.0, if k == 0 { AKSEN } else { Color32::WHITE }, Stroke::new(1.6, AKSEN), egui::StrokeKind::Middle);
                    }
                }
                if v.sc > 0.5 || is_sel {
                    if g == "poly" {
                        let (a, b) = pts.iter().fold((0.0, 0.0), |m, q| (m.0 + q[0], m.1 + q[1]));
                        let n = pts.len() as f64;
                        let s = ke([a / n, b / n, pts[0][2]]);
                        let kd = f.kode();
                        teks(&pn, s, if kd.is_empty() { &f.nm } else { &kd }, col, 12.0, true, pal[0], egui::Align2::CENTER_CENTER);
                    } else {
                        teks(&pn, ke(pts[0]) + egui::vec2(6.0, -6.0), &f.nm, col, 11.0, true, pal[0], egui::Align2::LEFT_BOTTOM);
                    }
                }
            }
        }
        // titik strike / dip
        if self.sp.lay.stp {
            for (i, s) in self.stp_list().iter().enumerate() {
                if !s.on || !s.e.is_finite() {
                    continue;
                }
                let q = [s.e, s.n, s.z];
                if self.sp.dinding && !self.sp.vis(q) {
                    continue;
                }
                let c = ke(q);
                if !r.expand(20.0).contains(c) {
                    continue;
                }
                let col = c32(&s.warna()).gamma_multiply(samar(self.sp.vis(q)));
                let st = Stroke::new(2.4, col);
                match wall {
                    None => {
                        let a = ((s.dd - 90.0) % 360.0).to_radians() as f32;
                        let t = s.dd.to_radians() as f32;
                        pn.line_segment([c + egui::vec2(-a.sin() * 11.0, a.cos() * 11.0), c + egui::vec2(a.sin() * 11.0, -a.cos() * 11.0)], st);
                        pn.line_segment([c, c + egui::vec2(t.sin() * 7.0, -t.cos() * 7.0)], st);
                        teks(&pn, c + egui::vec2(t.sin() * 10.0 + 3.0, -t.cos() * 10.0 + 4.0), &format!("{}", s.dip.round()), col, 11.0, true, pal[0], egui::Align2::LEFT_CENTER);
                    }
                    Some(wl) => {
                        let ddr = s.dd.to_radians();
                        let dn = ddr.sin() * wl.ux + ddr.cos() * wl.uy;
                        let ad = (s.dip.to_radians().tan() * dn.abs()).atan() as f32;
                        let sg = if dn >= 0.0 { 1.0 } else { -1.0 };
                        pn.line_segment([c + egui::vec2(-ad.cos() * 12.0 * sg, -ad.sin() * 12.0), c + egui::vec2(ad.cos() * 12.0 * sg, ad.sin() * 12.0)], st);
                        teks(&pn, c + egui::vec2(8.0, -6.0), &format!("{}/{:03}", s.dip.round(), s.dd.round() as i64), col, 10.0, true, pal[0], egui::Align2::LEFT_BOTTOM);
                    }
                }
                if sel == Some(Sel::S(i)) {
                    pn.circle_stroke(c, 13.0, Stroke::new(2.5, AKSEN));
                }
            }
        }
        // digit berjalan
        let hp = self.sp.hov.as_ref().map(|x| x.0);
        if !self.sp.cur.is_empty() {
            let cc = c32(fm::fmk(self.sp.alat).3);
            let mut q: Vec<Pos2> = self.sp.cur.iter().map(|x| ke(*x)).collect();
            if let Some(hq) = hp {
                q.push(ke(hq));
            }
            if self.sp.alat == "pol" && q.len() > 2 {
                q.push(q[0]);
            }
            garis(&q, cc, 3.0);
            for x in &self.sp.cur {
                pn.rect(Rect::from_center_size(ke(*x), egui::vec2(7.0, 7.0)), 0.0, Color32::WHITE, Stroke::new(2.0, cc), egui::StrokeKind::Middle);
            }
        }
        if !self.sp.meas.is_empty() {
            let mut m = self.sp.meas.clone();
            if let Some(hq) = hp {
                m.push(hq);
            }
            let q: Vec<Pos2> = m.iter().map(|x| ke(*x)).collect();
            pn.extend(egui::Shape::dashed_line(&q, Stroke::new(2.0, EMAS), 6.0, 4.0));
            if let Some((l, ls, az, dz)) = sp::ukur(&m) {
                teks(&pn, *q.last().unwrap() + egui::vec2(10.0, 16.0), &format!("datar {} m · miring {} m · az {}° · Δz {} m", crate::fmt_angka(l, 2), crate::fmt_angka(ls, 2), fmt1(az), crate::fmt_angka(dz, 2)), Color32::from_rgb(0x8a, 0x5a, 0x12), 12.0, true, pal[0], egui::Align2::LEFT_CENTER);
            }
        }
        if let Some(a) = self.sp.wpend {
            let s = ke(a);
            pn.circle_stroke(s, 6.0, Stroke::new(2.0, EMAS));
            if let Some(hq) = hp {
                pn.extend(egui::Shape::dashed_line(&[s, ke(hq)], Stroke::new(2.0, EMAS), 8.0, 5.0));
            }
        }
        if let (true, Some(wl)) = (plan, self.sp.wall) {
            let (a, b) = (ke([wl.a[0], wl.a[1], 0.0]), ke([wl.b[0], wl.b[1], 0.0]));
            pn.extend(egui::Shape::dashed_line(&[a, b], Stroke::new(1.6, EMAS.gamma_multiply(0.8)), 10.0, 5.0));
            teks(&pn, b + egui::vec2(4.0, -4.0), "dinding", Color32::from_rgb(0x8a, 0x5a, 0x12), 10.0, false, pal[0], egui::Align2::LEFT_BOTTOM);
        }
        // snap
        if let Some((q, how)) = &self.sp.hov {
            if how != "bebas" && self.sp.alat != "sel" {
                let s = ke(*q);
                let st = Stroke::new(2.2, AKSEN);
                pn.circle_stroke(s, 8.0, st);
                pn.line_segment([s - egui::vec2(11.0, 0.0), s + egui::vec2(11.0, 0.0)], st);
                pn.line_segment([s - egui::vec2(0.0, 11.0), s + egui::vec2(0.0, 11.0)], st);
                teks(&pn, s + egui::vec2(12.0, -10.0), &format!("snap: {how}"), Color32::from_rgb(0x12, 0x6a, 0x58), 11.0, true, pal[0], egui::Align2::LEFT_BOTTOM);
            }
        }
        // utara & skala
        if plan {
            let t = Pos2::new(r.right() - 24.0, r.top() + 14.0);
            pn.add(egui::Shape::convex_polygon(vec![t, t + egui::vec2(-6.0, 16.0), t + egui::vec2(6.0, 16.0)], pal[4], Stroke::NONE));
            teks(&pn, t + egui::vec2(0.0, 26.0), "N", pal[4], 12.0, true, pal[0], egui::Align2::CENTER_CENTER);
        }
        let l = sp::nice(110.0 / v.sc);
        let px = (l * v.sc) as f32;
        pn.rect_filled(Rect::from_min_size(Pos2::new(r.right() - 16.0 - px, r.bottom() - 22.0), egui::vec2(px, 4.0)), 0.0, pal[4]);
        teks(&pn, Pos2::new(r.right() - 16.0, r.bottom() - 26.0), &format!("{} m", oreworks::bor::js_angka(l)), pal[4], 11.0, false, pal[0], egui::Align2::RIGHT_BOTTOM);
        teks(&pn, Pos2::new(r.right() - 16.0, r.bottom() - 6.0), &format!("skala layar ≈ 1 : {}", crate::fmt_ribu((3779.5 / v.sc).round() as usize)), pal[5], 10.0, false, pal[0], egui::Align2::RIGHT_BOTTOM);
        // petunjuk alat
        let tip = self.sp_petunjuk();
        if !tip.is_empty() {
            let g = pn.layout(tip, egui::FontId::proportional(12.0), Color32::from_rgb(0xed, 0xeb, 0xe6), (r.width() - 140.0).max(200.0));
            let b = Rect::from_min_size(r.min + egui::vec2(10.0, 8.0), g.size() + egui::vec2(18.0, 6.0));
            pn.rect_filled(b, 4.0, tema::gelap().gamma_multiply(0.94));
            pn.galley(b.min + egui::vec2(9.0, 3.0), g, Color32::WHITE);
        }
    }

    fn sp_petunjuk(&self) -> String {
        let t = self.sp.alat;
        if is_dig(t) {
            let g = fm::fmk(t).2;
            return format!(
                "Digit {} — {} · Alt = tanpa snap · Shift = ortho · seret latar = geser",
                fm::fmk(t).1.to_lowercase(),
                if g == "pt" { "klik lokasi".to_string() } else { format!("klik = titik · Enter / klik ganda = selesai · klik kanan = hapus titik terakhir{}", if g == "poly" { " · klik titik awal = tutup" } else { "" }) }
            );
        }
        match t {
            "sel" => "Pilih / ubah — klik fitur · seret titik · Ctrl+klik garis = sisip titik · klik kanan titik = hapus titik · Delete = hapus fitur · seret latar = geser peta".into(),
            "sd" => "Strike / dip — klik = titik baru · Ctrl+seret dari titik = strike ke arah seret (aturan tangan kanan: dip ke kanan) · dip & jenis di bilah atas".into(),
            "ukur" => "Ukur — klik titik demi titik: jarak datar, jarak miring, azimut, beda tinggi · klik kanan / Esc = ulang".into(),
            "wl" => "Garis dinding — di plan, klik dua titik sejajar dinding yang dipetakan; tampilan pindah ke Muka dinding".into(),
            _ => String::new(),
        }
    }

    /// panel kanan: daftar fitur + atribut
    fn sp_kanan(&mut self, ui: &mut egui::Ui) {
        let Some(p) = self.proj.clone() else { return };
        ui.horizontal(|ui| {
            ui.label(RichText::new("Fitur pemetaan").strong());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.small_button("◎").on_hover_text("Zoom ke fitur terpilih").clicked() {
                    match self.sp.sel {
                        Some(Sel::F(i)) => {
                            let q = p.lap.pemetaan.fitur.get(i).map(|f| f.pts.clone()).unwrap_or_default();
                            self.sp_tengah(&q);
                        }
                        Some(Sel::S(i)) => {
                            let q = self.stp_list().get(i).map(|s| vec![[s.e, s.n, s.z]]).unwrap_or_default();
                            self.sp_tengah(&q);
                        }
                        None => self.sp_pas(),
                    }
                }
            });
        });
        ui.horizontal(|ui| {
            ui.add(egui::TextEdit::singleline(&mut self.sp.q).desired_width(200.0).hint_text("Cari nama / layer / Sample_ID…"));
            if ui.add(egui::Button::new("Di layar").selected(self.sp.di_layar)).on_hover_text("Hanya fitur yang terlihat di peta").clicked() {
                self.sp.di_layar = !self.sp.di_layar;
            }
        });
        let tinggi = ui.available_height();
        let h_daftar = if self.sp.sel.is_some() { (tinggi * 0.45).max(120.0) } else { tinggi - 60.0 };
        let q = self.sp.q.to_lowercase();
        let r = self.sp.rect_cv;
        let di_layar = |pts: &[[f64; 3]], me: &App| !me.sp.di_layar || pts.iter().any(|x| r.contains(me.sp_w2s(*x)));
        let pm = &p.lap.pemetaan;
        let mut aksi_pilih: Option<Sel> = None;
        let mut on_ubah: Vec<(Vec<usize>, bool)> = vec![];
        let mut stp_on: Vec<(usize, bool)> = vec![];
        egui::ScrollArea::vertical().id_salt("sp-daftar").max_height(h_daftar).auto_shrink([false, true]).show(ui, |ui| {
            let mut ada = false;
            for (k, nm, _, c, _) in fm::FMK {
                let semua: Vec<usize> = pm.fitur.iter().enumerate().filter(|(_, f)| f.k == *k).map(|(i, _)| i).collect();
                if semua.is_empty() {
                    continue;
                }
                ada = true;
                let lolos: Vec<usize> = semua.iter().copied().filter(|&i| {
                    let f = &pm.fitur[i];
                    (q.is_empty() || format!("{} {} {} {}", f.nm, f.grup(), f.attr_s("sid"), f.attr_s("kode")).to_lowercase().contains(&q)) && di_layar(&f.pts, self)
                }).collect();
                let buka = !self.sp.tutup.contains(k);
                let on = semua.iter().any(|&i| self.on_(Kunci::Fitur(i)));
                ui.horizontal(|ui| {
                    if ui.small_button(if buka { "▾" } else { "▸" }).clicked() {
                        if buka { self.sp.tutup.insert(k.to_string()); } else { self.sp.tutup.remove(k); }
                    }
                    let mut v = on;
                    if ui.checkbox(&mut v, "").changed() {
                        on_ubah.push((semua.clone(), v));
                    }
                    ui.painter().circle_filled(ui.cursor().min + egui::vec2(4.0, 9.0), 4.0, tema::angkat(c32(c)));
                    ui.add_space(10.0);
                    ui.label(RichText::new(nm).strong());
                    ui.label(RichText::new(lolos.len().to_string()).small().color(tema::redup()));
                });
                if !buka {
                    continue;
                }
                let mut grup: Vec<(String, Vec<usize>)> = vec![];
                for &i in &lolos {
                    let g = pm.fitur[i].grup();
                    match grup.iter_mut().find(|x| x.0 == g) {
                        Some(x) => x.1.push(i),
                        None => grup.push((g, vec![i])),
                    }
                }
                for (g, fs) in grup {
                    let gk = format!("{k}|{g}");
                    let gb = !self.sp.tutup.contains(&gk) || fs.iter().any(|&i| self.sp.sel == Some(Sel::F(i)));
                    ui.horizontal(|ui| {
                        ui.add_space(14.0);
                        if ui.small_button(if gb { "▾" } else { "▸" }).clicked() {
                            if gb { self.sp.tutup.insert(gk.clone()); } else { self.sp.tutup.remove(&gk); }
                        }
                        let mut v = fs.iter().any(|&i| self.on_(Kunci::Fitur(i)));
                        if ui.checkbox(&mut v, "").changed() {
                            on_ubah.push((fs.clone(), v));
                        }
                        ui.label(&g);
                        ui.label(RichText::new(fs.len().to_string()).small().color(tema::redup()));
                    });
                    if !gb {
                        continue;
                    }
                    for i in fs {
                        let f = &pm.fitur[i];
                        let g = fm::fmk(&f.k).2;
                        let cc = pm.warna(f);
                        ui.horizontal(|ui| {
                            ui.add_space(32.0);
                            let mut v = self.on_(Kunci::Fitur(i));
                            if ui.checkbox(&mut v, "").changed() {
                                on_ubah.push((vec![i], v));
                            }
                            let pos = ui.cursor().min + egui::vec2(6.0, 9.0);
                            if g == "pt" {
                                ui.painter().circle_filled(pos, 4.0, Color32::from_rgb(cc[0], cc[1], cc[2]));
                            } else {
                                ui.painter().rect_filled(Rect::from_center_size(pos, egui::vec2(12.0, 3.0)), 1.0, Color32::from_rgb(cc[0], cc[1], cc[2]));
                            }
                            ui.add_space(14.0);
                            let nm = if f.k == "grab" && !f.attr_s("sid").is_empty() { f.attr_s("sid") } else { f.nm.clone() };
                            let ket = match g {
                                "pt" => format!("RL {}", fmt1(f.pts[0][2])),
                                "poly" => format!("{} m²", crate::fmt_ribu(fm_area(f) as usize)),
                                _ => format!("{} m", fmt1(fm_len(f))),
                            };
                            if ui.selectable_label(self.sp.sel == Some(Sel::F(i)), RichText::new(nm)).clicked() {
                                aksi_pilih = Some(Sel::F(i));
                            }
                            ui.label(RichText::new(ket).small().color(tema::redup()));
                        });
                    }
                }
            }
            let st = self.stp_list().to_vec();
            if !st.is_empty() {
                ada = true;
                let buka = !self.sp.tutup.contains("stp");
                let sl: Vec<usize> = (0..st.len()).filter(|&i| (q.is_empty() || format!("{} {}", st[i].nm, st[i].jenis).to_lowercase().contains(&q)) && di_layar(&[[st[i].e, st[i].n, st[i].z]], self)).collect();
                ui.horizontal(|ui| {
                    if ui.small_button(if buka { "▾" } else { "▸" }).clicked() {
                        if buka { self.sp.tutup.insert("stp".into()); } else { self.sp.tutup.remove("stp"); }
                    }
                    ui.label(RichText::new("Titik strike / dip").strong());
                    ui.label(RichText::new(sl.len().to_string()).small().color(tema::redup()));
                });
                if buka {
                    for i in sl.into_iter().take(500) {
                        let s = &st[i];
                        ui.horizontal(|ui| {
                            ui.add_space(14.0);
                            let mut v = s.on;
                            if ui.checkbox(&mut v, "").changed() {
                                stp_on.push((i, v));
                            }
                            ui.painter().circle_filled(ui.cursor().min + egui::vec2(4.0, 9.0), 4.0, tema::angkat(c32(&s.warna())));
                            ui.add_space(10.0);
                            if ui.selectable_label(self.sp.sel == Some(Sel::S(i)), format!("{} · {}", s.nm, s.jenis)).clicked() {
                                aksi_pilih = Some(Sel::S(i));
                            }
                            ui.label(RichText::new(s.fmt()).small().color(tema::redup()));
                        });
                    }
                }
            }
            if !ada {
                ui.label(RichText::new("Belum ada fitur. Pilih alat di kiri (1–8) lalu klik di peta.").color(tema::redup()));
            }
        });
        for (l, v) in on_ubah {
            for i in l {
                self.set_on(Kunci::Fitur(i), v);
            }
        }
        if !stp_on.is_empty() {
            if let Some(x) = self.stp_mut() {
                for (i, v) in stp_on {
                    if let Some(s) = x.get_mut(i) {
                        s.on = v;
                    }
                }
            }
            self.item.remove(&Kunci::Stp);
        }
        if let Some(s) = aksi_pilih {
            self.sp.sel = Some(s);
            let q = match s {
                Sel::F(i) => p.lap.pemetaan.fitur.get(i).map(|f| f.pts.clone()).unwrap_or_default(),
                Sel::S(i) => self.stp_list().get(i).map(|x| vec![[x.e, x.n, x.z]]).unwrap_or_default(),
            };
            self.sp_tengah(&q);
            if let Some(a) = q.first() {
                self.sp_intip(*a);
            }
        }
        ui.separator();
        egui::ScrollArea::vertical().id_salt("sp-atribut").auto_shrink([false, false]).show(ui, |ui| self.sp_atribut(ui));
    }

    /// panel atribut fitur / strike-dip terpilih
    fn sp_atribut(&mut self, ui: &mut egui::Ui) {
        let Some(p) = self.proj.clone() else { return };
        if self.sp.at_sel != self.sp.sel {
            self.sp.at_sel = self.sp.sel;
            self.sp.at.clear();
        }
        let Some(sel) = self.sp.sel else {
            ui.label(RichText::new("Atribut").strong());
            ui.label(RichText::new("Pilih fitur (alat V atau klik di daftar) untuk melihat & mengubah atributnya. Fitur baru otomatis terpilih.").small().color(tema::redup()));
            return;
        };
        let mut hapus = false;
        let mut lihat: Option<Vec<[f64; 3]>> = None;
        match sel {
            Sel::S(i) => {
                let Some(s) = self.stp_list().get(i).cloned() else { self.sp.sel = None; return };
                ui.label(RichText::new("Atribut · Strike / dip").strong());
                let mut ubah: Option<Stp> = None;
                egui::Grid::new("sp-at-s").num_columns(2).spacing([8.0, 4.0]).show(ui, |ui| {
                    let isi = |ui: &mut egui::Ui, kunci: &str, label: &str, awal: String, at: &mut HashMap<String, String>| -> Option<String> {
                        ui.label(label);
                        let t = at.entry(kunci.to_string()).or_insert(awal);
                        let r = ui.add(egui::TextEdit::singleline(t).desired_width(140.0));
                        ui.end_row();
                        (r.lost_focus()).then(|| t.clone())
                    };
                    let at = &mut self.sp.at;
                    if let Some(v) = isi(ui, "nm", "Nama", s.nm.clone(), at) {
                        if v != s.nm {
                            let mut x = s.clone();
                            x.nm = v;
                            ubah = Some(x);
                        }
                    }
                    ui.label("Jenis");
                    let mut j = s.jenis.clone();
                    egui::ComboBox::from_id_salt("sp-at-jenis").selected_text(j.clone()).width(130.0).show_ui(ui, |ui| {
                        for x in oreworks::struktur::JENIS_VEIN.iter().chain(oreworks::struktur::JENIS_GEO.iter()) {
                            ui.selectable_value(&mut j, x.to_string(), *x);
                        }
                    });
                    ui.end_row();
                    if j != s.jenis {
                        let mut x = s.clone();
                        x.jenis = j;
                        ubah = Some(x);
                    }
                    if let Some(v) = isi(ui, "dip", "Dip", fmt1(s.dip).replace(',', "."), at) {
                        let d = fm::fm_num(&v);
                        if d.is_finite() && (d - s.dip).abs() > 1e-9 {
                            let mut x = s.clone();
                            x.dip = d.clamp(0.0, 90.0);
                            ubah = Some(x);
                        }
                    }
                    if let Some(v) = isi(ui, "dd", "Dip direction", fmt1(s.dd).replace(',', "."), at) {
                        let d = fm::fm_num(&v);
                        if d.is_finite() && (d - s.dd).abs() > 1e-9 {
                            let mut x = s.clone();
                            x.dd = d.rem_euclid(360.0);
                            ubah = Some(x);
                        }
                    }
                    ui.label("Strike (RHR)");
                    ui.label(format!("{}°", fmt1((s.dd + 270.0) % 360.0)));
                    ui.end_row();
                    ui.label("Kelompok");
                    let mut k = s.kat.clone();
                    egui::ComboBox::from_id_salt("sp-at-kat").selected_text(if k == "vein" { "Struktur vein" } else { "Struktur geologi" }).width(130.0).show_ui(ui, |ui| {
                        ui.selectable_value(&mut k, "geologi".to_string(), "Struktur geologi");
                        ui.selectable_value(&mut k, "vein".to_string(), "Struktur vein");
                    });
                    ui.end_row();
                    if k != s.kat {
                        let mut x = s.clone();
                        x.kat = k;
                        ubah = Some(x);
                    }
                    let at = &mut self.sp.at;
                    if let Some(v) = isi(ui, "ket", "Keterangan", s.ket.clone(), at) {
                        if v != s.ket {
                            let mut x = s.clone();
                            x.ket = v;
                            ubah = Some(x);
                        }
                    }
                    ui.label("Posisi");
                    ui.label(RichText::new(format!("E {} · N {} · RL {}", fmt1(s.e), fmt1(s.n), fmt1(s.z))).small());
                    ui.end_row();
                });
                if let Some(x) = ubah {
                    self.sp_catat();
                    if let Some(l) = self.stp_mut() {
                        if let Some(y) = l.get_mut(i) {
                            *y = x;
                        }
                    }
                    self.item.remove(&Kunci::Stp);
                }
                ui.horizontal(|ui| {
                    if ui.button("⌖ Lihat di 3D").clicked() {
                        lihat = Some(vec![[s.e, s.n, s.z]]);
                    }
                    if ui.button("✕ Hapus").clicked() {
                        hapus = true;
                    }
                });
            }
            Sel::F(i) => {
                let Some(f) = p.lap.pemetaan.fitur.get(i).cloned() else { self.sp.sel = None; return };
                let fj = self.fm_f().get(i).cloned().unwrap_or(J::Null);
                let kk = fm::fmk(&f.k);
                ui.label(RichText::new(format!("Atribut · {}", kk.1)).strong());
                let mut set: Vec<(String, J)> = vec![];
                egui::Grid::new("sp-at-f").num_columns(2).spacing([8.0, 4.0]).show(ui, |ui| {
                    ui.label("Nama / ID");
                    let t = self.sp.at.entry("__nm".into()).or_insert(f.nm.clone());
                    if ui.add(egui::TextEdit::singleline(t).desired_width(140.0)).lost_focus() && t.trim() != f.nm && !t.trim().is_empty() {
                        set.push(("__nm".into(), json!(t.trim())));
                    }
                    ui.end_row();
                    for (k, l, isian) in fm::fmatt(&f.k) {
                        ui.label(*l);
                        let awal = oreworks::plan::teks(&fj["a"][*k]);
                        match isian {
                            fm::Isian::Pilih(o) => {
                                let mut v = awal.clone();
                                egui::ComboBox::from_id_salt(("sp-at", *k)).selected_text(v.clone()).width(130.0).show_ui(ui, |ui| {
                                    ui.selectable_value(&mut v, String::new(), "");
                                    for x in o.iter() {
                                        ui.selectable_value(&mut v, x.to_string(), *x);
                                    }
                                });
                                if v != awal {
                                    set.push((k.to_string(), json!(v)));
                                }
                            }
                            _ => {
                                let t = self.sp.at.entry(k.to_string()).or_insert(awal.clone());
                                if ui.add(egui::TextEdit::singleline(t).desired_width(140.0)).lost_focus() && *t != awal {
                                    let v = if *isian == fm::Isian::Angka { if t.trim().is_empty() { json!("") } else { fm::jn(fm::fm_num(t)) } } else { json!(t.clone()) };
                                    set.push((k.to_string(), v));
                                }
                            }
                        }
                        ui.end_row();
                    }
                    ui.label("Ukuran");
                    let g = kk.2;
                    ui.label(RichText::new(match g {
                        "pt" => "titik".to_string(),
                        "poly" => format!("luas {} m² · keliling {} m", crate::fmt_ribu(fm_area(&f) as usize), fmt1(fm_len(&f))),
                        _ => format!("panjang {} m · {} titik", fmt1(fm_len(&f)), f.pts.len()),
                    }).small());
                    ui.end_row();
                    let z: Vec<f64> = f.pts.iter().map(|q| q[2]).filter(|x| x.is_finite()).collect();
                    ui.label("RL");
                    ui.label(RichText::new(if z.is_empty() { "–".into() } else { format!("{} – {}", fmt1(z.iter().cloned().fold(f64::MAX, f64::min)), fmt1(z.iter().cloned().fold(f64::MIN, f64::max))) }).small());
                    ui.end_row();
                    if f.k == "ch" {
                        ui.label("Interval");
                        ui.label(RichText::new(format!("{} sampel (ubah di Editor lengkap)", fj["iv"].as_array().map(|a| a.len()).unwrap_or(0))).small());
                        ui.end_row();
                    }
                });
                if !set.is_empty() {
                    self.sp_catat();
                    self.fm_ubah(|j| {
                        if let Some(x) = j["F"].get_mut(i) {
                            for (k, v) in set {
                                if k == "__nm" {
                                    x["nm"] = v;
                                } else {
                                    x["a"][k.as_str()] = v;
                                }
                            }
                        }
                    });
                    self.sp.at.clear();
                }
                ui.horizontal_wrapped(|ui| {
                    if kk.2 != "pt" {
                        if ui.button("⇄ Balik arah").on_hover_text("Balik urutan titik").clicked() {
                            self.sp_catat();
                            self.fm_ubah(|j| {
                                if let Some(x) = j["F"].get_mut(i) {
                                    fm::balik(x);
                                }
                            });
                        }
                        if ui.button("⛰ Ikuti topografi").on_hover_text("Sisipkan titik tiap ±1 m dan tempelkan ke topografi").clicked() {
                            self.sp_catat();
                            let dr = self.drape_sekarang();
                            let mut hasil = (0, 0);
                            self.fm_ubah(|j| {
                                if let Some(x) = j["F"].get_mut(i) {
                                    hasil = fm::ikuti_topo(x, 1.0, &|e, n| dr.z_permukaan(e, n));
                                }
                            });
                            self.sp.pesan = format!("+{} titik mengikuti topografi{}.", hasil.0, if hasil.1 > 0 { format!(" ({} di luar topografi)", hasil.1) } else { String::new() });
                        }
                    }
                    if f.k == "sl" && ui.button("⇨ Jadikan bidang").on_hover_text("Jadikan bidang struktur (menu Struktur) dari jejak ini").clicked() {
                        self.st_jejak(Some(f.id));
                        self.sp.pesan = self.st.jj_pesan.clone();
                    }
                    if ui.button("✎ Editor lengkap").on_hover_text("Jendela atribut lengkap (interval channel, kadar, warna, foto)").clicked() {
                        self.fm_buka_atribut(i);
                    }
                    if ui.button("⌖ Lihat di 3D").clicked() {
                        lihat = Some(f.pts.clone());
                    }
                    if ui.button("✕ Hapus").clicked() {
                        hapus = true;
                    }
                });
            }
        }
        if hapus {
            self.sp_hapus_sel();
        }
        if let Some(q) = lihat {
            self.sp_buka(false);
            self.fm_zoom(&q);
        }
    }
}

fn fm_len(f: &oreworks::lapangan::Fitur) -> f64 {
    let mut p = f.pts.clone();
    if fm::fmk(&f.k).2 == "poly" && !p.is_empty() {
        p.push(p[0]);
    }
    p.windows(2).map(|w| (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1])).sum()
}

fn fm_area(f: &oreworks::lapangan::Fitur) -> f64 {
    let p = &f.pts;
    let n = p.len();
    if n < 3 {
        return 0.0;
    }
    let mut a = 0.0;
    for i in 0..n {
        let (x, y) = (p[i], p[(i + 1) % n]);
        a += x[0] * y[1] - y[0] * x[1];
    }
    (a / 2.0).abs()
}
