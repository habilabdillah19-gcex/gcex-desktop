//! Pemutar langkah **Demo Studio Pemetaan** (HTML `skPeta`): impor pick-up & ortofoto simulasi, lalu Studio
//! Pemetaan dijalankan dengan aksi aslinya (alat, titik demi titik, Enter, Pilih, seret + urungkan, garis dinding).

use crate::ui_studio_peta::Sel;
use crate::App;
use oreworks::demo::{ease, Aksi, Sistem};
use oreworks::demo_peta as dp;
use oreworks::studio_peta as sp;
use serde_json::json;

/// jeda antar-klik titik (ms, jam virtual)
const JEDA: f64 = 300.0;

impl App {
    fn dm_geo(&mut self, y: &Sistem) -> dp::Geo {
        *self.dm.pg.get_or_insert_with(|| dp::geo(y))
    }

    /// RL titik seperti klik di studio (topografi / pick-up / RL tetap); vein menempel ke pick-up ≤ 3 m
    fn dm_titik3(&self, p: &[[f64; 2]], snap: bool) -> Vec<[f64; 3]> {
        let pick = self.sp_pick();
        let dr = self.drape_sekarang();
        p.iter()
            .map(|q| {
                if snap {
                    if let Some((r, _)) = pick.iter().map(|(r, _)| (r, (r[0] - q[0]).hypot(r[1] - q[1]))).filter(|x| x.1 < 3.0).min_by(|a, b| a.1.total_cmp(&b.1)) {
                        return *r;
                    }
                }
                [q[0], q[1], self.sp_z(q[0], q[1], &pick, &dr)]
            })
            .collect()
    }

    /// titik antrean berikutnya ke garis yang sedang didigit (tiap `JEDA` ms); true = antrean habis
    fn dm_klik_antre(&mut self) -> bool {
        if self.dm.antre.is_empty() {
            return true;
        }
        if self.dm_tunggu(JEDA) {
            let p = self.dm.antre.remove(0);
            self.sp.hov = Some((p, "demo".into()));
            match self.sp.alat {
                "sd" => self.sp_sd(p, f64::NAN),
                k if oreworks::pemetaan::fmk(k).2 == "pt" => {
                    self.sp.cur = vec![p];
                    self.sp_selesai();
                }
                _ => self.sp.cur.push(p),
            }
            self.dm.ta = self.dm.t;
            self.kotor = true;
        }
        false
    }

