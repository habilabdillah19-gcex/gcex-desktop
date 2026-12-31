//! Jendela Analisis (HTML `#ogw`): intercept domain (wireframe / kolom geologi), Ringkasan, Domain,
//! Long section, Profil strike, Pertemuan vein, ekspor CSV intercept.
use crate::{App, Kunci};
use eframe::egui::{self, Color32, Pos2, Rect, RichText, Stroke};
use oreworks::analisis::{self as an, ogf, HasilOg, Icp};

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum Tab {
    Dom,
    #[default]
    Sum,
    Ls,
    Pr,
    Jn,
    Pv,
    Gd,
    Env,
    Ut,
    Si,
    Op,
    Pt,
}

pub struct StateAnalisis {
    /// rect jendela terakhir (demo berkursor)
    pub r_win: Option<egui::Rect>,
    pub buka: bool,
    pub tab: Tab,
    /// strike (°), bin (m), cut-off GT, hanya GC
    pub az: f64,
    pub bin: f64,
    pub cut: f64,
    pub hanya_gc: bool,
    /// domain terpilih ("" = semua)
    pub dom: String,
    pub jgeo: bool,
    pub jgcol: String,
    pub jgig: String,
    pub jgap: f64,
    pub jgt: f64,
    pub auto: bool,
    sig: u64,
    pub paksa: bool,
    pub ic: Vec<(String, Vec<Icp>)>,
    pub og: HasilOg,
    pub n_geo: usize,
    pub n_lubang: usize,
    pub n_wf: usize,
    /// lapisan 3D (`L.jun`, `L.ut`) dan datanya untuk renderer
    pub l_jun: bool,
    pub l_ut: bool,
    pub l_env: bool,
    /// Profil vertikal (`PVC`, `pvdom`, `pvbw`, `pvmin`, `pvax`)
    pub gd: crate::ui_geokimia::StateGd,
    /// Interpretasi struktur
    pub si: crate::ui_interpretasi::StateSi,
    /// Potensi terbuka
    pub op: crate::ui_potensi::StateOp,
    /// Peta level
    pub pt: crate::ui_peta_level::StatePt,
    pub pv_s: Option<Vec<an::PanelPv>>,
    pub pv_dom: String,
    pub pv_bw: f64,
    pub pv_min: f64,
    pub pv_dt: bool,
    pv: an::HasilPv,
    sig_pv: u64,
    /// kolom unsur & geologi dataset aktif + kode per kolom geologi (untuk konfigurasi panel)
    pv_els: Vec<String>,
    pv_gcols: Vec<String>,
    pv_kode: std::collections::HashMap<String, Vec<String>>,
    pub op_env: f32,
    pub env: an::ParamEnv,
    pub env_auto: bool,
    sig_env: u64,
    paksa_env: bool,
    env_ket: String,
    pub lapis: std::sync::Arc<an::Lapis>,
    pub ut: an::ParamUt,
    pub ut_gc: bool,
    pub ut_pdh: bool,
    pub ut_col: bool,
    pub ut_id: bool,
    /// lubang aktif untuk grafik Belum teruji: (Hole_ID, GC?, lintasan absolut)
    ut_lub: Vec<(String, bool, Vec<[f64; 3]>)>,
    pub n_ut: usize,
    pub anw: String,
    pub(crate) versi: u64,
}

impl Default for StateAnalisis {
    fn default() -> Self {
        StateAnalisis {
            r_win: None,
            buka: false,
            tab: Tab::Sum,
            az: 0.0,
            bin: 25.0,
            cut: 0.6,
            hanya_gc: false,
            dom: String::new(),
            jgeo: false,
            jgcol: String::new(),
            jgig: "0; -; NA; N/A; W; WASTE; NONE".into(),
            jgap: 3.0,
            jgt: 0.0,
            auto: true,
            sig: 0,
            paksa: true,
            ic: Vec::new(),
            og: HasilOg::default(),
            n_geo: 0,
            n_lubang: 0,
            n_wf: 0,
            l_jun: false,
            l_ut: false,
            l_env: false,
            gd: Default::default(),
            si: Default::default(),
            op: Default::default(),
            pt: Default::default(),
            pv_s: None,
            pv_dom: "*".into(),
            pv_bw: 10.0,
            pv_min: 2.0,
            pv_dt: false,
            pv: Default::default(),
            sig_pv: 0,
            pv_els: Vec::new(),
            pv_gcols: Vec::new(),
            pv_kode: Default::default(),
            op_env: 1.0,
            env: Default::default(),
            env_auto: true,
            sig_env: 0,
            paksa_env: false,
            env_ket: String::new(),
            lapis: Default::default(),
            ut: Default::default(),
            ut_gc: true,
            ut_pdh: true,
            ut_col: true,
            ut_id: false,
            ut_lub: Vec::new(),
            n_ut: 0,
            anw: String::new(),
            versi: 0,
        }
    }
}

pub const OGPAL: [Color32; 10] = [
    Color32::from_rgb(0xd6, 0x27, 0x28),
    Color32::from_rgb(0x1f, 0x77, 0xb4),
    Color32::from_rgb(0x2c, 0xa0, 0x2c),
    Color32::from_rgb(0xff, 0x7f, 0x0e),
    Color32::from_rgb(0x94, 0x67, 0xbd),
    Color32::from_rgb(0x8c, 0x56, 0x4b),
    Color32::from_rgb(0xe3, 0x77, 0xc2),
    Color32::from_rgb(0x17, 0xbe, 0xcf),
    Color32::from_rgb(0xbc, 0xbd, 0x22),
    Color32::from_rgb(0x7f, 0x7f, 0x7f),
];
const NAVY: Color32 = Color32::from_rgb(0x1f, 0x2d, 0x6b);
const SUMBU: Color32 = Color32::from_rgb(0x9a, 0xa3, 0xb5);
const GRID: Color32 = Color32::from_rgb(0xe7, 0xe9, 0xef);
const LBL: Color32 = Color32::from_rgb(0x6b, 0x73, 0x85);

/// titik grafik untuk tooltip: (pos, jari-jari, teks)
type Pts = Vec<(Pos2, f32, String)>;

fn rgb(c: [f32; 3]) -> Color32 {
    Color32::from_rgb((c[0] * 255.0).round() as u8, (c[1] * 255.0).round() as u8, (c[2] * 255.0).round() as u8)
}

/// `ogAx`: grid, label angka, bingkai, judul sumbu → fungsi X / Y
pub(crate) fn sumbu_pub(p: &egui::Painter, b: Rect, xr: [f64; 2], yr: [f64; 2], xl: &str, yl: &str) -> (impl Fn(f64) -> f32 + Copy + use<>, impl Fn(f64) -> f32 + Copy + use<>) {
    sumbu(p, b, xr, yr, xl, yl)
}

fn sumbu(p: &egui::Painter, b: Rect, xr: [f64; 2], yr: [f64; 2], xl: &str, yl: &str) -> (impl Fn(f64) -> f32 + Copy + use<>, impl Fn(f64) -> f32 + Copy + use<>) {
    let x = move |v: f64| b.left() + ((v - xr[0]) / (xr[1] - xr[0])) as f32 * b.width();
    let y = move |v: f64| b.bottom() - ((v - yr[0]) / (yr[1] - yr[0])) as f32 * b.height();
    let f = egui::FontId::proportional(10.0);
    let (sx, sy) = (an::sc_nice(xr[1] - xr[0]), an::sc_nice(yr[1] - yr[0]));
    if sx.is_finite() && sx > 0.0 {
        let mut v = (xr[0] / sx).ceil() * sx;
        while v <= xr[1] {
            p.line_segment([Pos2::new(x(v), b.top()), Pos2::new(x(v), b.bottom())], Stroke::new(1.0, GRID));
            p.text(Pos2::new(x(v), b.bottom() + 3.0), egui::Align2::CENTER_TOP, ogf(v, 1), f.clone(), LBL);
            v += sx;
        }
    }
    if sy.is_finite() && sy > 0.0 {
        let mut v = (yr[0] / sy).ceil() * sy;
        while v <= yr[1] {
            p.line_segment([Pos2::new(b.left(), y(v)), Pos2::new(b.right(), y(v))], Stroke::new(1.0, GRID));
            p.text(Pos2::new(b.left() - 4.0, y(v)), egui::Align2::RIGHT_CENTER, ogf(v, 2), f.clone(), LBL);
            v += sy;
        }
    }
    p.rect_stroke(b, 0.0, Stroke::new(1.0, SUMBU), egui::StrokeKind::Inside);
    let fb = egui::FontId::proportional(11.0);
    p.text(Pos2::new(b.center().x, b.bottom() + 16.0), egui::Align2::CENTER_TOP, xl, fb.clone(), NAVY);
    let g = p.layout_no_wrap(yl.to_string(), fb, NAVY);
    let w = g.size().x;
    p.add(egui::epaint::TextShape::new(Pos2::new(b.left() - 48.0, b.center().y + w / 2.0), g, NAVY).with_angle(-std::f32::consts::FRAC_PI_2));
    (x, y)
}

