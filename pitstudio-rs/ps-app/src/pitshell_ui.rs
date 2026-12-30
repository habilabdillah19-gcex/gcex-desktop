//! Jendela Optimasi pit shell (tahap 13b) — padanan Edit Otomatis → 7 (a99c / a100) Pit Studio HTML 0.1.39:
//! data = pit hasil *Buat pit* (pit eksisting + lantai), topografi, block model (atribut kadar / SG dari Properti block model);
//! wilayah lantai pushback = poligon area yang digambar, atau tapak pit bila belum digambar (`shell_lanjut.rs`). Hitung di thread latar; tabel kandidat lantai
//! dan shell bersarang (RF); shell terpilih tampil di 3D sebagai lantai per kolom. Mesin: `ps_core::pitshell` (paritas HTML diuji).

use super::*;
use std::sync::{Arc, Mutex};
use ps_core::pitshell::{self as psh, HasilRun, Isian, Kisi, NilaiA, Voxel};

type KerjaPsh = Arc<Mutex<Option<Result<HasilPsh, String>>>>;

pub struct HasilPsh {
    pub g: Kisi,
    pub v: Voxel,
    pub r: HasilRun,
    pub a: Vec<NilaiA>,
    pub mk: Option<Vec<f64>>,
    pub p: Isian,
    pub ms: u128,
    pub n_blok: usize,
    /// mode kaji ulang: sel sisa pit final (`R.pd.M`)
    pub final_: Option<Vec<bool>>,
    /// dibuka dari project: tanpa voxel, jadi tidak bisa dijadikan desain
    pub arsip: bool,
    /// arsip: jumlah sel tiap kandidat (selnya sendiri hanya tersimpan untuk yang terpilih)
    pub n_sel: Vec<usize>,
    /// RL lantai pit & RL acuan biaya
    pub zf: f64,
    pub zref: f64,
}

#[derive(Default)]
pub struct PshUi {
    pub buka: bool,
    pub p: Isian,
    pub rf_on: bool,
    pub rf: (f64, f64, f64),
    pub geo: bool,
    pub jalan: Option<KerjaPsh>,
    pub hasil: Option<HasilPsh>,
    /// baris terpilih: indeks ke daftar gabungan kandidat lalu shell
    pub pilih: Option<usize>,
    pub galat: String,
    /// atribut yang dipakai hitungan terakhir (teks)
    pub attr: String,
    /// cara Jadikan desain: false = Pit final dari lantai shell (bawaan), true = Push Back / Perdalam pit sekarang
    pub cara_push: bool,
    /// hasil Ekspor shell terakhir (teks ringkas, ok)
    pub ekspor: Option<(String, bool)>,
    /// permukaan & garis shell disembunyikan dari 3D
    pub sembunyi: bool,
    /// poligon area (cincin dunia); kosong = tapak pit
    pub wil: Vec<Vec<[f64; 2]>>,
    pub batal: Arc<std::sync::atomic::AtomicBool>,
    /// *Jadikan desain* (dari lantai shell) sedang dibangun: (pit lama, RL lantai, nilai pit lama, nilai shell)
    pub nilai_desain: Option<(usize, f64, [NilaiA; 2])>,
    /// perbandingan desain baru / pit lama / shell
    pub banding_desain: Option<(f64, [NilaiA; 3])>,
    /// skala warna nilai kolom yang sedang tampil (USD/m²)
    pub sk: Option<f64>,
}

impl PshUi {
    fn baris(&self) -> Vec<(&psh::ShellOut, Option<&NilaiA>)> {
        let Some(h) = &self.hasil else { return Vec::new() };
        h.r.kand.iter().chain(h.r.shell.iter()).enumerate().map(|(i, s)| (s, h.a.get(i))).collect()
    }
}

impl App {
    pub(super) fn buka_pitshell(&mut self) {
        if self.psh.rf == (0.0, 0.0, 0.0) {
            self.psh.rf = (0.5, 1.2, 0.1);
        }
        self.psh.buka = true;
    }