    pub(crate) fn dm_peta(&mut self, aksi: &Aksi, y: &Sistem) -> bool {
        let g = self.dm_geo(y);
        match *aksi {
            Aksi::PetaPickup => match self.dm.fase {
                0 => {
                    let dr = self.drape_sekarang();
                    let t = dp::csv_pickup(&g, &|e, n| dr.z_permukaan(e, n));
                    let dir = std::env::temp_dir().join("oreworks-demo");
                    let _ = std::fs::create_dir_all(&dir);
                    let f = dir.join("demo_pickup_vein.csv");
                    if std::fs::write(&f, t).is_ok() {
                        self.fm_impor_pf_dari(vec![f]);
                    }
                    self.dm_fase();
                    false
                }
                _ => self.dm_tunggu(500.0),
            },
            Aksi::PetaOrto => match self.dm.fase {
                0 => {
                    let dr = self.drape_sekarang();
                    let (w, h, px, aff) = dp::orto_bayang(&g, &|e, n| dr.z_permukaan(e, n));
                    if let Some(im) = image::RgbaImage::from_raw(w, h, px) {
                        let src = oreworks::orto::src_jpeg(&im).unwrap_or_default();
                        let c = oreworks::orto::Citra { nm: "demo_ortofoto.png".into(), w, h, aff, rgba: im, full: None, note: String::new(), gt: None, alpha: false };
                        self.tambah_orto(c, src);
                        self.perlu_pas = false;
                    }
                    self.dm_fase();
                    false
                }
                _ => self.dm_tunggu(600.0),
            },
            Aksi::PetaBuka => match self.dm.fase {
                0 => {
                    self.sp_buka(true);
                    self.dm_fase();
                    false
                }
                1 => {
                    if self.dm_tunggu(300.0) && self.sp.rect_cv.width() > 10.0 {
                        let mut p = Vec::new();
                        let mut t = -g.l;
                        while t <= g.l {
                            p.push(g.at(t, 0.0));
                            t += 10.0;
                        }
                        let r = self.sp.rect_cv;
                        self.sp.v_plan = sp::pas(&p, r.width() as f64, r.height() as f64, 1.9, 20.0);
                        self.dm_fase();
                    }
                    false
                }
                _ => self.dm_tunggu(500.0),
            },
            Aksi::PetaLatar => match self.dm.fase {
                0 => {
                    self.sp.latar = true;
                    self.dm_fase();
                    false
                }
                1 => {
                    if self.dm_tunggu(2200.0) {
                        self.sp.latar = false;
                        self.dm_fase();
                    }
                    false
                }
                _ => true,
            },
            Aksi::PetaRl => {
                if self.dm.fase == 0 {
                    self.sp.zsrc = 0;
                    self.sp.layer = "VN_Demo".into();
                    self.dm_fase();
                }
                self.dm_tunggu(400.0)
            }
            Aksi::PetaDigit(k) => match self.dm.fase {
                0 => {
                    if k == "sd" {
                        self.sp.sdj = "Vein".into();
                        self.sp.dip = "68".into();
                        self.sp.stk = format!("{}", g.az.round());
                    }
                    self.sp_alat(k);
                    let pts = dp::titik(&g, k);
                    self.dm.antre = self.dm_titik3(&pts, k == "vein");
                    if k == "sd" {
                        // titik kedua 14 m sepanjang jurus, RL sama (HTML)
                        if let [a, b] = self.dm.antre[..] {
                            self.dm.antre[1] = [b[0], b[1], a[2]];
                        }
                    }
                    self.dm_fase();
                    false
                }
                1 => {
                    if self.dm_klik_antre() {
                        self.dm_fase();
                    }
                    false
                }
                2 => {
                    if self.dm_tunggu(JEDA) {
                        if !self.sp.cur.is_empty() {
                            // Enter (garis) / klik titik pertama (poligon)
                            self.sp_selesai();
                            if k == "vein" {
                                self.dm.fv = match self.sp.sel {
                                    Some(Sel::F(i)) => Some(i),
                                    _ => None,
                                };
                            }
                        }
                        self.sp.hov = None;
                        self.dm_fase();
                    }
                    false
                }
                _ => self.dm_tunggu(450.0),
            },
            Aksi::PetaPilih => match self.dm.fase {
                0 => {
                    self.sp_alat("sel");
                    self.dm_fase();
                    false
                }
                1 => {
                    if self.dm_tunggu(500.0) {
                        self.sp.sel = self.dm.fv.map(Sel::F);
                        self.dm_fase();
                    }
                    false
                }
                f @ 2..=4 => {
                    if self.dm_tunggu(500.0) {
                        if let Some(i) = self.dm.fv {
                            let (k, v) = [("tebal", json!(1.2)), ("dip", json!(68)), ("dd", json!(((g.az + 90.0) % 360.0).round()))][f - 2].clone();
                            self.sp_catat();
                            self.fm_ubah(|j| {
                                if let Some(x) = j["F"].get_mut(i) {
                                    x["a"][k] = v;
                                }
                            });
                            self.sp.at.clear();
                            self.sp.at_sel = None;
                        }
                        self.dm_fase();
                    }
                    false
                }
                _ => self.dm_tunggu(400.0),
            },
            Aksi::PetaSeret => {
                let Some(i) = self.dm.fv else { return true };
                match self.dm.fase {
                    0 => {
                        self.dm.asal = self.proj.as_ref().and_then(|p| p.lap.pemetaan.fitur.get(i)).map(|f| f.pts.clone()).unwrap_or_default();
                        if self.dm.asal.len() < 2 {
                            return true;
                        }
                        self.sp_catat();
                        self.dm_fase();
                        false
                    }
                    1 => {
                        let p = if self.dm.lompat { 1.0 } else { ((self.dm.t - self.dm.ta) / 900.0).clamp(0.0, 1.0) };
                        let e = ease(p);
                        let mut q = self.dm.asal.clone();
                        q[1][0] += g.n[0] * 8.0 * e;
                        q[1][1] += g.n[1] * 8.0 * e;
                        self.sp.hov = Some((q[1], "demo".into()));
                        self.sp_set_pts(i, q);
                        if p >= 1.0 {
                            self.dm_fase();
                        }
                        false
                    }
                    2 => {
                        if self.dm_tunggu(700.0) {
                            self.sp_urung();
                            self.sp.hov = None;
                            self.dm_fase();
                        }
                        false
                    }
                    _ => self.dm_tunggu(700.0),
                }
            }
            Aksi::PetaDinding => match self.dm.fase {
                0 => {
                    self.sp_alat("wl");
                    self.sp.wt = "8".into();
                    self.dm.antre = self.dm_titik3(&dp::titik(&g, "wl"), false);
                    self.dm_fase();
                    false
                }
                1 => {
                    if self.dm_tunggu(JEDA) {
                        self.sp.wpend = Some(self.dm.antre[0]);
                        self.sp.hov = Some((self.dm.antre[0], "demo".into()));
                        self.dm_fase();
                    }
                    false
                }
                2 => {
                    if self.dm_tunggu(JEDA) {
                        let (a, b) = (self.dm.antre[0], self.dm.antre[1]);
                        self.sp.wpend = None;
                        self.sp.hov = None;
                        if let Some(w) = sp::Dinding::baru([a[0], a[1]], [b[0], b[1]], 8.0) {
                            self.sp.wall = Some(w);
                            self.sp.v_wall = None;
                            self.sp_mode(true);
                        }
                        self.dm.antre.clear();
                        self.dm_fase();
                    }
                    false
                }
                _ => self.dm_tunggu(900.0),
            },
            Aksi::PetaDigitDinding => match self.dm.fase {
                0 => {
                    self.sp_alat("kon");
                    let dr = self.drape_sekarang();
                    self.dm.antre = dp::titik_dinding(&g).into_iter().map(|(q, d)| [q[0], q[1], dr.z_permukaan(q[0], q[1]) - d]).filter(|q| q[2].is_finite()).collect();
                    self.dm_fase();
                    false
                }
                1 => {
                    if self.dm_tunggu(400.0) {
                        self.dm_fase();
                    }
                    false
                }
                2 => {
                    if self.dm_klik_antre() {
                        self.dm_fase();
                    }
                    false
                }
                3 => {
                    if self.dm_tunggu(JEDA) {
                        if self.sp.cur.len() >= 2 {
                            self.sp_selesai();
                        }
                        self.sp.hov = None;
                        self.dm_fase();
                    }
                    false
                }
                _ => self.dm_tunggu(450.0),
            },
            Aksi::PetaPlan => {
                if self.dm.fase == 0 {
                    self.sp_mode(false);
                    self.sp_alat("sel");
                    self.dm_fase();
                }
                self.dm_tunggu(900.0)
            }
            Aksi::PetaHasil => match self.dm.fase {
                0 => {
                    if self.dm_tunggu(600.0) {
                        self.sp_buka(false);
                        self.dm_fase();
                    }
                    false
                }
                1 => {
                    let Some(p) = self.proj.clone() else { return true };
                    let o = p.origin;
                    let (mut a, mut b) = (glam::Vec3::splat(f32::INFINITY), glam::Vec3::splat(f32::NEG_INFINITY));
                    for q in p.lap.pemetaan.fitur.iter().flat_map(|f| f.pts.iter()).filter(|q| q[2].is_finite()) {
                        let v = glam::Vec3::new((q[0] - o[0]) as f32, (q[1] - o[1]) as f32, (q[2] - o[2]) as f32);
                        a = a.min(v);
                        b = b.max(v);
                    }
                    if a.x.is_finite() {
                        self.dm_kamera(a, b, "sse", 1800.0, 1.05);
                    }
                    self.dm_fase();
                    false
                }
                2 => {
                    if self.dm.kam.is_none() {
                        self.dm.putar = Some((self.kam.azimut, 60.0, self.dm.t, 6000.0));
                        self.dm_fase();
                    }
                    false
                }
                _ => self.dm.putar.is_none(),
            },
            _ => true,
        }
    }
}