fn teks(p: &egui::Painter, pos: Pos2, s: &str, c: Color32) {
    p.text(pos, egui::Align2::LEFT_BOTTOM, s, egui::FontId::proportional(11.0), c);
}

impl App {
    fn an_sig(&self) -> u64 {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        let Some(p) = &self.proj else { return 0 };
        for (i, d) in p.dataset.iter().enumerate() {
            (self.on_(Kunci::Dataset(i)), d.lubang.len(), d.nm.as_str(), d.append, d.lubang.iter().map(|l| l.p.len() + l.au.len()).sum::<usize>()).hash(&mut h);
        }
        for (i, w) in p.wireframe.iter().enumerate() {
            (self.on_(Kunci::Wireframe(i)), w.dihapus, w.ganti, &w.dom, w.use_dom, &w.nm, w.v.len(), self.pf.lolos("wi", &format!("wi:{}", w.nm))).hash(&mut h);
        }
        let a = &self.an;
        self.ue_el().hash(&mut h);
        (a.az.to_bits(), a.hanya_gc, a.jgeo, &a.jgcol, &a.jgig, a.jgap.to_bits(), a.jgt.to_bits(), p.dataset.len()).hash(&mut h);
        (a.ut.az.to_bits(), a.ut.dip.to_bits(), a.ut.rlt.to_bits(), a.ut.bw.to_bits(), a.ut.mn, &a.ut.stat).hash(&mut h);
        p.dataset.iter().map(|d| d.versi).sum::<u64>().hash(&mut h);
        h.finish()
    }

    /// `ogCalc` (+ `anIcp`): dihitung ulang bila data / pengaturan berubah (`anauto`) atau diminta
    pub(crate) fn an_hitung(&mut self, paksa: bool) {
        let s = self.an_sig();
        if !paksa && (s == self.an.sig || !self.an.auto) && !self.an.paksa {
            return;
        }
        self.an.sig = s;
        self.an.paksa = false;
        let um = self.ue_peta();
        let Some(p) = &self.proj else {
            self.an.ic.clear();
            self.an.og = HasilOg::default();
            return;
        };
        let dson = |i: usize| self.on_(Kunci::Dataset(i));
        let la = oreworks::ekspor::lubang_aktif(p, &dson);
        let hs: Vec<an::LubangA> = la.iter().map(|(h, _)| an::LubangA::dari(h, h.au.clone())).collect();
        // ogCalc & envRun memakai unsur aktif (`UEV`); pertemuan vein & lainnya tetap Au
        let hs_ue: Vec<an::LubangA> = match &um {
            None => hs.clone(),
            Some(m) => la.iter().map(|(h, _)| an::LubangA::dari(h, m.get(&h.id).cloned().unwrap_or_else(|| vec![f64::NAN; h.au.len()]))).collect(),
        };
        let wf: Vec<an::WfDom> = p
            .wireframe
            .iter()
            .enumerate()
            .filter(|(i, w)| self.on_(Kunci::Wireframe(*i)) && !w.dihapus && w.use_dom != Some(false) && !w.t.is_empty() && self.pf.lolos("wi", &format!("wi:{}", w.nm)))
            .map(|(_, w)| {
                let d = w.dom.clone().filter(|d| !d.is_empty()).unwrap_or_else(|| oreworks::struktur::bnm(&w.nm));
                an::WfDom::baru(d.trim().to_string(), w.v.clone(), w.t.clone())
            })
            .collect();
        let mut ic = an::icp_wf(&hs, &wf, p.origin);
        let mut ng = 0;
        if self.an.jgeo && !self.an.jgcol.is_empty() {
            let col = self.an.jgcol.clone();
            let ga = oreworks::ekspor::interval_aktif(p, &dson, |d| &d.geo);
            let geo: Vec<(String, an::GeoIv)> = ga
                .iter()
                .map(|(id, iv)| (id.to_string(), iv.iter().map(|q| (q.f, q.t, q.v.get(&col).map(oreworks::ekspor::js_str).unwrap_or_default())).collect()))
                .collect();
            let ada = |id: &str| hs.iter().any(|h| h.id == id);
            ng = an::icp_geo(&mut ic, &ada, &geo, &self.an.jgig);
        }
        let og = an::og_calc(&hs_ue, &ic, p.origin, self.an.az, if self.an.jgap > 0.0 { self.an.jgap } else { 3.0 }, self.an.hanya_gc);
        // `anRun`: pertemuan vein + zona belum teruji (semua lubang aktif)
        let gap = if self.an.jgap > 0.0 { self.an.jgap } else { 3.0 };
        let jn = an::jun(&hs, &ic, gap, self.an.jgt);
        let o = p.origin;
        let abs = |q: [f64; 3]| [q[0] / 10.0 + o[0], q[1] / 10.0 + o[1], q[2] / 10.0 + o[2]];
        let dasar: Vec<[f64; 3]> = hs.iter().filter(|h| h.src == "GC" && !h.p.is_empty()).map(|h| abs(h.p[h.p.len() - 1])).collect();
        let (up, ui_, nb) = an::ut_lembar(&dasar, &self.an.ut);
        self.an.ut_lub = hs.iter().map(|h| (h.id.clone(), h.src == "GC", h.p.iter().map(|q| abs(*q)).collect())).collect();
        self.an.n_ut = nb;
        self.an.anw = format!(
            "Pertemuan vein: {} zona dari {} lubang ber-intercept{}{} · belum teruji: {} bin dari {} lubang GC.",
            jn.len(),
            ic.len(),
            if self.an.jgeo { format!(" ({ng} lubang dari kolom geologi)") } else { String::new() },
            if wf.is_empty() { " (belum ada wireframe aktif)" } else { "" },
            nb,
            dasar.len()
        );
        self.an.versi += 1;
        self.an.pt.c = None;
        let l0 = self.an.lapis.clone();
        self.an.lapis = std::sync::Arc::new(an::Lapis { jun: jn, ut: (up, ui_), sig: self.an.versi, env: l0.env.clone(), sig_env: l0.sig_env, op_env: self.an.op_env, ..(*l0).clone() });
        self.an.sig_env = 0;
        self.an_env_jika_perlu(&hs_ue, &ic);
        self.an.n_lubang = hs.len();
        self.an.pv_els.clear();
        self.an.n_wf = wf.len();
        self.an.n_geo = ng;
        self.an.ic = ic;
        if !og.doms.contains(&self.an.dom) {
            self.an.dom.clear();
        }
        self.an.og = og;
    }

    /// `envRun`: hanya bila lapisan Envelope menyala / tab Envelope terbuka; otomatis (`eauto`) atau diminta
    fn an_env_jika_perlu(&mut self, hs: &[an::LubangA], ic: &[(String, Vec<Icp>)]) {
        let a = &mut self.an;
        if !(a.l_env || (a.buka && a.tab == Tab::Env)) && !a.paksa_env {
            return;
        }
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        let sk = self.ue_skala();
        let a = &mut self.an;
        (sk.0.to_bits(), sk.1.to_bits()).hash(&mut h);
        (a.versi, a.env.gt.to_bits(), a.env.grid.to_bits(), a.env.jangkau.to_bits(), a.env.min.to_bits()).hash(&mut h);
        let s = h.finish() | 1;
        if !a.paksa_env && (s == a.sig_env || (!a.env_auto && a.sig_env != 0)) {
            return;
        }
        a.paksa_env = false;
        a.sig_env = s;
        let e = an::env_run(hs, ic, &a.env);
        a.env_ket = if e.is_empty() { "tidak ada domain dengan cukup intercept".into() } else { e.iter().map(|x| format!("{} {}", x.dom, x.n)).collect::<Vec<_>>().join(", ") + " intercept" };
        let l0 = a.lapis.clone();
        a.lapis = std::sync::Arc::new(an::Lapis { jun: l0.jun.clone(), ut: l0.ut.clone(), sig: l0.sig, env: std::sync::Arc::new(e), sig_env: s, op_env: a.op_env, env_skala: Some((sk.0, sk.1)), ..(*l0).clone() });
    }