    pub(super) fn mulai_pitshell(&mut self) {
        self.psh.galat.clear();
        if self.psh.rf == (0.0, 0.0, 0.0) {
            self.psh.rf = (0.5, 1.2, 0.1);
        }
        // kait uji: PITSTUDIO_SHELL_RF=1 → shell bersarang (RF) aktif
        if std::env::var("PITSTUDIO_SHELL_RF").is_ok_and(|v| v == "1") {
            self.psh.rf_on = true;
        }
        // kait uji: PITSTUDIO_SHELL_ISI="ulang;geo;b=10;d=30;harga=1500;wil=e,n/e,n/…"
        if let Ok(v) = std::env::var("PITSTUDIO_SHELL_ISI") {
            for q in v.split(';') {
                let (k, x) = q.split_once('=').unwrap_or((q, ""));
                match (k, x.parse::<f64>()) {
                    ("ulang", _) => self.psh.p.ulang = true,
                    ("geo", _) => self.psh.geo = true,
                    ("b", Ok(x)) => self.psh.p.b = x,
                    ("d", Ok(x)) => self.psh.p.d = x,
                    ("harga", Ok(x)) => self.psh.p.price = x,
                    ("wil", _) if self.psh.wil.is_empty() => {
                        let r: Vec<[f64; 2]> = x.split('/').filter_map(|p| p.split_once(',')).filter_map(|(a, b)| Some([a.parse().ok()?, b.parse().ok()?])).collect();
                        self.psh_tambah_wilayah(&r);
                    }
                    _ => {}
                }
            }
        }
        let Some(pf) = self.pf.hasil.clone() else {
            self.psh.galat = t("Buat pit dulu (▶ Buat pit): pit eksisting dan lantainya menjadi dasar pendalaman / pushback.").into();
            return;
        };
        let Some(m) = self.lapisan.iter().find_map(|l| l.bm.as_ref()) else {
            self.psh.galat = t("Muat block model dulu (Impor → Block model).").into();
            return;
        };
        // atribut kadar / SG: dari Properti block model; bila belum dipilih, tebak (au / kadar / grade, sg)
        let (attr, sg_attr) = match &self.aturan_ui {
            Some(a) => (a.attr.clone(), a.sg.clone()),
            None => {
                let ks: Vec<&String> = m.num.keys().collect();
                let cari = |c: &[&str]| ks.iter().find(|k| c.iter().any(|x| k.eq_ignore_ascii_case(x))).map(|k| k.to_string());
                (cari(&["au", "kadar", "grade", "cu", "ni"]).or_else(|| ks.first().map(|k| k.to_string())).unwrap_or_default(), cari(&["sg", "density", "bd"]))
            }
        };
        let Some(gr) = m.num.get(&attr) else {
            self.psh.galat = tr!("Atribut kadar \"{}\" tidak ada di block model.", attr);
            return;
        };
        self.psh.attr = format!("{attr}{}", sg_attr.as_ref().map_or(String::new(), |s| format!(" · SG {s}")));
        let mut p = self.psh.p.clone();
        p.rf = self.psh.rf_on.then_some(self.psh.rf);
        if let Err(e) = p.cek() {
            self.psh.galat = e;
            return;
        }
        let rfl = match p.rf_list() {
            Ok(l) => l,
            Err(e) => {
                self.psh.galat = e;
                return;
            }
        };
        let topo = |e: f64, n: f64| pf.topo_z(e, n);
        let pit = |e: f64, n: f64| pf.surf_zf(e, n);
        let geo = if self.psh.geo {
            match self.psh_sudut() {
                Ok(f) => Some(f),
                Err(e) => {
                    self.psh.galat = e;
                    return;
                }
            }
        } else {
            None
        };
        let sr_fn: Option<&dyn Fn(f64) -> f64> = geo.as_ref().map(|f| f as &dyn Fn(f64) -> f64);
        let wil = if self.psh.wil.is_empty() { &pf.hasil.foot } else { &self.psh.wil };
        let (g, ang_k, zref) = match psh::kisi_dari(&mut p, wil, &topo, &pit, pf.hasil.zmin, sr_fn) {
            Ok(x) => x,
            Err(e) => {
                self.psh.galat = e;
                return;
            }
        };
        // blok di kotak kisi (salinan ringan untuk thread)
        let (x1, y1, z1) = (g.x0 + g.nx as f64 * g.b, g.y0 + g.ny as f64 * g.b, g.zb + g.nz as f64 * g.b);
        let (mut bx, mut by, mut bz, mut bv, mut bs, mut bg, mut bu) = (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
        let sga = sg_attr.as_ref().and_then(|s| m.num.get(s));
        for q in 0..m.n {
            let (x, y, z) = (m.x[q], m.y[q], m.z[q]);
            let uk = [m.sx[q], m.sy[q], m.sz[q]];
            let [hx, hy, hz] = uk.map(|v| v as f64 / 2.0);
            if x + hx <= g.x0 || y + hy <= g.y0 || z + hz <= g.zb || x - hx >= x1 || y - hy >= y1 || z - hz >= z1 {
                continue;
            }
            bu.push(uk);
            bx.push(x);
            by.push(y);
            bz.push(z);
            bv.push(m.sx[q] as f64 * m.sy[q] as f64 * m.sz[q] as f64);
            bs.push(sga.map_or(f64::NAN, |s| s[q] as f64));
            bg.push(gr[q] as f64);
        }
        let pit_d = p.ulang.then(|| ps_core::shell_desain::kolom_final(&g, &pit));
        self.psh.banding_desain = None;
        let zf = pf.hasil.zmin;
        let batal = Arc::new(std::sync::atomic::AtomicBool::new(false));
        self.psh.batal = batal.clone();
        let k: KerjaPsh = Arc::new(Mutex::new(None));
        let k2 = k.clone();
        let o = psh::OpsiRun { ang: p.ang, ang_k, level: p.level, w: p.w, sr: p.sr, top: 10, rf: rfl };
        std::thread::spawn(move || {
            let t0 = std::time::Instant::now();
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
                let ec = psh::ekon(&p, &g, zref);
                let v = psh::agg(&g, &psh::BlokIn { x: &bx, y: &by, z: &bz, vol: &bv, uk: Some(&bu), sg: Some(&bs), gr: &bg }, &ec);
                // Batal: hitungan dihentikan dari dalam (panik terkendali tanpa jejak), ditangkap di bawah
                let mut henti = |_: f64, _: &str| {
                    if batal.load(std::sync::atomic::Ordering::Relaxed) {
                        std::panic::resume_unwind(Box::new("batal"));
                    }
                };
                let r = psh::run(&v, &g, &ec, &o, Some(&mut henti));
                let final_ = pit_d.map(|d| ps_core::shell_desain::dalam_final(&g, &v, &d));
                let mk = ec.mine_k.clone();
                let a = r.kand.iter().chain(r.shell.iter()).map(|s| psh::nilai_a(&v, &g, &p, mk.as_deref(), &s.cells)).collect();
                HasilPsh { g, v, r, a, mk, p, ms: t0.elapsed().as_millis(), n_blok: bx.len(), final_, arsip: false, n_sel: Vec::new(), zf, zref }
            }))
            .map_err(|e| if e.is::<&str>() && e.downcast_ref::<&str>() == Some(&"batal") { t("Hitungan dibatalkan.") } else { t("galat internal saat optimasi pit shell") }.to_string());
            if let Ok(mut s) = k2.lock() {
                *s = Some(r);
            }
        });
        self.psh.jalan = Some(k);
        self.pesan = t("Optimasi pit shell: mencari lantai pushback (min-cut per kandidat)…").into();
    }

    pub(super) fn cek_pitshell(&mut self, ctx: &egui::Context) {
        let Some(k) = &self.psh.jalan else { return };
        let r = k.lock().ok().and_then(|mut g| g.take());
        let Some(r) = r else {
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
            return;
        };
        self.psh.jalan = None;
        match r {
            Ok(h) => {
                self.pesan = tr!("Optimasi pit shell: {} kandidat lantai · {} blok · {} ms", h.r.n_kand, h.n_blok, h.ms);
                self.psh.pilih = (h.r.best >= 0).then_some(h.r.best as usize);
                self.psh.hasil = Some(h);
                self.kotor = true;
                // kait uji: PITSTUDIO_SHELL_EKSPOR=folder → ekspor shell terbaik
                if let Some(d) = std::env::var_os("PITSTUDIO_SHELL_EKSPOR").filter(|_| self.psh.pilih.is_some()) {
                    self.ekspor_shell(Some(d.into()));
                }
                // kait uji: PITSTUDIO_SHELL=3 → pilih shell terbaik lalu Jadikan desain
                if let Some(v) = std::env::var("PITSTUDIO_SHELL").ok().filter(|v| v == "3" || v == "4").filter(|_| self.psh.pilih.is_some()) {
                    self.psh.cara_push = v == "4";
                    self.jadikan_desain_shell();
                }
            }
            Err(e) => self.psh.galat = e,
        }
    }

    /// a100 `pshSurf`: permukaan pit shell terpilih berwarna nilai kolom (USD/m², merah – abu – biru)
    pub(super) fn mesh_shell(&mut self, mesh: &mut Mesh, o: &[f64; 3]) {
        self.psh.sk = None;
        if self.psh.sembunyi {
            return;
        }
        let (Some(h), Some(i)) = (&self.psh.hasil, self.psh.pilih) else { return };
        let Some(s) = h.r.kand.iter().chain(h.r.shell.iter()).nth(i).filter(|s| !s.cells.is_empty()) else { return };
        let q = psh::permukaan_nilai(&h.v, &h.g, &h.p, h.mk.as_deref(), &s.cells);
        if q.idx.is_empty() {
            return;
        }
        let pos: Vec<Vec3> = q.pos.iter().map(|p| Vec3::new((p[0] - o[0]) as f32, (p[1] - o[1]) as f32, (p[2] - o[2]) as f32)).collect();
        let mut nrm = vec![Vec3::ZERO; pos.len()];
        for w in q.idx.chunks_exact(3) {
            let v = [w[0], w[1], w[2]].map(|i| i as usize);
            let n = (pos[v[1]] - pos[v[0]]).cross(pos[v[2]] - pos[v[0]]);
            for k in v {
                nrm[k] += n;
            }
        }
        for w in q.idx.chunks_exact(3) {
            for k in [w[0], w[1], w[2]].map(|i| i as usize) {
                mesh.pos.push(pos[k].to_array());
                mesh.nrm.push(nrm[k].normalize_or(Vec3::Z).to_array());
                mesh.col.push(q.col[k].map(|c| c as f32));
            }
            mesh.tri_blok.push(ps_core::PERMUKAAN);
        }
        self.psh.sk = (!h.arsip).then_some(q.sk);
    }

    fn shell_rf(&self) -> Vec<(&psh::ShellOut, [u8; 3])> {
        let Some(h) = self.psh.hasil.as_ref().filter(|_| !self.psh.sembunyi) else { return Vec::new() };
        let l: Vec<&psh::ShellOut> = h.r.shell.iter().filter(|s| !s.kosong && !s.cells.is_empty()).collect();
        let n = l.len();
        l.into_iter().enumerate().map(|(i, s)| (s, psh::warna_rf(if n > 1 { i as f64 / (n - 1) as f64 } else { 1.0 }))).collect()
    }

    /// a100 `pshGarisRf`: garis crest tiap shell bersarang di atas topografi, oranye muda (RF kecil) → tua
    pub(super) fn garis_shell(&self, v: &mut Vec<f32>, o: [f64; 3]) {
        let Some(h) = &self.psh.hasil else { return };
        let g = &h.g;
        for (s, c) in self.shell_rf() {
            let mut m = vec![false; g.nx * g.ny];
            for q in &s.cells {
                m[q % (g.nx * g.ny)] = true;
            }
            let c = c.map(|x| f32::from(x) / 255.0);
            for l in ps_core::shell_ekspor::kontur(&m, g) {
                let z = |p: &[f64; 2]| {
                    let t = self.pf.hasil.as_ref().map_or(f64::NAN, |f| f.topo_z(p[0], p[1]));
                    (if t.is_finite() { t } else { g.zb + g.nz as f64 * g.b }) + 0.6
                };
                for q in l.windows(2).flatten() {
                    v.extend_from_slice(&[(q[0] - o[0]) as f32, (q[1] - o[1]) as f32, (z(q) - o[2]) as f32]);
                    v.extend_from_slice(&c);
                }
            }
        }
    }

    pub(super) fn shell_legenda_ada(&self) -> bool {
        self.psh.sk.is_some() || !self.shell_rf().is_empty()
    }

    /// `pshLegHtml`
    pub(super) fn shell_legenda(&self, ui: &mut egui::Ui) {
        if let Some(sk) = self.psh.sk {
            ui.small(RichText::new(t("Permukaan pit shell · nilai kolom (USD/m²)")).strong());
            let (r, _) = ui.allocate_exact_size(Vec2::new(190.0, 9.0), egui::Sense::hover());
            let (a, b, c) = (Color32::from_rgb(0xec, 0x46, 0x47), Color32::from_rgb(0xef, 0xef, 0xef), Color32::from_rgb(0x25, 0x7d, 0xe0));
            let mut m = egui::Mesh::default();
            for (x, w) in [(r.left(), a), (r.center().x, b), (r.right(), c)] {
                m.colored_vertex(egui::pos2(x, r.top()), w);
                m.colored_vertex(egui::pos2(x, r.bottom()), w);
            }
            for k in [0, 2] {
                m.add_triangle(k, k + 1, k + 2);
                m.add_triangle(k + 1, k + 3, k + 2);
            }
            ui.painter().add(egui::Shape::mesh(m));
            ui.horizontal(|ui| {
                ui.set_width(190.0);
                ui.small(tr!("−{} rugi", angka(sk, 0)));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| ui.small(tr!("+{} untung", angka(sk, 0))));
            });
        }
        let rf = self.shell_rf();
        if !rf.is_empty() {
            ui.small(RichText::new(t("Crest shell bersarang")).strong());
            for (s, c) in rf {
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(Vec2::new(18.0, 11.0), egui::Sense::hover());
                    ui.painter().line_segment([r.left_center(), r.right_center()], Stroke::new(3.0, Color32::from_rgb(c[0], c[1], c[2])));
                    ui.small(format!("RF {}", angka(s.rf, 2)));
                });
            }
        }
    }

    pub(super) fn jendela_pitshell(&mut self, ctx: &egui::Context) {
        if !self.psh.buka {
            return;
        }
        self.cek_pitshell(ctx);
        self.psh_cek_desain();
        let mut buka = true;
        let mut mulai = false;
        let mut pilih_baru: Option<usize> = None;
        let mut jadikan = false;
        let mut ekspor = false;
        let mut ubah_lihat = false;
        let pos = if self.rect_3d == egui::Rect::NOTHING { egui::pos2(300.0, 120.0) } else { self.rect_3d.right_top() + Vec2::new(-560.0, 72.0) };
        egui::Window::new(t("Optimasi pit shell"))
            .id(egui::Id::unique("pitshell"))
            .title_bar(false)
            .default_pos(pos)
            .default_width(540.0)
            .resizable(true)
            .frame(Frame::window(&ctx.global_style()).inner_margin(0).fill(panel()))
            .show(ctx, |ui| {
                Frame::new().fill(navy()).inner_margin(Margin::symmetric(10, 6)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(t("Optimasi pit shell (pendalaman + pushback)")).color(menu_tx()).strong());
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.button("✕").clicked() {
                                buka = false;
                            }
                        });
                    });
                });
                Frame::new().inner_margin(Margin::symmetric(10, 8)).show(ui, |ui| {
                    ui.small(RichText::new(t("Shell = batas ekonomi (min-cut), BUKAN desain: tanpa bench, berm, jalan. Wilayah lantai = tapak pit hasil Buat pit, atau poligon area yang digambar.")).color(redup()));
                    self.psh_wilayah(ui);
                    let sudut = if self.psh.geo { self.psh_info_sudut() } else { String::new() };
                    let s = &mut self.psh;
                    egui::Grid::new("psh_isian").num_columns(4).spacing([10.0, 4.0]).show(ui, |ui| {
                        let f = |ui: &mut egui::Ui, nm: &'static str, v: &mut f64, sp: f64, suf: &str| {
                            ui.label(RichText::new(t(nm)).color(redup()));
                            ui.add(egui::DragValue::new(v).speed(sp).suffix(suf));
                        };
                        f(ui, "Harga", &mut s.p.price, 10.0, " USD/oz");
                        let mut rc = s.p.rec * 100.0;
                        ui.label(RichText::new(t("Recovery")).color(redup()));
                        if ui.add(egui::DragValue::new(&mut rc).speed(0.5).range(1.0..=100.0).suffix(" %")).changed() {
                            s.p.rec = rc / 100.0;
                        }
                        ui.end_row();
                        f(ui, "Cut-off", &mut s.p.cut, 0.01, " g/t");
                        f(ui, "Biaya proses", &mut s.p.proc_, 0.1, " USD/t");
                        ui.end_row();
                        f(ui, "Biaya tambang", &mut s.p.mine, 0.1, " USD/t");
                        f(ui, "SG konstanta", &mut s.p.sgc, 0.01, "");
                        ui.end_row();
                        ui.label(RichText::new(t("Sudut lereng")).color(redup()));
                        ui.add_enabled(!s.geo, egui::DragValue::new(&mut s.p.ang).speed(0.5).suffix("°"));
                        f(ui, "Lebar lantai", &mut s.p.w, 1.0, " m");
                        ui.end_row();
                        f(ui, "SR maks", &mut s.p.sr, 0.1, "");
                        f(ui, "Ukuran blok hitung", &mut s.p.b, 1.0, " m");
                        ui.end_row();
                        f(ui, "Kedalaman tambahan", &mut s.p.d, 5.0, " m");
                        f(ui, "Level pola lereng", &mut s.p.level, 1.0, "");
                        ui.end_row();
                        f(ui, "Biaya tambahan per t ore", &mut s.p.mo, 0.1, " USD/t");
                        f(ui, "Biaya per 10 m kedalaman", &mut s.p.mz, 0.01, " USD/t");
                        ui.end_row();
                        ui.label(RichText::new(t("RL acuan biaya")).color(redup())).on_hover_text(t("RL awal kenaikan biaya per kedalaman. Otomatis = RL topografi tertinggi di area hitung."));
                        let mut on = s.p.mr.is_finite();
                        ui.horizontal(|ui| {
                            if ui.checkbox(&mut on, "").changed() {
                                s.p.mr = if on { 0.0 } else { f64::NAN };
                            }
                            if on {
                                ui.add(egui::DragValue::new(&mut s.p.mr).speed(1.0).suffix(" m"));
                            } else {
                                ui.label(RichText::new(t("otomatis")).color(redup()));
                            }
                        });
                        ui.end_row();
                    });
                    ui.horizontal_wrapped(|ui| {
                        ui.checkbox(&mut s.p.ulang, t("kaji ulang pit final (boleh mengecil)"));
                        ui.checkbox(&mut s.geo, t("sudut dari geoteknik desain"));
                        ui.checkbox(&mut s.rf_on, t("shell bersarang (RF)"));
                        if s.rf_on {
                            ui.add(egui::DragValue::new(&mut s.rf.0).speed(0.01).prefix(t("dari ")));
                            ui.add(egui::DragValue::new(&mut s.rf.1).speed(0.01).prefix(t("sampai ")));
                            ui.add(egui::DragValue::new(&mut s.rf.2).speed(0.01).prefix(t("langkah ")));
                        }
                    });
                    if s.geo && !sudut.is_empty() {
                        ui.small(RichText::new(&sudut).color(redup()));
                    }
                    ui.horizontal(|ui| {
                        let jalan = s.jalan.is_some();
                        if ui.add_enabled(!jalan, egui::Button::new(t("▶ Hitung shell"))).clicked() {
                            mulai = true;
                        }
                        if jalan {
                            ui.spinner();
                            ui.small(t("menghitung…"));
                            if ui.button(t("✕ Batal")).clicked() {
                                s.batal.store(true, std::sync::atomic::Ordering::Relaxed);
                            }
                        }
                    });
                    if !s.galat.is_empty() {
                        ui.colored_label(BURUK, &s.galat);
                    }
                    shell_lanjut::saran_kosong(ui, s);
                    let b = s.baris();
                    if !b.is_empty() {
                        let h = s.hasil.as_ref().unwrap();
                        if h.arsip {
                            ui.small(RichText::new(t("Dibuka dari project: tekan Hitung shell lagi untuk memilih kandidat lain, warna nilai, dan Jadikan desain.")).color(redup()));
                        }
                        if !h.arsip {
                            ui.small(tr!("Atribut: {}", s.attr));
                            ui.small(tr!("{} kandidat lantai · {} node · voxel {} × {} × {} ({} m) · {} ms", h.r.n_kand, h.r.nodes, h.g.nx, h.g.ny, h.g.nz, h.g.b, h.ms));
                        }
                        let nk = h.r.kand.len();
                        let rs: Vec<(usize, &psh::ShellOut)> = h.r.shell.iter().enumerate().map(|(i, r)| (nk + i, r)).collect();
                        if !rs.is_empty() {
                            ui.add_space(4.0);
                            ui.label(RichText::new(tr!("Shell bersarang (revenue factor) — nilai pada harga dasar {} USD/oz", angka(h.p.price, 0))).strong());
                            if rs.iter().all(|(_, r)| r.kosong) {
                                ui.colored_label(BURUK, t("⚠ Tidak ada shell pada rentang RF ini: tidak ada lantai yang untung dengan SR di bawah batas. Naikkan RF maksimum atau SR maksimum."));
                            } else if let Some(k) = grafik_rf(ui, &rs, s.pilih) {
                                pilih_baru = Some(k);
                            }
                        }
                        egui::ScrollArea::vertical().max_height(260.0).show(ui, |ui| {
                            egui::Grid::new("psh_tabel").striped(true).num_columns(7).spacing([10.0, 3.0]).show(ui, |ui| {
                                for k in ["", "RL lantai", "ore (t)", "kadar", "SR", "nilai (USD)", "sel"] {
                                    ui.label(tebal(t(k)));
                                }
                                ui.end_row();
                                let nk = h.r.kand.len();
                                for (i, (r, a)) in b.iter().enumerate() {
                                    let lab = if i >= nk {
                                        tr!("shell RF {}", angka(r.rf, 2))
                                    } else if i as i64 == h.r.best {
                                        tr!("★ lantai {}", i + 1)
                                    } else {
                                        tr!("lantai {}", i + 1)
                                    };
                                    if ui.add(egui::Button::selectable(s.pilih == Some(i), lab)).clicked() {
                                        pilih_baru = Some(i);
                                    }
                                    if r.kosong {
                                        ui.label("—");
                                        ui.end_row();
                                        continue;
                                    }
                                    let a = a.copied().unwrap_or_default();
                                    ui.label(angka(r.rl, 1));
                                    ui.label(angka(a.ore, 0));
                                    ui.label(angka(a.g, 2));
                                    ui.label(if a.sr.is_finite() { angka(a.sr, 2) } else { "—".into() });
                                    ui.label(angka(a.val, 0));
                                    ui.label(angka(if h.arsip { h.n_sel.get(i).copied().unwrap_or(0) } else { r.cells.len() } as f64, 0));
                                    ui.end_row();
                                }
                            });
                        });
                        let ada = s.pilih.and_then(|i| b.get(i)).is_some_and(|(r, _)| !r.kosong && !r.cells.is_empty());
                        ui.horizontal(|ui| {
                            egui::ComboBox::from_id_salt("psh_cara")
                                .selected_text(if s.cara_push { t("Push Back / Perdalam pit sekarang") } else { t("Pit final dari lantai shell") })
                                .show_ui(ui, |ui| {
                                    ui.selectable_value(&mut s.cara_push, false, t("Pit final dari lantai shell"));
                                    ui.selectable_value(&mut s.cara_push, true, t("Push Back / Perdalam pit sekarang"));
                                });
                            if ui.add_enabled(ada && !h.arsip, egui::Button::new(t("Jadikan desain"))).on_hover_text(t("Pit final dari lantai shell: lantai = kolom terdalam pit shell, lalu bench demi bench + jalan (geoteknik & jalan dari Properti Pit final).")).clicked() {
                                jadikan = true;
                            }
                            if !ada {
                                ui.small(RichText::new(t("pilih satu baris dulu")).color(redup()));
                            }
                        });
                        ui.horizontal(|ui| {
                            if ui.add_enabled(ada, egui::Button::new(t("Ekspor shell (STR/DTM)"))).on_hover_text(t("Permukaan shell + outline crest & lantai untuk Surpac, dengan cek volume (< 1%).")).clicked() {
                                ekspor = true;
                            }
                            let mut lihat = !s.sembunyi;
                            if ui.checkbox(&mut lihat, t("Tampilkan shell di 3D")).changed() {
                                s.sembunyi = !lihat;
                                ubah_lihat = true;
                            }
                        });
                        shell_lanjut::tabel_banding(ui, h, s.pilih);
                        shell_lanjut::tabel_desain(ui, s.banding_desain.as_ref());
                        if let Some((m, ok)) = &s.ekspor {
                            let c = if *ok { Color32::from_rgb(0x2b, 0x8a, 0x3e) } else { Color32::from_rgb(0xb3, 0x5c, 0x00) };
                            ui.label(RichText::new(m).color(c).small());
                        }
                    }
                });
            });
        if let Some(i) = pilih_baru {
            self.psh.pilih = Some(i);
            self.kotor = true;
        }
        self.kotor |= ubah_lihat;
        if jadikan {
            self.jadikan_desain_shell();
        }
        if ekspor {
            self.ekspor_shell(None);
        }
        if mulai {
            self.mulai_pitshell();
        }
        if !buka {
            self.psh.buka = false;
        }
    }
}

