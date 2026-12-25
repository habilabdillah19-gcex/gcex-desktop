//! Desain → Hauling Road (a15 `xrUI`): jalan luar pit dengan potong & timbun — titik awal (ujung jalan pit / klik), tujuan,
//! titik belok, pola Lurus / Berkelok / Zigzag / Spiral, tabel varian, tampilan 3D, ekspor permukaan jalan (.dxf).
use super::*;
use ps_core::hauling::{Jalan, Masukan, Permukaan, Pola, sisip_belok};
use std::sync::Mutex;

type Kerja = Arc<Mutex<Option<Result<(Vec<Jalan>, usize), String>>>>;

/// Titik yang sedang diambil lewat klik 3D.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Ambil {
    Awal,
    Tujuan,
    Belok,
    Pindah(usize),
}

pub struct HrUi {
    pub buka: bool,
    pub m: Masukan,
    pub ambil: Option<Ambil>,
    pub vars: Vec<Arc<Jalan>>,
    pub terbaik: usize,
    pub kini: Option<usize>,
    pub permukaan: bool,
    pub galat: String,
    pub(super) jalan: Option<Kerja>,
    /// isian angka sebagai teks (kosong = bawaan), indeks konstanta di bawah
    teks: [String; 10],
}

// indeks `teks`
const RLA: usize = 0;
const RLB: usize = 1;
const GR: usize = 2;
const LB: usize = 3;
const GT: usize = 4;
const PL: usize = 5;
const JR: usize = 6;
const LN: usize = 7;
const AP: usize = 8;
const AT: usize = 9;

impl Default for HrUi {
    fn default() -> Self {
        HrUi {
            buka: false,
            m: Masukan::default(),
            ambil: None,
            vars: Vec::new(),
            terbaik: 0,
            kini: None,
            permukaan: true,
            galat: String::new(),
            jalan: None,
            teks: ["", "", "", "", "0", "", "15", "150", "70", "37"].map(String::from),
        }
    }
}

impl HrUi {
    /// jalan yang dipakai (`XR.res`)
    pub fn pakai(&self) -> Option<&Arc<Jalan>> {
        self.kini.and_then(|i| self.vars.get(i))
    }
    fn masukan(&self) -> Masukan {
        let f = |i: usize| self.teks[i].trim().replace(',', ".").parse::<f64>().unwrap_or(f64::NAN);
        Masukan {
            rl_awal: f(RLA),
            rl_akhir: f(RLB),
            grade: f(GR),
            lebar: f(LB),
            grade_tikung: f(GT),
            pelebaran: f(PL),
            jari: f(JR),
            lintasan: f(LN),
            lereng_potong: f(AP),
            lereng_timbun: f(AT),
            ..self.m.clone()
        }
    }
    fn buang(&mut self) {
        self.vars.clear();
        self.kini = None;
    }
}

/// Permukaan jalan ke mesh 3D: badan abu, potong ungu, timbun cokelat (a15 `xrDraw`).
pub(super) fn mesh_jalan(m: &mut Mesh, s: &Permukaan, o: &[f64; 3]) {
    let mut x = [Vec::new(), Vec::new(), Vec::new()];
    for p in &s.p {
        x[0].push(p[0]);
        x[1].push(p[1]);
        x[2].push(p[2] + 0.05);
    }
    for (k, c) in [[0.55, 0.55, 0.55], [0.62, 0.45, 0.70], [0.72, 0.55, 0.38]].into_iter().enumerate() {
        let t: Vec<u32> = s.t.iter().zip(&s.k).filter(|q| *q.1 as usize == k).flat_map(|q| *q.0).collect();
        ps_core::tambah_segitiga(m, &x[0], &x[1], &x[2], &t, o, &|_| c);
    }
}