    /// envelope dihitung ulang (tombol / parameter berubah) tanpa menghitung ulang intercept
    fn an_env_ulang(&mut self) {
        let um = self.ue_peta();
        let Some(p) = &self.proj else { return };
        let dson = |i: usize| self.on_(Kunci::Dataset(i));
        let hs: Vec<an::LubangA> = oreworks::ekspor::lubang_aktif(p, &dson).iter().map(|(h, _)| an::LubangA::dari(h, crate::ui_unsur::nilai(&um, h))).collect();
        let ic = self.an.ic.clone();
        self.an_env_jika_perlu(&hs, &ic);
    }

    /// `pvCalc` (di-cache: dihitung ulang bila intercept / panel / pengaturan berubah)
    fn an_pv_hitung(&mut self) {
        let Some(p) = self.proj.clone() else { return };
        let onv: Vec<bool> = (0..p.dataset.len()).map(|i| self.on_(Kunci::Dataset(i))).collect();
        let dson = |i: usize| onv[i];
        let ga = oreworks::ekspor::interval_aktif(&p, &dson, |d| &d.geo);
        if self.an.pv_s.is_none() || self.an.pv_els.is_empty() {
            let mut els = vec!["Au".to_string()];
            let mut gcols: Vec<String> = Vec::new();
            let mut lith: Option<String> = None;
            for (i, d) in p.dataset.iter().enumerate() {
                if !dson(i) {
                    continue;
                }
                for c in &d.acols {
                    if !an::kolom_au(c) && !els.contains(c) {
                        els.push(c.clone());
                    }
                }
                for c in &d.gcols {
                    if !gcols.contains(c) {
                        gcols.push(c.clone());
                    }
                }
                if lith.is_none() {
                    lith = d.gcat.iter().find(|(c, k)| k == "lith" && d.gcols.contains(c)).map(|x| x.0.clone());
                }
            }
            if self.an.pv_s.is_none() {
                self.an.pv_s = Some(an::pv_def(&els, &gcols, lith.as_deref(), &ga));
            }
            self.an.pv_kode = gcols.iter().map(|c| (c.clone(), an::pv_codes(&ga, c))).collect();
            self.an.pv_els = els;
            self.an.pv_gcols = gcols;
        }
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        let a = &self.an;
        (a.versi, &a.pv_dom, a.pv_bw.to_bits(), a.pv_min.to_bits(), a.pv_dt, format!("{:?}", a.pv_s)).hash(&mut h);
        let s = h.finish() | 1;
        if s == a.sig_pv {
            return;
        }
        self.an.sig_pv = s;
        let hs: Vec<an::LubangA> = oreworks::ekspor::lubang_aktif(&p, &dson).iter().map(|(h, _)| an::LubangA::dari(h, h.au.clone())).collect();
        let aa = oreworks::ekspor::interval_aktif(&p, &dson, |d| &d.ael);
        let am: std::collections::HashMap<&str, &Vec<oreworks::model::Iv>> = aa.into_iter().collect();
        let gm: std::collections::HashMap<&str, &Vec<oreworks::model::Iv>> = ga.into_iter().collect();
        let dr = if self.an.pv_dt { Some(self.drape_sekarang()) } else { None };
        let tf = |e: f64, n: f64| dr.as_ref().map(|d| d.z_topo_min(e, n) as f64).unwrap_or(f64::NAN);
        let ps = self.an.pv_s.clone().unwrap_or_default();
        self.an.pv = an::pv_calc(&hs, &self.an.ic, &am, &gm, &ps, &self.an.pv_dom, self.an.pv_bw, self.an.pv_min, p.origin, if self.an.pv_dt { Some(&tf) } else { None });
    }

    fn an_tulis_csv(&mut self) {
        if self.an.og.x.is_empty() {
            return;
        }
        let s = an::csv_intercept(&self.an.og.x);
        self.gis_tulis("Intercept_ore_geometry.csv", s.as_bytes(), false);
    }