impl App {
    /// a99c `pshEksporUI`: tulis `<nm>.str`, `<nm>.dtm`, `<nm>_outline.str` ke folder pilihan (atau `dir`).
    pub(super) fn ekspor_shell(&mut self, dir: Option<std::path::PathBuf>) {
        let (Some(h), Some(i)) = (&self.psh.hasil, self.psh.pilih) else { return };
        let Some(s) = h.r.kand.iter().chain(h.r.shell.iter()).nth(i) else { return };
        let nama = self.pit.as_ref().and_then(|p| p["name"].as_str()).unwrap_or("Pit").to_string();
        let pj: String = nama.chars().map(|c| if c.is_alphanumeric() || c == '-' || c == '_' { c } else { '_' }).collect();
        let r = match ps_core::shell_ekspor::ekspor(&h.g, s.rl, &s.cells, if pj.is_empty() { "Pit" } else { &pj }, &super::pit_ui::tanggal_str()) {
            Ok(o) => o,
            Err(e) => {
                self.psh.ekspor = Some((e, false));
                return;
            }
        };
        let Some(dir) = dir.or_else(|| rfd::FileDialog::new().set_title(t("Folder ekspor shell")).pick_folder()) else { return };
        let tulis = [(format!("{}.str", r.nm), &r.str_), (format!("{}.dtm", r.nm), &r.dtm), (format!("{}_outline.str", r.nm), &r.outline)];
        for (f, isi) in tulis {
            if let Err(e) = std::fs::write(dir.join(&f), isi) {
                self.psh.ekspor = Some((tr!("Gagal menulis {}: {}", f, e), false));
                return;
            }
        }
        let ok = r.dv < 0.01;
        let m = tr!(
            "{} {}: {} titik · {} segitiga · outline {} crest + {} lantai · selisih volume {}%",
            if ok { "✓" } else { "⚠" },
            r.nm,
            angka(r.n_pt as f64, 0),
            angka(r.n_tri as f64, 0),
            r.crest,
            r.lantai,
            ps_core::js::to_fixed(r.dv * 100.0, 2)
        );
        self.pesan = m.clone();
        self.psh.ekspor = Some((m, ok));
    }