impl App {
    /// wireframe yang ikut analisis (bukan solid Studio, belum dihapus): (indeks, nama)
    fn dm_wf(&self) -> Vec<(usize, String)> {
        self.proj.as_ref().map(|p| p.wireframe.iter().enumerate().filter(|(_, w)| !w.dihapus && w.ms.is_none()).map(|(i, w)| (i, w.nm.clone())).collect()).unwrap_or_default()
    }

    /// pemutar **Demo Analisis & folder Project Tree** (HTML `skAna`)
    pub(crate) fn dm_ana(&mut self, aksi: &Aksi, y: &Sistem) -> bool {
        use crate::ui_analisis::Tab;
        match *aksi {
            Aksi::AnaWf => match self.dm.fase {
                0 => {
                    if let Some(arc) = self.proj.as_mut() {
                        let p = std::sync::Arc::make_mut(arc);
                        let mut baru = Vec::new();
                        for (k, a) in y.akt.iter().enumerate() {
                            let c = crate::ui_demo::PAL[k % 6];
                            let h = |i: usize| u8::from_str_radix(&c[i..i + 2], 16).unwrap_or(128);
                            p.wireframe.push(oreworks::model::Wireframe {
                                nm: format!("Vein {} (simulasi)", a.k),
                                on: true,
                                warna: [h(1), h(3), h(5)],
                                opasitas: 0.45,
                                v: a.absolut(y.e0, y.n0),
                                t: a.t.clone(),
                                dom: Some(a.k.clone()),
                                use_dom: None,
                                dihapus: false,
                                ganti: 0,
                                ms: None,
                                im: None,
                            });
                            baru.push(p.wireframe.len() - 1);
                        }
                        for i in baru {
                            self.set_on(crate::Kunci::Wireframe(i), true);
                        }
                    }
                    self.dm.putar = Some((self.kam.azimut, 60.0, self.dm.t, 5000.0));
                    self.dm_fase();
                    false
                }
                _ => self.dm.putar.is_none(),
            },
            Aksi::AnaPohon => {
                if self.dm.fase == 0 {
                    self.panel_kiri = true;
                    self.dm_fase();
                }
                self.dm_tunggu(500.0)
            }
            Aksi::AnaFolder => {
                if self.dm.fase == 0 {
                    if self.dm_tunggu(700.0) {
                        let id = self.pf.baru("wi", dp::FOLDER_ANA, None);
                        self.pesan = format!("Folder \"{}\" dibuat di kelompok Wireframe.", dp::FOLDER_ANA);
                        self.dm.fid = Some(id);
                        self.dm_fase();
                    }
                    return false;
                }
                true
            }
            Aksi::AnaPindah => {
                let Some(fid) = self.dm.fid.clone() else { return true };
                let w = self.dm_wf();
                let n = w.len().saturating_sub(1).max(1).min(w.len());
                let k = self.dm.fase;
                if k < n {
                    if self.dm_tunggu(450.0) {
                        self.pf.pindah_objek(&format!("wi:{}", w[k].1), Some(&fid));
                        self.pesan = format!("{} → folder \"{}\"", w[k].1, dp::FOLDER_ANA);
                        self.dm_fase();
                    }
                    return false;
                }
                self.dm_tunggu(350.0)
            }
            Aksi::AnaAktif => {
                if self.dm.fase == 0 {
                    if let Some(f) = self.dm.fid.clone() {
                        self.pf.act.insert("wi".into(), f);
                    }
                    self.pesan = format!("Folder aktif: Wireframe / {}", dp::FOLDER_ANA);
                    self.dm_fase();
                }
                self.dm_tunggu(700.0)
            }
            Aksi::AnaMenu => self.dm_tunggu(1600.0),
            Aksi::AnaTab(t) => {
                if self.dm.fase == 0 {
                    self.an.buka = true;
                    self.an.tab = match t {
                        "gd" => Tab::Gd,
                        "jn" => Tab::Jn,
                        "ls" => Tab::Ls,
                        "env" => Tab::Env,
                        "si" => Tab::Si,
                        "op" => Tab::Op,
                        "pt" => Tab::Pt,
                        _ => Tab::Sum,
                    };
                    match t {
                        "si" => self.si_hitung(),
                        "op" => self.op_hitung(),
                        "pt" => self.pt_hitung(),
                        _ => {}
                    }
                    self.dm_fase();
                }
                self.dm_tunggu(900.0)
            }
            Aksi::AnaDom => match self.dm.fase {
                0 => {
                    self.an.tab = Tab::Gd;
                    if let Some(d) = self.an.ic.first().map(|x| x.0.clone()) {
                        self.an.dom = d;
                    }
                    self.dm_fase();
                    false
                }
                1 => {
                    if self.dm_tunggu(1800.0) {
                        self.an.dom.clear();
                        self.dm_fase();
                    }
                    false
                }
                _ => true,
            },
            Aksi::AnaLabel => self.dm_tunggu(1200.0),
            Aksi::AnaLepas => {
                if self.dm.fase == 0 {
                    self.an.tab = Tab::Sum;
                    self.pf.act.remove("wi");
                    self.pesan = "Folder aktif dilepas: analisis memakai semua wireframe.".into();
                    self.dm_fase();
                }
                self.dm_tunggu(1500.0)
            }
            _ => true,
        }
    }
}