    pub(crate) fn jendela_analisis(&mut self, ctx: &egui::Context) {
        if self.an.buka || self.an.l_jun || self.an.l_ut {
            self.an_hitung(false);
        }
        if self.an.l_env || (self.an.buka && self.an.tab == Tab::Env) {
            let s0 = self.an.sig_env;
            if s0 == 0 || self.an.paksa_env || self.an.lapis.op_env != self.an.op_env {
                if self.an.lapis.op_env != self.an.op_env && s0 != 0 && !self.an.paksa_env {
                    let l0 = self.an.lapis.clone();
                    self.an.lapis = std::sync::Arc::new(an::Lapis { op_env: self.an.op_env, ..(*l0).clone() });
                } else {
                    self.an_env_ulang();
                }
            }
        }
        if (self.an.buka && self.an.tab == Tab::Gd) || self.an.gd.l_oxb || self.an.gd.l_oxs {
            if !self.an.buka {
                self.an_hitung(false);
            }
            self.gd_hitung();
        }
        if self.an.op.l && !(self.an.buka && self.an.tab == Tab::Op) {
            if !self.an.buka {
                self.an_hitung(false);
            }
            self.op_hitung();
        }
        for (k, v) in [(0u8, self.an.l_jun), (1, self.an.l_ut), (2, self.an.l_env), (3, self.an.gd.l_oxb), (4, self.an.gd.l_oxs), (5, self.an.op.l)] {
            if self.on.get(&Kunci::Analisis(k)).copied() != Some(v) {
                self.on.insert(Kunci::Analisis(k), v);
                self.kotor = true;
            }
        }
        if !self.an.buka {
            return;
        }
        let mut buka = true;
        let mut csv = false;
        let mut csv_pv = false;
        let mut tab_si = false;
        let mut csv_gd: Option<bool> = None;
        let mut ulang = false;
        if self.an.tab == Tab::Pv {
            self.an_pv_hitung();
        }
        let gcols: Vec<String> = self
            .proj
            .as_ref()
            .map(|p| {
                let mut g: Vec<String> = Vec::new();
                for (i, d) in p.dataset.iter().enumerate() {
                    if self.on_(Kunci::Dataset(i)) {
                        for c in &d.gcols {
                            if !g.contains(c) {
                                g.push(c.clone());
                            }
                        }
                    }
                }
                g
            })
            .unwrap_or_default();
        let origin = self.proj.as_ref().map(|p| p.origin).unwrap_or_default();
        let jw = egui::Window::new("Analisis").open(&mut buka).resizable(true).max_width((ctx.content_rect().width() - 40.0).clamp(600.0, 1300.0)).default_width(860.0).default_height(560.0).show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("Unsur aktif").small().color(crate::tema::redup()));
                self.ue_combo(ui, "uel2");
            });
            let a = &mut self.an;
            ui.horizontal_wrapped(|ui| {
                for (t, nm) in [(Tab::Gd, "Dashboard geokimia"), (Tab::Dom, "Domain"), (Tab::Sum, "Ringkasan"), (Tab::Ls, "Long section"), (Tab::Pr, "Profil strike"), (Tab::Jn, "Pertemuan vein"), (Tab::Pv, "Profil vertikal"), (Tab::Env, "Envelope"), (Tab::Ut, "Belum teruji")] {
                    ui.selectable_value(&mut a.tab, t, nm);
                }
                ui.selectable_value(&mut a.tab, Tab::Si, "⚙ Interpretasi struktur");
                ui.selectable_value(&mut a.tab, Tab::Op, "⚑ Potensi terbuka");
                ui.selectable_value(&mut a.tab, Tab::Pt, "★ Peta level");
            });
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("Lapisan 3D:").small().color(crate::tema::redup()));
                ui.checkbox(&mut a.l_env, "Envelope");
                if a.l_env {
                    ui.add(egui::Slider::new(&mut a.op_env, 0.1..=1.0).show_value(false)).on_hover_text("Opasitas envelope");
                }
                ui.checkbox(&mut a.l_jun, format!("Pertemuan ≥ 2 vein ({} zona, warna ∝ GT)", a.lapis.jun.len()));
                ui.checkbox(&mut a.l_ut, format!("Zona belum teruji GC (dasar GC → RL {}, {} bin)", ogf(a.ut.rlt, 3), a.n_ut));
                ui.checkbox(&mut a.gd.l_oxb, RichText::new("■ Dasar oksida").color(Color32::from_rgb(0xe6, 0x77, 0x00)));
                ui.checkbox(&mut a.gd.l_oxs, RichText::new("■ Puncak sulfida").color(crate::tema::jelas(Color32::from_rgb(0x1c, 0x7e, 0xd6))));
                ui.checkbox(&mut a.op.l, RichText::new(format!("⚑ Potensi terbuka{}", a.op.res.as_ref().map(|r| format!(" ({} zona)", r.zones.len())).unwrap_or_default())).color(crate::tema::jelas(Color32::from_rgb(0xff, 0x17, 0x44))));
            });
            ui.separator();
            if a.tab == Tab::Gd {
                egui::ScrollArea::vertical().id_salt("gdsc").max_height((ui.ctx().content_rect().height() - 200.0).max(300.0)).show(ui, |ui| {
                    csv_gd = crate::ui_geokimia::tab_gd(ui, a);
                });
            } else if a.tab == Tab::Pv {
                egui::ScrollArea::vertical().id_salt("pvsc").max_height((ui.ctx().content_rect().height() - 220.0).max(300.0)).show(ui, |ui| {
                    panel_pv(ui, a, &mut csv_pv);
                    let w = ui.available_width().max(820.0);
                    let (r, _) = ui.allocate_exact_size(egui::vec2(w, 460.0), egui::Sense::hover());
                    let p = ui.painter_at(r);
                    p.rect_filled(r, 0.0, Color32::WHITE);
                    grafik_pv(&p, r, a);
                    tabel_pv(ui, a);
                });
            } else if a.tab == Tab::Ut {
                panel_ut(ui, a, &mut ulang);
            } else if a.tab == Tab::Env {
                panel_env(ui, a, origin);
            } else if a.tab == Tab::Si || a.tab == Tab::Op || a.tab == Tab::Pt {
                tab_si = true;
            } else if a.tab != Tab::Dom {
                ui.horizontal_wrapped(|ui| {
                    ui.label("Domain");
                    egui::ComboBox::from_id_salt("ogd").selected_text(if a.dom.is_empty() { "(semua)".to_string() } else { a.dom.clone() }).show_ui(ui, |ui| {
                        ui.selectable_value(&mut a.dom, String::new(), "(semua)");
                        for d in &a.og.doms {
                            ui.selectable_value(&mut a.dom, d.clone(), d);
                        }
                    });
                    ui.label("Strike");
                    ui.add(egui::DragValue::new(&mut a.az).speed(1.0).suffix(" °"));
                    ui.label("· bin");
                    ui.add(egui::DragValue::new(&mut a.bin).speed(1.0).range(1.0..=10000.0).suffix(" m"));
                    ui.label("· cut-off GT");
                    ui.add(egui::DragValue::new(&mut a.cut).speed(0.05).range(0.0..=1e6));
                    ui.checkbox(&mut a.hanya_gc, "hanya GC");
                    if ui.button("Hitung").clicked() {
                        ulang = true;
                    }
                    if ui.add_enabled(!a.og.x.is_empty(), egui::Button::new("⇩ CSV")).on_hover_text("Intercept_ore_geometry.csv").clicked() {
                        csv = true;
                    }
                });
            }
            match a.tab {
                Tab::Dom => panel_domain(ui, a, &gcols, &mut ulang),
                Tab::Sum => tabel_ringkasan(ui, a),
                Tab::Env => {}
                Tab::Pv | Tab::Gd | Tab::Si | Tab::Op | Tab::Pt => {}
                Tab::Ls | Tab::Pr | Tab::Jn | Tab::Ut => {
                    let sz = ui.available_size();
                    let (r, resp) = ui.allocate_exact_size(egui::vec2(sz.x.max(820.0), sz.y.max(440.0)), egui::Sense::hover());
                    let p = ui.painter_at(r);
                    p.rect_filled(r, 0.0, Color32::WHITE);
                    let mut pts: Pts = Vec::new();
                    match a.tab {
                        Tab::Ls => grafik_ls(&p, r, a, &mut pts),
                        Tab::Pr => grafik_pr(&p, r, a, &mut pts),
                        Tab::Ut => grafik_ut(&p, r, a, &mut pts),
                        _ => grafik_jn(&p, r, a),
                    }
                    if let Some(m) = resp.hover_pos() {
                        let best = pts.iter().filter(|q| q.0.distance(m) <= q.1 + 3.0).min_by(|x, y| x.0.distance(m).total_cmp(&y.0.distance(m)));
                        if let Some(b) = best {
                            resp.on_hover_text_at_pointer(b.2.clone());
                        }
                    }
                }
            }
            if tab_si {
                egui::ScrollArea::vertical().id_salt("sisc").max_height((ui.ctx().content_rect().height() - 200.0).max(300.0)).show(ui, |ui| {
                    if self.an.tab == Tab::Pt {
                        self.tab_pt(ui);
                    } else if self.an.tab == Tab::Op {
                        self.tab_op(ui);
                    } else {
                        self.tab_si(ui);
                    }
                });
            }
        });
        self.an.r_win = jw.map(|r| r.response.rect);
        if !buka {
            self.an.buka = false;
        }
        if ulang {
            self.an_hitung(true);
        }
        if csv {
            self.an_tulis_csv();
        }
        if let Some(ox) = csv_gd {
            self.gd_tulis(ox);
        }
        if csv_pv && !self.an.pv.k.is_empty() {
            let t = an::csv_pv(&self.an.pv, self.an.pv_s.as_deref().unwrap_or(&[]));
            self.gis_tulis("Profil_vertikal.csv", t.as_bytes(), true);
        }
    }
}

fn panel_domain(ui: &mut egui::Ui, a: &mut StateAnalisis, gcols: &[String], ulang: &mut bool) {
    ui.label(RichText::new("Pertemuan vein").strong());
    ui.label(RichText::new("(zona ≥ 2 domain vein berdekatan sepanjang lubang)").small().color(crate::tema::redup()));
    ui.horizontal(|ui| {
        ui.label("Domain dari");
        egui::ComboBox::from_id_salt("jsrc").selected_text("Wireframe impor").show_ui(ui, |ui| {
            let _ = ui.selectable_label(true, "Wireframe impor");
        });
    });
    ui.horizontal(|ui| {
        ui.checkbox(&mut a.jgeo, "Domain dari kolom geologi");
        egui::ComboBox::from_id_salt("jgcol").selected_text(if gcols.is_empty() { "(impor Geologi dulu)".to_string() } else { a.jgcol.clone() }).show_ui(ui, |ui| {
            for c in gcols {
                ui.selectable_value(&mut a.jgcol, c.clone(), c);
            }
        });
    });
    ui.horizontal(|ui| {
        ui.label("Abaikan nilai");
        ui.add(egui::TextEdit::singleline(&mut a.jgig).desired_width(260.0));
    });
    ui.label(RichText::new("Lubang yang kolom ini terisi memakai domain dari logging (menggantikan sumber di atas untuk lubang itu). Interval berurutan dengan nilai sama digabung.").small().color(crate::tema::redup()));
    ui.horizontal(|ui| {
        ui.label("Jarak gabung ≤");
        ui.add(egui::DragValue::new(&mut a.jgap).speed(0.1).range(0.0..=1000.0).suffix(" m"));
        ui.label("· GT min");
        ui.add(egui::DragValue::new(&mut a.jgt).speed(0.1).range(0.0..=1e6));
    });
    ui.horizontal(|ui| {
        if ui.button("Hitung ulang sekarang").clicked() {
            *ulang = true;
        }
        ui.checkbox(&mut a.auto, "Otomatis saat data berubah");
    });
    ui.separator();
    ui.label(RichText::new(&a.anw).small().color(crate::tema::redup()));
    let rows = an::tabel_domain(&a.ic);
    egui::ScrollArea::vertical().id_salt("dom_t").show(ui, |ui| {
        egui::Grid::new("tdom").striped(true).num_columns(4).spacing([18.0, 4.0]).show(ui, |ui| {
            for h in ["Domain", "Intercept", "Lubang", "Total panjang (m)"] {
                ui.label(RichText::new(h).strong());
            }
            ui.end_row();
            for (d, n, h, l) in &rows {
                ui.label(d);
                ui.label(n.to_string());
                ui.label(h.to_string());
                ui.label(ogf(*l, 1));
                ui.end_row();
            }
        });
        if rows.is_empty() {
            ui.label(RichText::new("Belum ada intercept: pilih sumber domain di atas (wireframe impor perlu kolom Domain, atau aktifkan kolom geologi).").small().color(crate::tema::redup()));
        }
    });
}