    /// a100 `pshDesainUlang`: "Pit final dari lantai shell" — lantai shell (pshLantaiShell) jadi bentuk awal mode Dasar pit
    /// (poligon di RL lantai), lalu *Buat pit* bench demi bench + jalan dengan parameter project.
    pub(super) fn jadikan_desain_shell(&mut self) {
        let Some(i) = self.psh.pilih else { return };
        let cells = {
            let b = self.psh.baris();
            let Some((r, _)) = b.get(i) else { return };
            r.cells.clone()
        };
        if self.psh.cara_push && !self.psh.hasil.as_ref().is_some_and(|h| h.p.ulang) {
            self.desain_push_shell(cells);
            return;
        }
        let Some(h) = &self.psh.hasil else { return };
        let Some(pj) = self.pit.as_ref() else { return };
        let k = match ps_core::desain::Konteks::dari_pit(pj) {
            Ok(k) => k,
            Err(e) => {
                self.psh.galat = e;
                return;
            }
        };
        let kl = ps_core::desain::klip::Kl { o: k.o, cor: std::cell::Cell::new(k.corner), ujung_bulat: k.ujung_bulat };
        let ls = psh::lantai_shell(&kl, &h.g, &cells);
        let Some((ring, _)) = ls.p.first() else {
            self.psh.galat = t("Lantai shell tidak ditemukan.").into();
            return;
        };
        let src: Vec<[f64; 2]> = ring.clone();
        let zf = ls.zf;
        // lantai shell selalu menjadi bentuk awal Pit final
        self.pilih_jenis(false);
        self.prm_set("pZmin", None);
        self.prm_set("pZmax", None);
        self.prm_set("srl", Some(zf));
        if let Some(pj) = self.pit.as_mut() {
            pj["base"] = serde_json::json!({"kind": "poly", "src": src, "z": zf, "mode": "bot", "extra": []});
        }
        self.psh.galat.clear();
        self.kotor = true;
        self.psh_catat_desain(i, zf);
        self.buat_pit();
        self.pesan = tr!("Pit final dari lantai shell: lantai RL {} · {} m² — membuat pit…", angka(zf, 1), angka(ls.p[0].1, 0));
    }
}