impl App {
    /// pemutar **Demo Implisit** (HTML `DM.skImp`)
    pub(crate) fn dm_imp(&mut self, aksi: &Aksi, y: &Sistem) -> bool {
        use crate::ui_implisit::ModeIm;
        use crate::TabVp;
        use oreworks::penampang::Mode;
        match *aksi {
            Aksi::ImBuka => match self.dm.fase {
                0 => {
                    self.dm_sayatan(0, 0);
                    self.pn.q.t = 10.0;
                    self.pn.q.st = 20.0;
                    self.pn.siap = true;
                    self.dm_fase();
                    false
                }
                1 => {
                    if self.dm_tunggu(700.0) {
                        self.im.buka = true;
                        self.tab_vp = TabVp::Penampang;
                        self.dm_fase();
                    }
                    false
                }
                _ => self.dm_tunggu(1200.0),
            },
            Aksi::ImTampilan => {
                let f = self.dm.fase;
                if f < 3 {
                    if self.dm_tunggu(1300.0) {
                        match f {
                            0 => {
                                self.tab_vp = TabVp::Tiga;
                                self.belah = true;
                            }
                            1 => self.belah = false,
                            _ => self.tab_vp = TabVp::Penampang,
                        }
                        self.kotor = true;
                        self.dm_fase();
                    }
                    return false;
                }
                true
            }
            Aksi::ImFlagKolom => {
                if self.dm.fase == 0 {
                    if self.dm_tunggu(900.0) {
                        let n = self.im_demo_flag("Vein_Type", &[]);
                        self.pesan = format!("Flag dari kolom Vein_Type: {n} domain.");
                        self.dm_fase();
                    }
                    return false;
                }
                self.dm_tunggu(900.0)
            }
            Aksi::ImFlag => match self.dm.fase {
                0 => {
                    if self.im.mode != Some(ModeIm::Flag) {
                        self.im_mulai(ModeIm::Flag);
                    }
                    self.dm_fase();
                    false
                }
                1 => {
                    if self.dm_tunggu(2000.0) {
                        self.im.mode = None;
                        self.dm_fase();
                    }
                    false
                }
                _ => self.dm_tunggu(500.0),
            },
            Aksi::ImCabang => {
                if self.dm.fase == 0 {
                    let l: Vec<(String, String)> = y.sol.iter().filter_map(|s| s.par.clone().map(|p| (s.nm.clone(), p))).collect();
                    self.im_demo_cabang(&l);
                    self.dm_fase();
                }
                self.dm_tunggu(1500.0)
            }
            Aksi::ImBangun => match self.dm.fase {
                0 => {
                    if self.dm_tunggu(600.0) {
                        self.im_bangun_semua();
                        self.dm_fase();
                    }
                    false
                }
                _ => self.dm_tunggu(800.0),
            },
            Aksi::ImVolume => {
                if self.dm.fase == 0 {
                    self.im.tab = crate::ui_implisit::TabIm::Dom;
                    self.dm_fase();
                }
                self.dm_tunggu(1800.0)
            }
            Aksi::ImString => {
                if self.dm.fase == 0 {
                    if self.dm_tunggu(500.0) {
                        self.im_demo_tarik();
                        self.dm_fase();
                    }
                    return false;
                }
                self.dm_tunggu(1600.0)
            }
            Aksi::ImSayatan => {
                if self.dm.fase == 0 {
                    // penampang di tengah rangkaian string solid pertama
                    let s0 = &y.sol[0];
                    let k = s0.s.len() / 2;
                    if s0.m != "h" {
                        self.dm_sayatan(0, k);
                    }
                    self.dm_fase();
                }
                self.dm_tunggu(1800.0)
            }
            Aksi::ImLevel => match self.dm.fase {
                0 => {
                    if self.dm_tunggu(500.0) {
                        if let (Some((a, b)), Some(p)) = (self.dm_kotak_bor(), self.proj.as_ref()) {
                            self.pn.q.m = Mode::Level;
                            self.pn.q.rl = ((a.z + b.z) as f64 * 0.5 + p.origin[2]).round();
                            self.pn.v = None;
                            self.kotor = true;
                        }
                        self.dm_fase();
                    }
                    false
                }
                1 => {
                    if self.dm_tunggu(1800.0) {
                        self.pn.q.m = Mode::Vertikal;
                        self.pn.v = None;
                        self.kotor = true;
                        self.dm_fase();
                    }
                    false
                }
                _ => self.dm_tunggu(600.0),
            },
            _ => true,
        }
    }
}