fn tabel_ringkasan(ui: &mut egui::Ui, a: &StateAnalisis) {
    let rows = an::ringkasan(&a.og, a.cut);
    egui::ScrollArea::both().id_salt("sum_t").show(ui, |ui| {
        egui::Grid::new("tsum").striped(true).num_columns(10).spacing([14.0, 4.0]).show(ui, |ui| {
            for h in ["Domain", "Intercept", "Lubang", "Tebal sebenarnya med (m)", &crate::ui_unsur::gt(&format!("{} med", crate::ui_unsur::uns())), &format!("GT med ({})", crate::ui_unsur::gtu()), &format!("% GT ≥ {}", ogf(a.cut, 2)), "RL min", "RL maks", "Panjang strike (m)"] {
                ui.label(RichText::new(h).strong());
            }
            ui.end_row();
            for (i, (d, v)) in rows.iter().enumerate() {
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(egui::vec2(10.0, 10.0), egui::Sense::hover());
                    ui.painter().rect_filled(r, 0.0, OGPAL[i % OGPAL.len()]);
                    ui.label(d);
                });
                for (k, x) in v.iter().enumerate() {
                    ui.label(ogf(*x, if k < 2 || k == 5 { 0 } else { 2 }));
                }
                ui.end_row();
            }
        });
        if rows.is_empty() {
            ui.label(RichText::new("Belum ada intercept. Lihat tab Domain: wireframe impor perlu nama Domain (panel Wireframe), atau aktifkan domain dari kolom geologi.").small().color(crate::tema::redup()));
        }
    });
}

fn pilih(a: &StateAnalisis) -> Vec<&an::Intercept> {
    a.og.x.iter().filter(|q| a.dom.is_empty() || q.d == a.dom).collect()
}

fn minmax(it: impl Iterator<Item = f64>) -> [f64; 2] {
    it.fold([f64::INFINITY, f64::NEG_INFINITY], |m, v| [m[0].min(v), m[1].max(v)])
}

fn grafik_ls(p: &egui::Painter, r: Rect, a: &StateAnalisis, pts: &mut Pts) {
    let i = pilih(a);
    if i.is_empty() {
        p.text(r.center(), egui::Align2::CENTER_CENTER, "Tidak ada intercept", egui::FontId::proportional(12.0), Color32::from_gray(0x88));
        return;
    }
    let b = Rect::from_min_size(r.min + egui::vec2(60.0, 16.0), egui::vec2(r.width() - 90.0, r.height() - 58.0));
    let sx = minmax(i.iter().map(|q| q.s));
    let sz = minmax(i.iter().map(|q| q.z));
    let (x, y) = sumbu(p, b, [sx[0] - 10.0, sx[1] + 10.0], [sz[0] - 5.0, sz[1] + 5.0], &format!("Jarak sepanjang strike (m) → {}", oreworks::struktur::dir_n(a.az)), "RL (m)");
    let tm = (an::med(&i.iter().map(|q| q.tt).collect::<Vec<_>>()) * 3.0).max(1.0);
    let mut s = i.clone();
    s.sort_by(|a, b| a.gt.total_cmp(&b.gt));
    for q in s {
        let rad = 3.0 + (q.tt / tm * 9.0).min(9.0) as f32;
        let c = Pos2::new(x(q.s), y(q.z));
        p.circle(c, rad, rgb(oreworks::warna::col_r(q.gt, 0.2, 8.0)), Stroke::new(if q.src == "GC" { 0.7 } else { 1.6 }, if q.gt >= a.cut { Color32::from_gray(0x22) } else { Color32::from_gray(0xbb) }));
        pts.push((c, rad, format!("{} · {}\n{}–{} m · tebal {} m\n{} {} · GT {} · RL {}", q.id, q.d, ogf(q.f, 1), ogf(q.t, 1), ogf(q.tt, 2), crate::ui_unsur::uns(), ogf(q.au, 2), ogf(q.gt, 2), ogf(q.z, 0))));
    }
    teks(p, Pos2::new(b.left() + 6.0, b.top() + 14.0), &format!("Warna = GT {} (log 0,2 → 8) · ukuran ∝ tebal sebenarnya · garis tebal = lubang eksplorasi", crate::ui_unsur::gtu()), NAVY);
}

fn garis(p: &egui::Painter, v: Vec<Pos2>, s: Stroke, putus: bool) {
    if putus {
        p.extend(egui::Shape::dashed_line(&v, s, 5.0, 3.0));
    } else {
        p.add(egui::Shape::line(v, s));
    }
}

fn grafik_pr(p: &egui::Painter, r: Rect, a: &StateAnalisis, pts: &mut Pts) {
    let i = pilih(a);
    if i.is_empty() {
        return;
    }
    let bw = if a.bin > 0.0 { a.bin } else { 25.0 };
    let rr = an::profil_strike(&i, bw);
    let (k0, k1) = ((rr[0][0] / bw - 0.5).round(), (rr[rr.len() - 1][0] / bw - 0.5).round());
    let xr = [k0 * bw - 5.0, (k1 + 1.0) * bw + 5.0];
    let h = (r.height() - 80.0) * 0.5;
    let b1 = Rect::from_min_size(r.min + egui::vec2(60.0, 16.0), egui::vec2(r.width() - 110.0, h));
    let b2 = Rect::from_min_size(Pos2::new(b1.left(), b1.bottom() + 30.0), egui::vec2(b1.width(), h));
    let gm = rr.iter().map(|q| q[2]).fold(0.1, f64::max) * 1.1;
    let tmx = rr.iter().map(|q| q[3]).fold(0.5, f64::max) * 1.1;
    let (x, y) = sumbu(p, b1, xr, [0.0, gm], "", &format!("GT med ({})", crate::ui_unsur::gtu()));
    let or = Color32::from_rgb(0xc2, 0x54, 0x0a);
    let bl = Color32::from_rgb(0x1f, 0x77, 0xb4);
    garis(p, rr.iter().map(|q| Pos2::new(x(q[0]), y(q[2]))).collect(), Stroke::new(2.0, or), false);
    for q in &rr {
        let c = Pos2::new(x(q[0]), y(q[2]));
        p.circle_filled(c, 3.0, or);
        pts.push((c, 5.0, format!("Bin {} m · {} intercept\nGT med {} · tebal {} m · {} {}\nRL {}–{}", ogf(q[0], 0), q[1], ogf(q[2], 2), ogf(q[3], 2), crate::ui_unsur::uns(), ogf(q[4], 2), ogf(q[5], 0), ogf(q[6], 0))));
    }
    let yt = |v: f64| b1.bottom() - (v / tmx) as f32 * b1.height();
    garis(p, rr.iter().map(|q| Pos2::new(x(q[0]), yt(q[3]))).collect(), Stroke::new(1.0, bl), true);
    for v in [0.0, tmx / 2.0, tmx] {
        p.text(Pos2::new(b1.right() + 4.0, yt(v)), egui::Align2::LEFT_CENTER, ogf(v, 1), egui::FontId::proportional(10.0), bl);
    }
    p.text(Pos2::new(b1.right() + 4.0, b1.top()), egui::Align2::LEFT_TOP, "tebal (m)", egui::FontId::proportional(10.0), bl);
    teks(p, Pos2::new(b1.left() + 6.0, b1.top() + 14.0), "GT median per bin", or);
    teks(p, Pos2::new(b1.left() + 130.0, b1.top() + 14.0), "- - tebal sebenarnya median", bl);
    let zr = [rr.iter().map(|q| q[5]).fold(f64::INFINITY, f64::min) - 5.0, rr.iter().map(|q| q[6]).fold(f64::NEG_INFINITY, f64::max) + 5.0];
    let (x, y) = sumbu(p, b2, xr, zr, &format!("Jarak sepanjang strike (m) · bin {} m", ogf(bw, 3)), "RL intercept (m)");
    if rr.len() >= 2 {
        // pita puncak–dasar: dipecah per bin agar cembung
        for w in rr.windows(2) {
            let q = [Pos2::new(x(w[0][0]), y(w[0][6])), Pos2::new(x(w[1][0]), y(w[1][6])), Pos2::new(x(w[1][0]), y(w[1][5])), Pos2::new(x(w[0][0]), y(w[0][5]))];
            p.add(egui::Shape::convex_polygon(q.to_vec(), Color32::from_rgba_unmultiplied(0x1f, 0x2d, 0x6b, 38), Stroke::NONE));
        }
    }
    for k in [6usize, 5] {
        garis(p, rr.iter().map(|q| Pos2::new(x(q[0]), y(q[k]))).collect(), Stroke::new(1.5, NAVY), false);
    }
    teks(p, Pos2::new(b2.left() + 6.0, b2.top() + 14.0), "Puncak & dasar intercept per bin", NAVY);
}