impl App {
    /// a99c `pshDesign` cara Push Back / Perdalam: pit sekarang diperdalam (sump = jejak shell) lalu di-push back di zona dinding
    /// shell yang belum tergali (jarak persentil terbaik menurut nilai). Thread latar; hasil menggantikan pit (Batalkan edit tersedia).
    fn desain_push_shell(&mut self, cells: Vec<usize>) {
        let (Some(pj), Some(cur), Some(h)) = (self.pit_edit(), self.pf.hasil.clone(), self.psh.hasil.as_ref()) else { return };
        if self.pf.jalan.is_some() {
            return;
        }
        if let Some(i) = self.psh.pilih {
            self.psh_catat_desain(i, f64::NAN);
        }
        let Some(h) = self.psh.hasil.as_ref() else { return };
        let (g, v, p, mk) = (h.g.clone(), h.v.clone(), h.p.clone(), h.mk.clone());
        let poly = if self.psh.wil.is_empty() { cur.hasil.foot.clone() } else { self.psh.wil.clone() };
        let ktm = self.pf.ktm.clone();
        let k: super::pit_ui::Kerja = Arc::new(Mutex::new(None));
        let k2 = k.clone();
        std::thread::spawn(move || {
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let mut km = ktm.lock().map(|x| x.clone()).unwrap_or_default();
                let r = ps_core::shell_desain::desain_push(&pj, &cur, &g, &v, &p, mk.as_deref(), &cells, &poly, false, &mut km);
                if let Ok(mut x) = ktm.lock() {
                    *x = km;
                }
                r.map(|hs| {
                    let mut pf = hs.pf;
                    let mut info = hs.pesan;
                    let e = hs.eval;
                    info.push(tr!("Desain: ore {} kt · SR {} · {} jt USD", angka(e.ore / 1e3, 0), if e.sr.is_finite() { angka(e.sr, 2) } else { "–".into() }, angka(e.val / 1e6, 1)));
                    pf.hasil.info = info;
                    pf
                })
            }))
            .unwrap_or_else(|_| Err(t("galat internal saat menjadikan desain shell").into()));
            if let Ok(mut x) = k2.lock() {
                *x = Some(r);
            }
        });
        self.pf.jalan = Some(k);
        self.pf.edit_jalan = true;
        self.pf.galat.clear();
        self.pesan = t("Shell → desain: perdalam / push back pit…").into();
    }
}