impl App {
    /// penampang tegak demo Y pada offset `o` (HTML `pl(Y, o)`)
    fn dm_bidang_y(&mut self, y: &Sistem, o: f64) {
        let q = &mut self.pn.q;
        q.m = oreworks::penampang::Mode::Vertikal;
        q.azd = y.az.unwrap_or(0.0);
        q.e = y.e;
        q.n = y.n;
        q.off = o;
        q.t = 10.0;
        q.st = 20.0;
        q.nm.clear();
        self.pn.v = None;
        self.pn.siap = true;
        self.kotor = true;
    }

    /// pemutar **Demo Implisit sistem Y** (HTML `skSplay`)
    pub(crate) fn dm_y(&mut self, aksi: &Aksi, y: &Sistem) -> bool {
        use crate::ui_implisit::ModeIm;
        use crate::TabVp;
        let yp = y.yp.clone().unwrap_or_default();
        if yp.is_empty() {
            return true;
        }
        let m0 = yp.len() / 2;
        let urut = oreworks::demo::urut_y(yp.len());
        match *aksi {
            Aksi::YBuka => match self.dm.fase {
                0 => {
                    self.dm_bidang_y(y, yp[m0].o);
                    self.dm_fase();
                    false
                }
                1 => {
                    if self.dm_tunggu(700.0) {
                        self.im.buka = true;
                        self.tab_vp = TabVp::Penampang;
                        self.dm_fase();
                    }
                    false
                }
                _ => self.dm_tunggu(900.0),
            },
            Aksi::YFlag => {
                if self.dm.fase == 0 {
                    if self.dm_tunggu(900.0) {
                        let d = oreworks::demo::DOM_Y;
                        self.im_demo_flag("Vein_Type", &[("VY1", d), ("VY2", d), ("VY3", d)]);
                        self.im_demo_akt(d);
                        self.pesan = "Kode VY1, VY2, VY3 → satu domain VY.".into();
                        self.dm_fase();
                    }
                    return false;
                }
                self.dm_tunggu(1200.0)
            }
            Aksi::YBangun(sesudah) => match self.dm.fase {
                0 => {
                    if sesudah {
                        self.im.mode = None;
                        self.dm_bidang_y(y, yp[m0].o);
                    }
                    self.dm_fase();
                    false
                }
                1 => {
                    if self.dm_tunggu(500.0) {
                        let v = self.im_demo_akt(oreworks::demo::DOM_Y).map(|id| self.im_demo_bangun(id)).unwrap_or(0.0);
                        if !sesudah {
                            self.dm.v0 = v;
                        }
                        self.dm_fase();
                    }
                    false
                }
                _ => self.dm_tunggu(if sesudah { 2600.0 } else { 2200.0 }),
            },
            Aksi::YDigit(lain) => {
                let daftar: Vec<usize> = if lain { urut[1..].to_vec() } else { vec![m0] };
                let jeda = if lain { 60.0 } else { 160.0 };
                match self.dm.fase {
                    0 => {
                        if !lain {
                            if let Some(id) = self.im_demo_akt(oreworks::demo::DOM_Y) {
                                self.im_demo_sembunyi(id);
                            }
                        }
                        self.dm.yk = 0;
                        self.dm.yn = 0;
                        self.im.mode = Some(ModeIm::Digit);
                        self.im.cur.clear();
                        self.dm_fase();
                        false
                    }
                    // pindah ke penampang berikutnya
                    1 => {
                        if self.dm.yk >= daftar.len() {
                            return true;
                        }
                        if self.dm.yk == 0 || self.dm_tunggu(220.0) {
                            self.dm_bidang_y(y, yp[daftar[self.dm.yk]].o);
                            self.im.cur.clear();
                            self.dm.yn = 0;
                            self.dm_fase();
                        }
                        false
                    }
                    // titik demi titik
                    2 => {
                        let pts = &yp[daftar[self.dm.yk]].pts;
                        if self.dm.lompat || self.dm_tunggu(jeda) {
                            let akhir = if self.dm.lompat { pts.len() } else { (self.dm.yn + 1).min(pts.len()) };
                            self.im.cur.extend(pts[self.dm.yn.min(pts.len())..akhir].iter().copied());
                            self.dm.yn = akhir;
                            self.dm.ta = self.dm.t;
                            self.kotor = true;
                            if akhir >= pts.len() {
                                self.dm_fase();
                            }
                        }
                        false
                    }
                    // klik titik awal = tutup → string tertutup Y
                    _ => {
                        if self.dm_tunggu(jeda * 2.0) {
                            let c = std::mem::take(&mut self.im.cur);
                            self.im_demo_simpan_y(c);
                            self.dm.yk += 1;
                            self.dm.fase = 1;
                            self.dm.ta = self.dm.t;
                        }
                        false
                    }
                }
            }
            _ => true,
        }
    }
}