fn grafik_jn(p: &egui::Painter, r: Rect, a: &StateAnalisis) {
    let zs = &a.og.zones;
    let mg: Vec<_> = zs.iter().filter(|z| z.nd >= 2).collect();
    let sg: Vec<_> = zs.iter().filter(|z| z.nd < 2).collect();
    let bw2 = (r.width() - 120.0) / 3.0;
    let ss: [(&str, fn(&an::Zona) -> f64); 3] = [("GT", |z| z.gt), ("Tebal sepanjang lubang (m)", |z| z.l), ("tertimbang", |z| z.au)];
    for (i, (nm, f)) in ss.iter().enumerate() {
        let va = an::med(&mg.iter().map(|z| f(z)).collect::<Vec<_>>());
        let vb = an::med(&sg.iter().map(|z| f(z)).collect::<Vec<_>>());
        let n0 = |v: f64| if v.is_nan() { 0.0 } else { v };
        let mx = n0(va).max(n0(vb)).max(0.01) * 1.2;
        let b3 = Rect::from_min_size(r.min + egui::vec2(60.0 + i as f32 * bw2, 30.0), egui::vec2(bw2 - 50.0, r.height() - 90.0));
        p.rect_stroke(b3, 0.0, Stroke::new(1.0, SUMBU), egui::StrokeKind::Inside);
        for (j, (v, c, l)) in [(va, Color32::from_rgb(0xe0, 0x40, 0xfb), "Pertemuan ≥2"), (vb, SUMBU, "Vein tunggal")].into_iter().enumerate() {
            let h = (n0(v) / mx) as f32 * b3.height();
            let bx = b3.left() + 10.0 + j as f32 * (b3.width() / 2.0 - 5.0);
            p.rect_filled(Rect::from_min_size(Pos2::new(bx, b3.bottom() - h), egui::vec2((b3.width() / 2.0 - 20.0).max(2.0), h)), 0.0, c);
            p.text(Pos2::new(bx, b3.bottom() - h - 4.0), egui::Align2::LEFT_BOTTOM, ogf(v, 2), egui::FontId::proportional(11.0), Color32::from_gray(0x22));
            p.text(Pos2::new(bx, b3.bottom() + 2.0), egui::Align2::LEFT_TOP, l, egui::FontId::proportional(10.0), Color32::from_gray(0x22));
        }
        let nm = match *nm {
            "GT" => format!("GT ({})", crate::ui_unsur::gtu()),
            "tertimbang" => crate::ui_unsur::gt(&format!("{} tertimbang", crate::ui_unsur::uns())),
            x => x.to_string(),
        };
        teks(p, Pos2::new(b3.left(), b3.top() - 6.0), &format!("{nm} · median"), NAVY);
    }
    let r1 = an::med(&mg.iter().map(|z| z.gt).collect::<Vec<_>>()) / an::med(&sg.iter().map(|z| z.gt).collect::<Vec<_>>());
    let r2 = an::med(&mg.iter().map(|z| z.au).collect::<Vec<_>>()) / an::med(&sg.iter().map(|z| z.au).collect::<Vec<_>>());
    teks(
        p,
        Pos2::new(r.left() + 60.0, r.bottom() - 10.0),
        &format!(
            "Zona: {} · pertemuan ≥ 2 vein: {} ({}%) · rasio GT {}× · rasio {} {}× · jarak gabung {} m",
            zs.len(),
            mg.len(),
            ogf(mg.len() as f64 / zs.len().max(1) as f64 * 100.0, 0),
            ogf(r1, 2),
            crate::ui_unsur::uns(),
            ogf(r2, 2),
            ogf(a.jgap, 2)
        ),
        Color32::from_gray(0x33),
    );
}

fn panel_ut(ui: &mut egui::Ui, a: &mut StateAnalisis, ulang: &mut bool) {
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new("Zona belum teruji GC").strong());
        ui.label(RichText::new("(dasar lubang GC per bin strike → RL target)").small().color(crate::tema::redup()));
    });
    let u = &mut a.ut;
    ui.horizontal_wrapped(|ui| {
        ui.label("Strike");
        ui.add(egui::DragValue::new(&mut u.az).speed(1.0).suffix(" °"));
        ui.label("· dip");
        ui.add(egui::DragValue::new(&mut u.dip).speed(1.0).range(1.0..=90.0).suffix(" °"));
        ui.label("(ke kanan strike) · sampai RL");
        ui.add(egui::DragValue::new(&mut u.rlt).speed(1.0));
        ui.label("· bin");
        ui.add(egui::DragValue::new(&mut u.bw).speed(1.0).range(1.0..=10000.0).suffix(" m"));
        ui.label("· min lubang");
        ui.add(egui::DragValue::new(&mut u.mn).range(1..=1000));
    });
    ui.horizontal_wrapped(|ui| {
        ui.label("Dasar GC per bin");
        egui::ComboBox::from_id_salt("ustat")
            .selected_text(match u.stat.as_str() {
                "p25" => "Persentil 25 (lebih dalam)",
                "min" => "Terdalam (paling konservatif)",
                _ => "Median",
            })
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut u.stat, "med".to_string(), "Median");
                ui.selectable_value(&mut u.stat, "p25".to_string(), "Persentil 25 (lebih dalam)");
                ui.selectable_value(&mut u.stat, "min".to_string(), "Terdalam (paling konservatif)");
            });
        ui.checkbox(&mut a.ut_gc, "Trajektori GC");
        ui.checkbox(&mut a.ut_pdh, "Trajektori PDH/eksplorasi");
        ui.checkbox(&mut a.ut_col, "Collar");
        ui.checkbox(&mut a.ut_id, "Hole ID eksplorasi");
        if ui.button("Hitung ulang").clicked() {
            *ulang = true;
        }
    });
}

fn grafik_ut(p: &egui::Painter, r: Rect, a: &StateAnalisis, pts: &mut Pts) {
    let dasar: Vec<[f64; 3]> = a.ut_lub.iter().filter(|l| l.1 && !l.2.is_empty()).map(|l| l.2[l.2.len() - 1]).collect();
    if dasar.is_empty() {
        p.text(r.center(), egui::Align2::CENTER_CENTER, "Tidak ada lubang GC", egui::FontId::proportional(12.0), Color32::from_gray(0x88));
        return;
    }
    let u = &a.ut;
    let (s, rr, cx, cy) = an::ut_profil(&dasar, u);
    let b = Rect::from_min_size(r.min + egui::vec2(60.0, 16.0), egui::vec2(r.width() - 90.0, r.height() - 58.0));
    let xs = minmax(s.iter().map(|q| q[0]));
    let zmin = s.iter().map(|q| q[1]).fold(u.rlt, f64::min);
    let zmax = a.ut_lub.iter().filter(|l| l.1 && !l.2.is_empty()).map(|l| l.2[0][2]).chain(s.iter().map(|q| q[1])).fold(f64::NEG_INFINITY, f64::max);
    let (x, y) = sumbu(p, b, [xs[0] - 10.0, xs[1] + 10.0], [zmin - 15.0, zmax + 8.0], &format!("Jarak sepanjang strike (m) → {}", oreworks::struktur::dir_n(u.az)), "RL (m)");
    // isian kuning: dasar GC (di atas RL target) → RL target
    let atas: Vec<&[f64; 3]> = rr.iter().filter(|q| q[1] > u.rlt).collect();
    for w in atas.windows(2) {
        let q = vec![Pos2::new(x(w[0][0]), y(u.rlt)), Pos2::new(x(w[0][0]), y(w[0][1])), Pos2::new(x(w[1][0]), y(w[1][1])), Pos2::new(x(w[1][0]), y(u.rlt))];
        p.add(egui::Shape::convex_polygon(q, Color32::from_rgba_unmultiplied(255, 212, 59, 115), Stroke::NONE));
    }
    let pk = p.with_clip_rect(b);
    let az = u.az.to_radians();
    let sv = [az.sin(), az.cos()];
    let mut dipakai: Vec<Pos2> = Vec::new();
    for (id, gc, tr) in &a.ut_lub {
        if tr.is_empty() || (if *gc { !a.ut_gc } else { !a.ut_pdh }) && !a.ut_col {
            continue;
        }
        let pt = |q: &[f64; 3]| Pos2::new(x((q[0] - cx) * sv[0] + (q[1] - cy) * sv[1]), y(q[2]));
        if if *gc { a.ut_gc } else { a.ut_pdh } {
            let st = if *gc { Stroke::new(0.8, Color32::from_rgba_unmultiplied(120, 130, 150, 89)) } else { Stroke::new(1.4, Color32::from_rgba_unmultiplied(30, 30, 30, 204)) };
            pk.add(egui::Shape::line(tr.iter().map(pt).collect(), st));
        }
        let c0 = pt(&tr[0]);
        if a.ut_col {
            pk.add(egui::Shape::convex_polygon(vec![c0 + egui::vec2(0.0, -4.0), c0 + egui::vec2(-3.0, 2.0), c0 + egui::vec2(3.0, 2.0)], if *gc { Color32::from_rgb(0x15, 0x65, 0xc0) } else { Color32::from_gray(0x11) }, Stroke::NONE));
        }
        if !*gc && a.ut_id && a.ut_pdh {
            let q = c0 + egui::vec2(3.0, -5.0);
            let tw = id.len() as f32 * 5.0;
            if !dipakai.iter().any(|d| (d.x - q.x).abs() < tw && (d.y - q.y).abs() < 10.0) {
                dipakai.push(q);
                pk.text(q, egui::Align2::LEFT_BOTTOM, id, egui::FontId::proportional(9.0), Color32::from_gray(0x11));
            }
        }
    }
    for q in &s {
        p.rect_filled(Rect::from_center_size(Pos2::new(x(q[0]), y(q[1])), egui::vec2(3.0, 3.0)), 0.0, Color32::from_rgb(0xe6, 0x51, 0x00));
    }
    p.add(egui::Shape::line(rr.iter().map(|q| Pos2::new(x(q[0]), y(q[1]))).collect(), Stroke::new(2.0, NAVY)));
    for q in &rr {
        let c = Pos2::new(x(q[0]), y(q[1]));
        p.circle_filled(c, 3.0, NAVY);
        pts.push((c, 5.0, format!("Bin {} m · {} lubang GC\nDasar GC RL {}", ogf(q[0], 0), q[2], ogf(q[1], 0))));
    }
    let st = match u.stat.as_str() {
        "p25" => "persentil 25",
        "min" => "terdalam",
        _ => "median",
    };
    teks(p, Pos2::new(b.left() + 6.0, b.top() + 14.0), &format!("Titik oranye = dasar (EOH) lubang GC · garis = {st} dasar GC per bin {} m (≥ {} lubang) · kuning = zona belum teruji sampai RL {} (garis merah)", ogf(u.bw, 3), u.mn, ogf(u.rlt, 3)), NAVY);
    let rl = y(u.rlt);
    p.extend(egui::Shape::dashed_line(&[Pos2::new(b.left(), rl), Pos2::new(b.right(), rl)], Stroke::new(1.0, Color32::from_rgb(0xc6, 0x28, 0x28)), 6.0, 4.0));
}