/// a100 `pshRfSvg`: grafik shell bersarang — nilai (jt USD) dan tonase ore / waste (kt) per RF; klik batang = pilih shell.
fn grafik_rf(ui: &mut egui::Ui, rs: &[(usize, &psh::ShellOut)], pilih: Option<usize>) -> Option<usize> {
    let nice = |m: f64| -> f64 {
        if !(m > 0.0) {
            return 1.0;
        }
        let e = 10f64.powf(m.log10().floor());
        let f = m / e;
        [1.0, 1.2, 1.5, 2.0, 2.5, 3.0, 4.0, 5.0, 6.0, 8.0, 10.0].into_iter().find(|&x| x >= f - 1e-9).unwrap_or(10.0) * e
    };
    let val: Vec<f64> = rs.iter().map(|(_, s)| if s.kosong { 0.0 } else { s.val / 1e6 }).collect();
    let vmx = val.iter().cloned().fold(0.0, f64::max);
    let vmn = val.iter().cloned().fold(0.0, f64::min);
    let hi = if vmx > 0.0 { nice(vmx) } else { 0.0 };
    let lo = if vmn < 0.0 { -nice(-vmn) } else { 0.0 };
    let sp = if hi - lo != 0.0 { hi - lo } else { 1.0 };
    let i_mx = (0..rs.len()).filter(|&i| !rs[i].1.kosong).max_by(|&a, &b| val[a].total_cmp(&val[b]));
    let tmx = nice(rs.iter().map(|(_, s)| if s.kosong { 0.0 } else { s.ton / 1e3 }).fold(1.0, f64::max));
    let (w, hgt) = (ui.available_width().clamp(260.0, 520.0), 230.0);
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(w, hgt), egui::Sense::click());
    let p = ui.painter_at(rect);
    let sx = w / 300.0;
    let (l, rr) = (44.0 * sx, 4.0 * sx);
    let x0 = rect.left();
    let y1 = |v: f64| rect.top() + (84.0 - (v - lo) / sp * 62.0) as f32;
    let y2 = |v: f64| rect.top() + (200.0 - v / tmx * 76.0) as f32;
    let fx = |v: f64, d: usize| angka(v, d);
    let teks = |pos: egui::Pos2, al: egui::Align2, s: String, c: Color32| {
        p.text(pos, al, s, egui::FontId::proportional(10.0), c);
    };
    let garis = |y: f32, nol: bool| {
        p.line_segment([egui::pos2(x0 + l, y), egui::pos2(rect.right() - rr, y)], Stroke::new(if nol { 1.0 } else { 0.6 }, if nol { Color32::from_rgb(0x8a, 0x93, 0x9c) } else { Color32::from_rgb(0xd3, 0xcd, 0xc1) }));
    };
    teks(egui::pos2(x0, rect.top() + 1.0), egui::Align2::LEFT_TOP, t("Nilai (jt USD, harga dasar)").into(), redup());
    let mut ticks = vec![lo, 0.0, hi];
    ticks.dedup();
    for v in ticks {
        let y = y1(v);
        garis(y, v == 0.0);
        teks(egui::pos2(x0 + l - 4.0, y), egui::Align2::RIGHT_CENTER, fx(v, 0), redup());
    }
    teks(egui::pos2(x0, rect.top() + 96.0), egui::Align2::LEFT_TOP, t("Tonase (kt)").into(), redup());
    let (c_ore, c_ws, c_val) = (Color32::from_rgb(0xf4, 0x72, 0x30), Color32::from_rgb(0x25, 0x7d, 0xe0), Color32::from_rgb(0x5c, 0x66, 0x72));
    let lg = |x: f32, c: Color32, s: &'static str| {
        p.rect_filled(egui::Rect::from_min_size(egui::pos2(x, rect.top() + 96.0), egui::vec2(9.0, 9.0)), 1.5, c);
        teks(egui::pos2(x + 13.0, rect.top() + 100.5), egui::Align2::LEFT_CENTER, t(s).into(), redup());
    };
    lg(rect.right() - 112.0, c_ore, "Ore");
    lg(rect.right() - 62.0, c_ws, "Waste");
    for v in [0.0, tmx] {
        let y = y2(v);
        garis(y, v == 0.0);
        teks(egui::pos2(x0 + l - 4.0, y), egui::Align2::RIGHT_CENTER, fx(v, 0), redup());
    }
    let n = rs.len() as f32;
    let bw = (w - l - rr) / n;
    let mut klik = None;
    for (i, (k, s)) in rs.iter().enumerate() {
        let x = x0 + l + i as f32 * bw;
        let bwid = (bw * 0.62).max(2.0);
        let xb = x + (bw - bwid) / 2.0;
        let cx = x + bw / 2.0;
        teks(egui::pos2(cx, rect.top() + 214.0), egui::Align2::CENTER_CENTER, fx(s.rf, 2), redup());
        let kol = egui::Rect::from_min_max(egui::pos2(x, rect.top() + 12.0), egui::pos2(x + bw, rect.bottom()));
        if pilih == Some(*k) {
            p.rect_filled(kol, 2.0, Color32::from_rgba_unmultiplied(0xe8, 0x59, 0x0c, 28));
        }
        if s.kosong {
            continue;
        }
        let (a, b) = (y1(0.0), y1(val[i]));
        p.rect_filled(egui::Rect::from_min_size(egui::pos2(xb, a.min(b)), egui::vec2(bwid, (b - a).abs().max(1.0))), 2.0, c_val);
        if Some(i) == i_mx {
            teks(egui::pos2(cx, a.min(b) - 3.0), egui::Align2::CENTER_BOTTOM, fx(val[i], 1), tx());
        }
        let ot = s.ore / 1e3;
        let wt = (s.ton / 1e3 - ot).max(0.0);
        let (yo, yw, yb) = (y2(ot), y2(ot + wt), y2(0.0));
        p.rect_filled(egui::Rect::from_min_size(egui::pos2(xb, yo), egui::vec2(bwid, (yb - yo).max(0.5))), 1.5, c_ore);
        if wt > 0.0 {
            p.rect_filled(egui::Rect::from_min_size(egui::pos2(xb, yw), egui::vec2(bwid, (yo - yw - 2.0).max(0.5))), 1.5, c_ws);
        }
        if let Some(h) = resp.hover_pos().filter(|h| kol.contains(*h)) {
            let _ = h;
            resp.clone().on_hover_text(tr!(
                "RF {} · lantai RL {} · nilai {} jt USD · ore {} kt · waste {} kt · SR {}",
                fx(s.rf, 2),
                angka(s.rl, 1),
                fx(s.val / 1e6, 1),
                fx(ot, 0),
                fx(wt, 0),
                if s.sr.is_finite() { fx(s.sr, 2) } else { "–".into() }
            ));
        }
        if resp.clicked() && resp.interact_pointer_pos().is_some_and(|q| kol.contains(q)) && !s.cells.is_empty() {
            klik = Some(*k);
        }
    }
    ui.small(RichText::new(t("Revenue factor (× harga) · klik batang untuk memilih shell")).color(redup()));
    klik
}