impl App {
    pub(super) fn hr_buka(&mut self) {
        self.hr.buka = true;
        if self.pf.hasil.is_none() {
            self.hr.m.bebas = true;
        }
        for (i, k) in [(GR, "rG"), (LB, "rW")] {
            if self.hr.teks[i].is_empty()
                && let Some(v) = self.prm_f(k)
            {
                self.hr.teks[i] = format!("{v}");
            }
        }
    }

    /// Hitung semua varian di thread latar (`xrBuild`).
    pub(super) fn hr_buat(&mut self) {
        // jalan bebas tidak butuh project pit: cukup topografi yang diimpor
        let pj = self.susun_pit();
        if self.hr.jalan.is_some() {
            return;
        }
        self.hr.ambil = None;
        self.hr.galat.clear();
        let (u, pit) = (self.hr.masukan(), self.pf.hasil.clone());
        let k: Kerja = Arc::new(Mutex::new(None));
        let k2 = k.clone();
        std::thread::spawn(move || {
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| ps_core::pit_final::hauling(&pj, pit.as_deref(), &u)))
                .unwrap_or_else(|_| Err(t("galat internal saat menghitung Hauling Road").into()));
            if let Ok(mut g) = k2.lock() {
                *g = Some(r);
            }
        });
        self.hr.jalan = Some(k);
    }

    pub(super) fn hr_cek(&mut self, ctx: &egui::Context) {
        let Some(k) = &self.hr.jalan else { return };
        let Some(r) = k.lock().ok().and_then(|mut g| g.take()) else {
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
            return;
        };
        self.hr.jalan = None;
        match r {
            Ok((v, b)) => {
                self.hr.vars = v.into_iter().map(Arc::new).collect();
                self.hr.terbaik = b;
                self.hr_pakai(b);
            }
            // jalan lama tetap dipakai, seperti HTML
            Err(e) => self.hr.galat = i18n::t_opsi(&e).map_or(e, String::from),
        }
    }

    /// `xrUse(i)`: varian ke-i dipakai → string & permukaannya ikut di ekspor pit
    pub(super) fn hr_pakai(&mut self, i: usize) {
        self.hr.kini = Some(i).filter(|&i| i < self.hr.vars.len());
        if let Some(j) = self.hr.pakai() {
            self.pesan = tr!("Hauling Road: {} m · kemiringan maks {}% · potong {} m³ · timbun {} m³", angka(j.l, 0), angka(j.gmax * 100.0, 1), angka(j.vc, 0), angka(j.vf, 0));
        }
        self.hr_pasang();
    }

    fn hr_pasang(&mut self) {
        if let Some(p) = &self.pf.hasil {
            p.pasang_jalan(self.hr.pakai().cloned());
        }
        self.kotor = true;
    }

    /// Pit berubah / dihapus: jalan dari ujung pit dibuang, jalan bebas tetap dipakai (pembungkus `showResult` a15).
    pub(super) fn hr_pit_baru(&mut self) {
        if self.hr.pakai().is_some_and(|j| !j.bebas) {
            self.hr.buang();
        }
        self.hr_pasang();
    }

    pub(super) fn hr_klik(&mut self, p: [f64; 2]) {
        let Some(a) = self.hr.ambil else { return };
        let nm = match a {
            Ambil::Awal => {
                self.hr.m.awal = Some(p);
                t("Titik awal")
            }
            Ambil::Tujuan => {
                self.hr.m.tujuan = Some(p);
                t("Titik tujuan")
            }
            Ambil::Belok => {
                let s0 = if self.hr.m.bebas { self.hr.m.awal } else { self.hr_awal_pit() };
                let tj = self.hr.m.tujuan;
                sisip_belok(&mut self.hr.m.belok, s0, tj, p);
                t("Titik belok")
            }
            Ambil::Pindah(i) => {
                if let Some(v) = self.hr.m.belok.get_mut(i) {
                    *v = p;
                }
                t("Titik belok")
            }
        };
        // titik belok: terus mengklik sampai tombol ditekan lagi / Esc
        if a != Ambil::Belok {
            self.hr.ambil = None;
        }
        self.pesan = tr!("✓ {} dipilih (E {}, N {}). Tekan Buat Hauling Road.", nm, angka(p[0], 1), angka(p[1], 1));
    }

    fn hr_awal_pit(&self) -> Option<[f64; 2]> {
        let p = self.pf.hasil.as_ref()?;
        ps_core::hauling::titik_awal(&p.hasil.jalan, &p.hasil.s, &|e, n| p.topo_z(e, n)).map(|q| [q.0[0], q.0[1]])
    }

    fn hr_ekspor(&mut self) {
        let Some(s) = self.hr.pakai().and_then(|j| j.surf.as_ref()) else { return };
        let isi = ps_core::ekspor_pit::dxf_head() + &ps_core::hauling::dxf_wajah(s) + "0\nENDSEC\n0\nEOF\n";
        let a = self.pf.hasil.as_ref().map_or("pit".into(), |p| p.awalan());
        let nm = format!("{a}_permukaan_jalan_luar_{}.dxf", pit_ui::tanggal().1);
        let Some(f) = rfd::FileDialog::new().add_filter("dxf", &["dxf"]).set_file_name(&nm).save_file() else { return };
        self.pesan = match std::fs::write(&f, isi) {
            Ok(()) => tr!("Diekspor: {}", f.display()),
            Err(e) => tr!("⚠ Gagal mengekspor: {}", e),
        };
    }

    /// Kait uji `PITSTUDIO_HAULING="pola;tujuan e,n|-;awal e,n|-;belok e,n / e,n"` (pola: lurus kelok zigzag spiral).
    pub(super) fn hr_kait(&mut self, v: &str) {
        let q: Vec<&str> = v.split(';').collect();
        let p = |s: &str| -> Option<[f64; 2]> {
            let (a, b) = s.split_once(',')?;
            Some([a.trim().parse().ok()?, b.trim().parse().ok()?])
        };
        self.hr_buka();
        self.hr.m.pola = match q[0] {
            "lurus" => Pola::Lurus,
            "zigzag" => Pola::Zigzag,
            "spiral" => Pola::Spiral,
            _ => Pola::Berkelok,
        };
        self.hr.m.tujuan = q.get(1).and_then(|s| p(s));
        self.hr.m.awal = q.get(2).and_then(|s| p(s));
        self.hr.m.bebas = self.hr.m.awal.is_some();
        self.hr.m.belok = q.get(3).map(|s| s.split('/').filter_map(p).collect()).unwrap_or_default();
        self.hr_buat();
    }

    pub(super) fn hr_overlay(&self, ui: &egui::Ui, rect: egui::Rect, vp: Mat4) {
        if !self.hr.buka && self.hr.pakai().is_none() {
            return;
        }
        let o = self.proyek.pusat();
        let ke = |e: f64, n: f64, z: f64| -> Option<egui::Pos2> {
            let c = vp * Vec4::new((e - o[0]) as f32, (n - o[1]) as f32, (z - o[2]) as f32, 1.0);
            (c.w > 1e-6).then(|| egui::pos2(rect.left() + (c.x / c.w + 1.0) / 2.0 * rect.width(), rect.top() + (1.0 - c.y / c.w) / 2.0 * rect.height()))
        };
        let p = ui.painter().with_clip_rect(rect);
        let label = |c: egui::Pos2, s: String, w: Color32| {
            let g = p.layout_no_wrap(s, egui::FontId::proportional(12.0), w);
            let r = egui::Rect::from_center_size(c, g.size()).expand2(Vec2::new(5.0, 2.0));
            p.rect(r, 3.0, kotak().gamma_multiply(0.92), Stroke::new(1.0, w), egui::StrokeKind::Inside);
            p.galley(r.min + Vec2::new(5.0, 2.0), g, w);
        };
        let tz = |q: [f64; 2]| self.lap_bm.topo.as_ref().map(|r| r.raster.z(q[0], q[1])).filter(|z| z.is_finite()).unwrap_or(o[2]);
        let tanda = |q: [f64; 2], s: String, w: Color32| {
            if let Some(c) = ke(q[0], q[1], tz(q)) {
                let a = c - Vec2::new(0.0, 26.0);
                p.line_segment([c, a], Stroke::new(2.0, w));
                p.circle_filled(c, 3.5, w);
                label(a - Vec2::new(0.0, 8.0), s, w);
            }
        };
        let u = &self.hr.m;
        if self.hr.buka {
            if u.pola == Pola::Lurus {
                for (i, b) in u.belok.iter().enumerate() {
                    tanda(*b, tr!("Belok {}", i + 1), Color32::from_rgb(0xe8, 0x59, 0x0c));
                }
            }
            if let Some(q) = u.awal.filter(|_| u.bebas) {
                tanda(q, t("Awal Hauling Road").into(), Color32::from_rgb(0x19, 0x71, 0xc2));
            }
        }
        if let Some(j) = self.hr.pakai() {
            let m = j.q.len() / 2;
            if let Some(c) = ke(j.q[m][0], j.q[m][1], j.zz[m]) {
                label(c - Vec2::new(0.0, 16.0), tr!("Hauling Road · {} m · maks {}%", angka(j.l, 0), angka(j.gmax * 100.0, 1)), Color32::from_rgb(0xd9, 0x48, 0x0f));
            }
            if !j.bebas && let Some(c) = ke(j.st[0], j.st[1], j.zs) {
                label(c - Vec2::new(0.0, 16.0), tr!("awal RL {}", angka(j.zs, 1)), Color32::from_rgb(0x1d, 0x5f, 0xd1));
            }
        }
        if let Some(q) = u.tujuan.filter(|_| self.hr.buka).or(self.hr.pakai().map(|j| j.tg)) {
            tanda(q, if u.tujuan.is_some() { t("Tujuan Hauling Road").into() } else { t("tujuan otomatis (terendah)").to_string() }, Color32::from_rgb(0xc2, 0x25, 0x5c));
        }
    }

    pub(super) fn jendela_hauling(&mut self, ctx: &egui::Context) {
        self.hr_cek(ctx);
        if self.hr.ambil.is_some() {
            if !self.hr.buka || ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
                self.hr.ambil = None;
                self.pesan = t("Pemilihan titik dibatalkan.").into();
            } else {
                ctx.set_cursor_icon(egui::CursorIcon::Crosshair);
            }
        }
        if !self.hr.buka {
            return;
        }
        let (mut buka, mut buat, mut hapus, mut eks, mut pakai) = (true, false, false, false, None);
        let ada_pit = self.pf.hasil.is_some();
        egui::Window::new(t("Hauling Road")).open(&mut buka).default_width(400.0).default_pos([252.0, 104.0]).resizable(false).show(ctx, |ui| {
            let isian = |ui: &mut egui::Ui, s: &mut String, h: &str| {
                ui.add(egui::TextEdit::singleline(s).desired_width(64.0).hint_text(h.to_string()));
            };
            let h = &mut self.hr;
            let ambil = |ui: &mut egui::Ui, a: &mut Option<Ambil>, k: Ambil, s: &str, on: bool| {
                if ui.add_enabled(on, egui::Button::selectable(*a == Some(k), s)).clicked() {
                    *a = if *a == Some(k) { None } else { Some(k) };
                }
            };
            ui.horizontal(|ui| {
                ui.label(tebal(t("Titik awal")));
                ui.add_enabled_ui(ada_pit, |ui| ui.radio_value(&mut h.m.bebas, false, t("ujung jalan pit")));
                ui.radio_value(&mut h.m.bebas, true, t("klik sendiri"));
            });
            ui.horizontal(|ui| {
                ambil(ui, &mut h.ambil, Ambil::Awal, t("Klik titik awal"), h.m.bebas);
                ui.label(t("RL awal"));
                ui.add_enabled_ui(h.m.bebas, |ui| isian(ui, &mut h.teks[RLA], t("tanah")));
            });
            ui.horizontal(|ui| {
                ambil(ui, &mut h.ambil, Ambil::Tujuan, t("Klik titik tujuan"), true);
                if ui.button(t("Otomatis")).on_hover_text(t("Tujuan otomatis (titik topografi terendah di sekitar pit), lalu Hauling Road langsung dibuat")).clicked() {
                    h.m.tujuan = None;
                    buat = true;
                }
                ui.label(t("RL akhir"));
                isian(ui, &mut h.teks[RLB], t("tanah"));
            });
            ui.separator();
            egui::Grid::new("hr_prm").num_columns(4).spacing([8.0, 4.0]).show(ui, |ui| {
                for (a, na, b, nb) in [(GR, "Grade jalan (%)", LB, "Lebar (m)"), (GT, "Grade di tikungan (%)", PL, "Pelebaran tikungan (m)"), (AP, "Lereng potong (°)", AT, "Lereng timbunan (°)")] {
                    ui.label(t(na));
                    isian(ui, &mut h.teks[a], "");
                    ui.label(t(nb));
                    isian(ui, &mut h.teks[b], if b == PL { t("otomatis") } else { "" });
                    ui.end_row();
                }
            });
            ui.horizontal(|ui| {
                ui.label(tebal(t("Alinyemen")));
                for (p, n) in [(Pola::Lurus, "Lurus"), (Pola::Berkelok, "Berkelok"), (Pola::Zigzag, "Zigzag"), (Pola::Spiral, "Spiral")] {
                    ui.radio_value(&mut h.m.pola, p, t(n));
                }
            });
            ui.small(RichText::new(t(match h.m.pola {
                Pola::Lurus => "Garis lurus awal → tujuan, atau lewat titik belok yang Anda klik.",
                Pola::Berkelok => "Mengikuti topografi (menghindari tanah curam); 3 varian: terpendek ↔ potong-timbun kecil.",
                Pola::Zigzag => "Lintasan lurus sejajar kontur disambung tikungan balik; jumlah tikungan dari beda tinggi ÷ grade.",
                Pola::Spiral => "Mengitari titik tujuan (puncak bukit / timbunan) sambil naik atau turun.",
            })).color(redup()));
            if h.m.pola != Pola::Berkelok {
                ui.horizontal(|ui| {
                    ui.label(t("Jari-jari tikungan (m)"));
                    isian(ui, &mut h.teks[JR], "");
                    if h.m.pola == Pola::Zigzag {
                        ui.label(t("Lintasan maks (m)"));
                        isian(ui, &mut h.teks[LN], "");
                    }
                });
            }
            if h.m.pola == Pola::Lurus {
                ui.horizontal(|ui| {
                    ambil(ui, &mut h.ambil, Ambil::Belok, t("Klik titik belok"), true);
                    if ui.add_enabled(!h.m.belok.is_empty(), egui::Button::new(t("Hapus semua"))).clicked() {
                        h.m.belok.clear();
                        h.ambil = None;
                    }
                });
                let mut buang = None;
                for (i, v) in h.m.belok.iter().enumerate() {
                    ui.horizontal(|ui| {
                        ui.label(format!("{} · E {} · N {}", i + 1, angka(v[0], 1), angka(v[1], 1)));
                        if ui.small_button(t("Pindah")).clicked() {
                            h.ambil = Some(Ambil::Pindah(i));
                        }
                        if ui.small_button("✕").clicked() {
                            buang = Some(i);
                        }
                    });
                }
                if let Some(i) = buang {
                    h.m.belok.remove(i);
                    h.ambil = None;
                }
            }
            ui.checkbox(&mut h.m.hindari, t("Jangan lewati desain pit")).on_hover_text(t("Tepi jalan dan lereng potong / timbun tidak boleh masuk tapak pit"));
            ui.horizontal(|ui| {
                let sibuk = h.jalan.is_some();
                if ui.add_enabled(!sibuk, egui::Button::new(tebal(t("Buat Hauling Road")))).clicked() {
                    buat = true;
                }
                if sibuk {
                    ui.spinner();
                }
                if ui.add_enabled(h.kini.is_some(), egui::Button::new(t("Hapus"))).clicked() {
                    hapus = true;
                }
                if ui.add_enabled(h.kini.is_some(), egui::Button::new(t(".dxf permukaan"))).clicked() {
                    eks = true;
                }
            });
            if ui.checkbox(&mut h.permukaan, t("Tampilkan permukaan")).changed() {
                self.kotor = true;
            }
            if h.ambil.is_some() {
                ui.colored_label(Color32::from_rgb(0xe8, 0x59, 0x0c), t("Klik di peta 3D · klik tombol lagi / Esc = batal"));
            }
            if !h.galat.is_empty() {
                ui.colored_label(Color32::from_rgb(0xc9, 0x2a, 0x2a), format!("⚠ {}", h.galat));
            }
            if h.m.bebas && h.m.awal.is_none() {
                ui.small(RichText::new(t("Titik awal belum dipilih.")).color(redup()));
            }
            let Some(j) = h.pakai().cloned() else { return };
            ui.separator();
            egui::Grid::new("hr_var").num_columns(6).striped(true).spacing([10.0, 4.0]).show(ui, |ui| {
                for s in ["Varian", "Panjang (m)", "Potong (m³)", "Timbun (m³)", "Timbun maks (m)", ""] {
                    ui.label(tebal(t(s)).small());
                }
                ui.end_row();
                for (i, v) in h.vars.iter().enumerate() {
                    let nm = v.label.split(" · ").next().unwrap_or("");
                    ui.label(format!("{}{}{}", if i == h.terbaik { "★ " } else { "" }, i18n::t_opsi(nm).unwrap_or(nm), if v.capai { "" } else { " ⚠" })).on_hover_text(&v.label);
                    for x in [angka(v.l, 0), angka(v.vc, 0), angka(v.vf, 0), angka(v.df_m, 1)] {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| ui.label(x));
                    }
                    if Some(i) == h.kini {
                        ui.label(RichText::new(t("dipakai")).color(redup()));
                    } else if ui.small_button(t("Pakai")).clicked() {
                        pakai = Some(i);
                    }
                    ui.end_row();
                }
            });
            ui.small(RichText::new(t("★ = potong + timbun terkecil yang mencapai RL tujuan, panjang ≤ 1,3 × varian terpendek.")).color(redup()));
            ui.label(tr!("RL {} → {} · grade maks {}% (batas {}%) · lebar {} m", angka(j.zs, 1), angka(*j.zz.last().unwrap_or(&j.zs), 1), angka(j.gmax * 100.0, 1), angka(j.g * 100.0, 1), angka(j.w, 1)));
            ui.label(tr!("Potong maks {} m ({} berm) · timbun maks {} m · panjang minimum {} m", angka(j.dc_m, 1), j.berm, angka(j.df_m, 1), angka(j.need, 0)));
            if j.lf > 0.5 {
                ui.label(tr!("Tikungan {} m pada grade ≤ {}% · pelebaran maks {} m", angka(j.lf, 0), angka(j.gh * 100.0, 1), angka(j.e_max, 1)));
            }
            if !j.capai {
                ui.colored_label(
                    Color32::from_rgb(0xb3, 0x5c, 0x00),
                    tr!("⚠ RL tujuan tidak tercapai: ujung jalan {} m dari RL tujuan. Jauhkan titik, naikkan grade, atau pakai pola Berkelok / Zigzag.", angka(j.selisih.abs(), 1)),
                );
            }
        });
        self.hr.buka = buka;
        if buat {
            self.hr_buat();
        }
        if hapus {
            self.hr.buang();
            self.hr_pasang();
        }
        if let Some(i) = pakai {
            self.hr_pakai(i);
        }
        if eks {
            self.hr_ekspor();
        }
    }
}