fn panel_env(ui: &mut egui::Ui, a: &mut StateAnalisis, origin: [f64; 3]) {
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new("Envelope adaptif").strong());
        ui.label(RichText::new("(RBF linear dari intercept per domain: bidang tengah ± ½ tebal sebenarnya)").small().color(crate::tema::redup()));
    });
    let e0 = a.env.clone();
    ui.horizontal_wrapped(|ui| {
        ui.label("GT min");
        ui.add(egui::DragValue::new(&mut a.env.gt).speed(0.05).range(0.0..=1e6));
        ui.label("g/t·m · grid");
        ui.add(egui::DragValue::new(&mut a.env.grid).speed(0.5).range(1.0..=1000.0).suffix(" m"));
        ui.label("· jangkauan");
        ui.add(egui::DragValue::new(&mut a.env.jangkau).speed(1.0).range(1.0..=10000.0).suffix(" m"));
        ui.label("· min intercept");
        ui.add(egui::DragValue::new(&mut a.env.min).speed(1.0).range(4.0..=10000.0));
    });
    ui.horizontal(|ui| {
        ui.checkbox(&mut a.env_auto, "Hitung ulang envelope saat data berubah");
        if ui.button("Hitung envelope sekarang").clicked() {
            a.paksa_env = true;
        }
    });
    if a.env != e0 && a.env_auto {
        a.paksa_env = true;
    }
    ui.label(RichText::new(format!("Envelope GT ≥ {} g/t·m · {} domain (adaptif) · {}", ogf(a.env.gt, 3), a.lapis.env.len(), a.env_ket).replacen("g/t·m", &crate::ui_unsur::gtu(), 1)).small().color(crate::tema::redup()));
    ui.separator();
    let rows = an::tabel_env(&a.lapis.env, origin);
    egui::Grid::new("tenv").striped(true).num_columns(8).spacing([14.0, 4.0]).show(ui, |ui| {
        for h in ["Domain".to_string(), "Titik lembar".into(), "Segitiga".into(), format!("{} min", crate::ui_unsur::uns()), format!("{} median", crate::ui_unsur::uns()), format!("{} maks", crate::ui_unsur::uns()), "RL min".into(), "RL maks".into()] {
            ui.label(RichText::new(h).strong());
        }
        ui.end_row();
        for (d, nv, nt, v) in &rows {
            ui.label(d);
            ui.label(nv.to_string());
            ui.label(nt.to_string());
            for (k, x) in v.iter().enumerate() {
                ui.label(ogf(*x, if k >= 3 { 0 } else { 2 }));
            }
            ui.end_row();
        }
    });
    if rows.is_empty() {
        ui.label(RichText::new("Belum ada envelope. Klik \"Hitung envelope sekarang\".").small().color(crate::tema::redup()));
    }
}

const PVCOL: [Color32; 6] = [
    Color32::from_rgb(0x2f, 0x5d, 0x9e),
    Color32::from_rgb(0xc8, 0x90, 0x2f),
    Color32::from_rgb(0x3f, 0x8a, 0x46),
    Color32::from_rgb(0xc0, 0x39, 0x2b),
    Color32::from_rgb(0x8e, 0x44, 0xad),
    Color32::from_rgb(0x16, 0xa0, 0x85),
];

fn panel_pv(ui: &mut egui::Ui, a: &mut StateAnalisis, csv: &mut bool) {
    ui.horizontal_wrapped(|ui| {
        ui.label("Domain");
        let t = match a.pv_dom.as_str() {
            "*" => "Semua domain (di dalam intercept)".to_string(),
            "" => "Semua sampel (tanpa filter domain)".to_string(),
            d => d.to_string(),
        };
        egui::ComboBox::from_id_salt("pvdom").selected_text(t).show_ui(ui, |ui| {
            ui.selectable_value(&mut a.pv_dom, "*".into(), "Semua domain (di dalam intercept)");
            ui.selectable_value(&mut a.pv_dom, String::new(), "Semua sampel (tanpa filter domain)");
            for d in &a.og.doms {
                ui.selectable_value(&mut a.pv_dom, d.clone(), d);
            }
        });
        ui.label("Sumbu");
        egui::ComboBox::from_id_salt("pvax").selected_text(if a.pv_dt { "Kedalaman dari topografi" } else { "RL" }).show_ui(ui, |ui| {
            ui.selectable_value(&mut a.pv_dt, false, "RL");
            ui.selectable_value(&mut a.pv_dt, true, "Kedalaman dari topografi");
        });
        ui.label("Pita");
        ui.add(egui::DragValue::new(&mut a.pv_bw).speed(0.5).range(1.0..=1000.0).suffix(" m"));
        ui.label("· min sampel per pita");
        ui.add(egui::DragValue::new(&mut a.pv_min).speed(0.2).range(1.0..=1000.0));
    });
    let els = a.pv_els.clone();
    let gcols = a.pv_gcols.clone();
    let Some(s) = a.pv_s.as_mut() else { return };
    let mut hapus = None;
    egui::Grid::new("pvcfg").num_columns(4).spacing([8.0, 3.0]).show(ui, |ui| {
        for (i, p) in s.iter_mut().enumerate() {
            ui.label((i + 1).to_string());
            let jenis = [("el", "Unsur"), ("rat", "Rasio"), ("sum", "Jumlah"), ("cat", "% kode geologi")];
            egui::ComboBox::from_id_salt(("pvt", i)).width(120.0).selected_text(jenis.iter().find(|j| j.0 == p.t).map(|j| j.1).unwrap_or("")).show_ui(ui, |ui| {
                for (k, nm) in jenis {
                    if k == "cat" && gcols.is_empty() {
                        continue;
                    }
                    if ui.selectable_label(p.t == k, nm).clicked() && p.t != k {
                        p.t = k.into();
                        if k == "cat" {
                            p.col = gcols[0].clone();
                            p.c.clear();
                        } else {
                            if p.a.is_empty() {
                                p.a = "Au".into();
                            }
                            if k != "el" && p.b.is_empty() {
                                p.b = "Au".into();
                            }
                        }
                    }
                }
            });
            ui.horizontal_wrapped(|ui| {
                ui.set_max_width(560.0);
                if p.t == "cat" {
                    egui::ComboBox::from_id_salt(("pvc", i)).selected_text(p.col.clone()).show_ui(ui, |ui| {
                        for c in &gcols {
                            if ui.selectable_label(&p.col == c, c).clicked() && &p.col != c {
                                p.col = c.clone();
                                p.c.clear();
                            }
                        }
                    });
                    for k in a.pv_kode.get(&p.col).cloned().unwrap_or_default() {
                        let mut on = p.c.contains(&k);
                        if ui.checkbox(&mut on, &k).changed() {
                            p.c.retain(|x| x != &k);
                            if on {
                                p.c.push(k.clone());
                            }
                        }
                    }
                } else {
                    let pilih = |ui: &mut egui::Ui, id: (&str, usize), v: &mut String| {
                        egui::ComboBox::from_id_salt(id).selected_text(v.clone()).show_ui(ui, |ui| {
                            for e in &els {
                                ui.selectable_value(v, e.clone(), e);
                            }
                        });
                    };
                    pilih(ui, ("pva", i), &mut p.a);
                    if p.t != "el" {
                        ui.label(if p.t == "rat" { "/" } else { "+" });
                        pilih(ui, ("pvb", i), &mut p.b);
                    }
                }
            });
            if ui.small_button("✕").clicked() {
                hapus = Some(i);
            }
            ui.end_row();
        }
    });
    if let Some(i) = hapus {
        s.remove(i);
    }
    ui.horizontal(|ui| {
        if ui.add_enabled(s.len() < 6, egui::Button::new("+ Panel")).clicked() {
            s.push(an::PanelPv::el("Au"));
        }
        if ui.add_enabled(!a.pv.k.is_empty(), egui::Button::new("⇩ CSV")).clicked() {
            *csv = true;
        }
    });
}

