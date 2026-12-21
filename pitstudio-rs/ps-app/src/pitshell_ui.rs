//! Jendela Optimasi pit shell (tahap 13b) — padanan Edit Otomatis → 7 (a99c / a100) Pit Studio HTML 0.1.39:
//! data = pit hasil *Buat pit* (pit eksisting + lantai), topografi, block model (atribut kadar / SG dari Properti block model);
//! wilayah lantai pushback = tapak pit (poligon digitasi menyusul bersama tahap 8e). Hitung di thread latar; tabel kandidat lantai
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
            self.psh.rf = (0.6, 1.2, 0.1);
        }
        self.psh.buka = true;
    }

    pub(super) fn mulai_pitshell(&mut self) {
        self.psh.galat.clear();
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
        let pit = |e: f64, n: f64| ps_core::tin_pit::grid_z(&pf.surf.g, e, n);
        let prm = self.proyek.hitung.as_ref();
        let _ = prm;
        let geo = self.psh.geo.then(|| {
            let [h, a, b, n] = pf.prm;
            move |_z: f64| psh::sudut_rl(h, h / jsmath_tan(a.min(88.9)), b, n)
        });
        let sr_fn: Option<&dyn Fn(f64) -> f64> = geo.as_ref().map(|f| f as &dyn Fn(f64) -> f64);
        let (g, ang_k, zref) = match psh::kisi_dari(&mut p, &pf.hasil.foot, &topo, &pit, pf.hasil.zmin, sr_fn) {
            Ok(x) => x,
            Err(e) => {
                self.psh.galat = e;
                return;
            }
        };
        // blok di kotak kisi (salinan ringan untuk thread)
        let (x1, y1, z1) = (g.x0 + g.nx as f64 * g.b, g.y0 + g.ny as f64 * g.b, g.zb + g.nz as f64 * g.b);
        let (mut bx, mut by, mut bz, mut bv, mut bs, mut bg) = (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
        let sga = sg_attr.as_ref().and_then(|s| m.num.get(s));
        for q in 0..m.n {
            let (x, y, z) = (m.x[q], m.y[q], m.z[q]);
            if x < g.x0 || y < g.y0 || z < g.zb || x >= x1 || y >= y1 || z >= z1 {
                continue;
            }
            bx.push(x);
            by.push(y);
            bz.push(z);
            bv.push(m.sx[q] as f64 * m.sy[q] as f64 * m.sz[q] as f64);
            bs.push(sga.map_or(f64::NAN, |s| s[q] as f64));
            bg.push(gr[q] as f64);
        }
        let k: KerjaPsh = Arc::new(Mutex::new(None));
        let k2 = k.clone();
        let o = psh::OpsiRun { ang: p.ang, ang_k, level: p.level, w: p.w, sr: p.sr, top: 10, rf: rfl };
        std::thread::spawn(move || {
            let t0 = std::time::Instant::now();
            let r = std::panic::catch_unwind(move || {
                let ec = psh::ekon(&p, &g, zref);
                let v = psh::agg(&g, &psh::BlokIn { x: &bx, y: &by, z: &bz, vol: &bv, sg: Some(&bs), gr: &bg }, &ec);
                let r = psh::run(&v, &g, &ec, &o, None);
                let mk = ec.mine_k.clone();
                let a = r.kand.iter().chain(r.shell.iter()).map(|s| psh::nilai_a(&v, &g, &p, mk.as_deref(), &s.cells)).collect();
                HasilPsh { g, v, r, a, mk, p, ms: t0.elapsed().as_millis(), n_blok: bx.len() }
            })
            .map_err(|_| t("galat internal saat optimasi pit shell").to_string());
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

    /// Lantai shell terpilih sebagai kolom-kolom datar di 3D.
    pub(super) fn mesh_shell(&self, mesh: &mut Mesh, o: &[f64; 3]) {
        let (Some(h), Some(i)) = (&self.psh.hasil, self.psh.pilih) else { return };
        let b = self.psh.baris();
        let Some((s, _)) = b.get(i) else { return };
        let g = &h.g;
        let z = psh::lantai_kolom(g, &s.cells);
        let (mut x, mut y, mut zz, mut t) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        let (mut z0, mut z1) = (f64::MAX, f64::MIN);
        for j in 0..g.ny {
            for i in 0..g.nx {
                let zc = z[j * g.nx + i];
                if !zc.is_finite() {
                    continue;
                }
                z0 = z0.min(zc);
                z1 = z1.max(zc);
                let n = x.len() as u32;
                let (xa, ya) = (g.x0 + i as f64 * g.b, g.y0 + j as f64 * g.b);
                for (dx, dy) in [(0.0, 0.0), (g.b, 0.0), (g.b, g.b), (0.0, g.b)] {
                    x.push(xa + dx);
                    y.push(ya + dy);
                    zz.push(zc + 0.3);
                }
                t.extend_from_slice(&[n, n + 1, n + 2, n, n + 2, n + 3]);
            }
        }
        if !t.is_empty() {
            ps_core::tambah_segitiga(mesh, &x, &y, &zz, &t, o, &|z| {
                let f = if z1 > z0 { ((z - z0) / (z1 - z0)) as f32 } else { 0.5 };
                [0.95 - 0.35 * f, 0.55 + 0.2 * f, 0.2 + 0.6 * f]
            });
        }
    }

    pub(super) fn jendela_pitshell(&mut self, ctx: &egui::Context) {
        if !self.psh.buka {
            return;
        }
        self.cek_pitshell(ctx);
        let mut buka = true;
        let mut mulai = false;
        let mut pilih_baru: Option<usize> = None;
        let mut jadikan = false;
        let mut ekspor = false;
        let pos = if self.rect_3d == egui::Rect::NOTHING { egui::pos2(300.0, 120.0) } else { self.rect_3d.right_top() + Vec2::new(-560.0, 72.0) };
        egui::Window::new(t("Optimasi pit shell"))
            .id(egui::Id::unique("pitshell"))
            .title_bar(false)
            .default_pos(pos)
            .default_width(540.0)
            .resizable(true)
            .frame(Frame::window(&ctx.global_style()).inner_margin(0).fill(PANEL))
            .show(ctx, |ui| {
                Frame::new().fill(NAVY).inner_margin(Margin::symmetric(10, 6)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(t("Optimasi pit shell (pendalaman + pushback)")).color(MENU_TX).strong());
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.button("✕").clicked() {
                                buka = false;
                            }
                        });
                    });
                });
                Frame::new().inner_margin(Margin::symmetric(10, 8)).show(ui, |ui| {
                    ui.small(RichText::new(t("Shell = batas ekonomi (min-cut), BUKAN desain: tanpa bench, berm, jalan. Wilayah lantai = tapak pit hasil Buat pit.")).color(MUT));
                    let s = &mut self.psh;
                    egui::Grid::new("psh_isian").num_columns(4).spacing([10.0, 4.0]).show(ui, |ui| {
                        let f = |ui: &mut egui::Ui, nm: &'static str, v: &mut f64, sp: f64, suf: &str| {
                            ui.label(RichText::new(t(nm)).color(MUT));
                            ui.add(egui::DragValue::new(v).speed(sp).suffix(suf));
                        };
                        f(ui, "Harga", &mut s.p.price, 10.0, " USD/oz");
                        let mut rc = s.p.rec * 100.0;
                        ui.label(RichText::new(t("Recovery")).color(MUT));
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
                        f(ui, "Sudut lereng", &mut s.p.ang, 0.5, "°");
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
                    ui.horizontal(|ui| {
                        let jalan = s.jalan.is_some();
                        if ui.add_enabled(!jalan, egui::Button::new(t("▶ Hitung shell"))).clicked() {
                            mulai = true;
                        }
                        if jalan {
                            ui.spinner();
                            ui.small(t("menghitung…"));
                        }
                    });
                    if !s.galat.is_empty() {
                        ui.colored_label(BURUK, &s.galat);
                    }
                    let b = s.baris();
                    if !b.is_empty() {
                        let h = s.hasil.as_ref().unwrap();
                        ui.small(tr!("Atribut: {}", s.attr));
                        ui.small(tr!("{} kandidat lantai · {} node · voxel {} × {} × {} ({} m) · {} ms", h.r.n_kand, h.r.nodes, h.g.nx, h.g.ny, h.g.nz, h.g.b, h.ms));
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
                                    ui.label(angka(r.cells.len() as f64, 0));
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
                            if ui.add_enabled(ada, egui::Button::new(t("Jadikan desain"))).on_hover_text(t("Pit final dari lantai shell: lantai = kolom terdalam pit shell, lalu bench demi bench + jalan (geoteknik & jalan dari Properti Pit final).")).clicked() {
                                jadikan = true;
                            }
                            if !ada {
                                ui.small(RichText::new(t("pilih satu baris dulu")).color(MUT));
                            }
                        });
                        ui.horizontal(|ui| {
                            if ui.add_enabled(ada, egui::Button::new(t("Ekspor shell (STR/DTM)"))).on_hover_text(t("Permukaan shell + outline crest & lantai untuk Surpac, dengan cek volume (< 1%).")).clicked() {
                                ekspor = true;
                            }
                        });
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
    fn jadikan_desain_shell(&mut self) {
        let Some(i) = self.psh.pilih else { return };
        let cells = {
            let b = self.psh.baris();
            let Some((r, _)) = b.get(i) else { return };
            r.cells.clone()
        };
        if self.psh.cara_push {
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
        let kl = ps_core::desain::klip::Kl { o: k.o, cor: std::cell::Cell::new(k.corner) };
        let ls = psh::lantai_shell(&kl, &h.g, &cells);
        let Some((ring, _)) = ls.p.first() else {
            self.psh.galat = t("Lantai shell tidak ditemukan.").into();
            return;
        };
        let src: Vec<[f64; 2]> = ring.clone();
        let zf = ls.zf;
        self.prm_set("pZmin", None);
        self.prm_set("pZmax", None);
        self.prm_set("srl", Some(zf));
        if let Some(pj) = self.pit.as_mut() {
            pj["base"] = serde_json::json!({"kind": "poly", "src": src, "z": zf, "mode": "bot", "extra": []});
        }
        self.psh.galat.clear();
        self.kotor = true;
        self.buat_pit();
        self.pesan = tr!("Pit final dari lantai shell: lantai RL {} · {} m² — membuat pit…", angka(zf, 1), angka(ls.p[0].1, 0));
    }
}

impl App {
    /// a99c `pshDesign` cara Push Back / Perdalam: pit sekarang diperdalam (sump = jejak shell) lalu di-push back di zona dinding
    /// shell yang belum tergali (jarak persentil terbaik menurut nilai). Thread latar; hasil menggantikan pit (Batalkan edit tersedia).
    fn desain_push_shell(&mut self, cells: Vec<usize>) {
        let (Some(pj), Some(cur), Some(h)) = (self.pit.clone(), self.pf.hasil.clone(), self.psh.hasil.as_ref()) else { return };
        if self.pf.jalan.is_some() {
            return;
        }
        let (g, v, p, mk) = (h.g.clone(), h.v.clone(), h.p.clone(), h.mk.clone());
        let poly = cur.hasil.foot.clone();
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

/// tan derajat (JS-sama) untuk muka bench dari sudut muka.
fn jsmath_tan(deg: f64) -> f64 {
    ps_core::jsmath::tan(deg * std::f64::consts::PI / 180.0)
}