fn grafik_pv(p: &egui::Painter, r: Rect, a: &StateAnalisis) {
    let s = a.pv_s.as_deref().unwrap_or(&[]);
    let rr = &a.pv;
    let dn = match a.pv_dom.as_str() {
        "*" => "semua domain".to_string(),
        "" => "semua sampel".to_string(),
        d => d.to_string(),
    };
    p.text(
        Pos2::new(r.center().x, r.top() + 6.0),
        egui::Align2::CENTER_TOP,
        format!("Profil {} per pita {} m · {dn} · {} interval (angka kecil = jumlah sampel)", if a.pv_dt { "kedalaman dari topografi" } else { "vertikal" }, ogf(rr.bw, 3), ogf(rr.ns as f64, 0)),
        egui::FontId::proportional(12.0),
        NAVY,
    );
    let n = s.len();
    if n == 0 || rr.k.is_empty() {
        p.text(r.center(), egui::Align2::CENTER_CENTER, if n > 0 { "Tidak ada sampel untuk pilihan ini (cek sumber domain di tab Domain)." } else { "Tambah panel dulu." }, egui::FontId::proportional(13.0), Color32::from_gray(0x88));
        return;
    }
    let (l0, t0, bm) = (58.0f32, 30.0f32, 46.0f32);
    let pw = (r.width() - l0 - 10.0) / n as f32;
    let y0 = rr.k[0] as f64 * rr.bw;
    let y1 = (rr.k[rr.k.len() - 1] + 1) as f64 * rr.bw;
    let h = r.height() - t0 - bm;
    let yv = |z: f64| r.top() + t0 + h * (1.0 - ((z - y0) / if y1 - y0 != 0.0 { y1 - y0 } else { 1.0 }) as f32);
    let sy = an::sc_nice(y1 - y0);
    let f9 = egui::FontId::proportional(9.0);
    for (j, sp) in s.iter().enumerate() {
        let vs: Vec<f64> = rr.v.get(j).map(|v| v.iter().cloned().filter(|x| x.is_finite()).collect()).unwrap_or_default();
        let bx = r.left() + l0 + j as f32 * pw + 6.0;
        let bw2 = pw - 14.0;
        let lo = vs.iter().cloned().fold(0.0f64, f64::min);
        let mut hi = if vs.is_empty() { 1.0 } else { vs.iter().cloned().fold(f64::NEG_INFINITY, f64::max) };
        if hi <= lo {
            hi = lo + 1.0;
        }
        hi += (hi - lo) * 0.08;
        let x = |v: f64| bx + ((v - lo) / (hi - lo)) as f32 * bw2;
        let sx = an::sc_nice(hi - lo);
        let mut v = (lo / sx).ceil() * sx;
        while v <= hi {
            p.line_segment([Pos2::new(x(v), r.top() + t0), Pos2::new(x(v), r.bottom() - bm)], Stroke::new(1.0, GRID));
            p.text(Pos2::new(x(v), r.bottom() - bm + 3.0), egui::Align2::CENTER_TOP, ogf(v, if sx < 1.0 { 2 } else { 0 }), f9.clone(), LBL);
            v += sx;
        }
        let mut z = (y0 / sy).ceil() * sy;
        while z <= y1 {
            p.line_segment([Pos2::new(bx, yv(z)), Pos2::new(bx + bw2, yv(z))], Stroke::new(1.0, GRID));
            if j == 0 {
                p.text(Pos2::new(r.left() + l0 - 8.0, yv(z)), egui::Align2::RIGHT_CENTER, crate::oreworks_js(if a.pv_dt { -z } else { z }), egui::FontId::proportional(10.0), LBL);
            }
            z += sy;
        }
        p.line_segment([Pos2::new(bx, r.top() + t0), Pos2::new(bx, r.bottom() - bm)], Stroke::new(1.0, Color32::from_gray(0x33)));
        let col = PVCOL[j % 6];
        let mut seg: Vec<Pos2> = Vec::new();
        for (i, k) in rr.k.iter().enumerate() {
            let v = rr.v[j][i];
            if !v.is_finite() {
                if seg.len() > 1 {
                    p.add(egui::Shape::line(std::mem::take(&mut seg), Stroke::new(1.6, col)));
                }
                seg.clear();
                continue;
            }
            seg.push(Pos2::new(x(v), yv((*k as f64 + 0.5) * rr.bw)));
        }
        if seg.len() > 1 {
            p.add(egui::Shape::line(seg, Stroke::new(1.6, col)));
        }
        for (i, k) in rr.k.iter().enumerate() {
            let v = rr.v[j][i];
            if !v.is_finite() {
                continue;
            }
            let c = Pos2::new(x(v), yv((*k as f64 + 0.5) * rr.bw));
            p.circle_filled(c, 2.8, col);
            p.text(c + egui::vec2(4.0, 2.0), egui::Align2::LEFT_CENTER, rr.n[i].to_string(), egui::FontId::proportional(7.0), Color32::from_gray(0x86));
        }
        let lb = sp.label();
        let lb = if lb.chars().count() > 38 { lb.chars().take(37).collect::<String>() + "…" } else { lb };
        p.text(Pos2::new(bx + bw2 / 2.0, r.bottom() - bm + 16.0), egui::Align2::CENTER_TOP, lb, egui::FontId::proportional(10.0), NAVY);
    }
    let yl = if a.pv_dt { "Kedalaman dari topografi (m)" } else { "RL (m)" };
    let g = p.layout_no_wrap(yl.to_string(), egui::FontId::proportional(11.0), NAVY);
    let w = g.size().x;
    p.add(egui::epaint::TextShape::new(Pos2::new(r.left() + 6.0, r.top() + t0 + h / 2.0 + w / 2.0), g, NAVY).with_angle(-std::f32::consts::FRAC_PI_2));
}

fn tabel_pv(ui: &mut egui::Ui, a: &StateAnalisis) {
    let s = a.pv_s.as_deref().unwrap_or(&[]);
    let rr = &a.pv;
    if rr.k.is_empty() {
        return;
    }
    let f2 = |v: f64| if v.is_finite() { ogf(v, if v.abs() < 10.0 { 3 } else { 1 }) } else { "–".into() };
    {
        egui::Grid::new("tpv").striped(true).num_columns(2 + s.len()).spacing([14.0, 3.0]).show(ui, |ui| {
            ui.label(RichText::new(if rr.dt { "Pita kedalaman" } else { "Pita RL" }).strong());
            ui.label(RichText::new("n").strong());
            for sp in s {
                ui.label(RichText::new(sp.label()).strong());
            }
            ui.end_row();
            for i in (0..rr.k.len()).rev() {
                let k = rr.k[i] as f64;
                let js = crate::oreworks_js;
                ui.label(if rr.dt { format!("{}–{}", js(-(k + 1.0) * rr.bw), js(-k * rr.bw)) } else { format!("{}–{}", js(k * rr.bw), js((k + 1.0) * rr.bw)) });
                ui.label(rr.n[i].to_string());
                for j in 0..s.len() {
                    ui.label(f2(rr.v.get(j).and_then(|v| v.get(i)).copied().unwrap_or(f64::NAN)));
                }
                ui.end_row();
            }
        });
    }
}
