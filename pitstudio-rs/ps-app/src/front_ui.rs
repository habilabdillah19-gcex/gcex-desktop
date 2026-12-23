//! Jendela Edit → Front galian bulanan (a12 planRun / planResult / planAccept): rangkaian bulan di atas pit yang sedang
//! terbuka (hasil *Buat pit* / Edit pit / string impor). Tiap front digali dari permukaan kerja (topografi − pit dasar −
//! bulan sebelumnya) sampai RL bawahnya di utas latar (`ps_core::desain::front`), diperiksa kelayakannya, lalu diterima
//! sebagai bulan berikutnya.
use super::*;
use ps_core::desain::front::{self, Bulan, Drop, Front, Isian, Rangkaian, Runcing};
use ps_core::permukaan_pit::Potong;
use ps_core::pit_final::PitFinal;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

type Ke<'a> = &'a dyn Fn(f64, f64, f64) -> Option<egui::Pos2>;
type MeshRk = (Vec<Potong>, Vec<Potong>);

struct Kerja {
    hasil: Arc<Mutex<Option<Result<(Bulan, MeshRk), String>>>>,
    maju: Arc<AtomicUsize>,
}

pub struct FrUi {
    pub buka: bool,
    fronts: Vec<Front>,
    /// pit dasar rangkaian (tetap selama masih ada bulan tersimpan)
    dasar: Option<Arc<PitFinal>>,
    rk: Option<Rangkaian>,
    kini: Option<Bulan>,
    mesh: Option<MeshRk>,
    /// mesh tanpa bulan yang belum diterima (dipulihkan saat dibatalkan)
    mesh_lama: Option<MeshRk>,
    jalan: Option<Kerja>,
    ukur: Arc<Mutex<Option<front::UkurDinding>>>,
    is: Isian,
    runcing: Runcing,
    runcing_on: bool,
    zbase: f64,
    galat: String,
    terima_nanti: bool,
}

impl Default for FrUi {
    fn default() -> Self {
        FrUi {
            buka: false,
            fronts: Vec::new(),
            dasar: None,
            rk: None,
            kini: None,
            mesh: None,
            mesh_lama: None,
            jalan: None,
            ukur: Default::default(),
            is: Isian { jaga_final: true, runcing: None, target: 80000.0, toleransi: 10.0, otomatis: true, beda_maks: 5.0 },
            runcing: Runcing { a: 75.0, izin: (70.0, 90.0), b: 4.0, n: 2.0, kotak: false },
            runcing_on: false,
            zbase: f64::NAN,
            galat: String::new(),
            terima_nanti: false,
        }
    }
}

fn merah() -> Color32 {
    Color32::from_rgb(0xc9, 0x2a, 0x2a)
}
fn hijau() -> Color32 {
    Color32::from_rgb(0x2b, 0x8a, 0x3e)
}
fn jingga() -> Color32 {
    Color32::from_rgb(0xe8, 0x59, 0x0c)
}
fn persen(v: f64) -> String {
    format!("{}{}%", if v >= 0.0 { "+" } else { "" }, angka(v, 1))
}
fn luas(r: &[[f64; 2]]) -> f64 {
    (0..r.len()).map(|i| (r[i], r[(i + 1) % r.len()])).map(|(p, q)| p[0] * q[1] - q[0] * p[1]).sum::<f64>().abs() / 2.0
}
fn tanya(isi: &str) -> bool {
    let r = rfd::MessageDialog::new().set_level(rfd::MessageLevel::Warning).set_title("Pit Studio").set_description(isi).set_buttons(rfd::MessageButtons::OkCancel).show();
    r == rfd::MessageDialogResult::Ok
}
/// angka opsional (NaN = kosong) dengan teks petunjuk
fn isian(ui: &mut egui::Ui, id: egui::Id, v: &mut f64, petunjuk: &str, lebar: f32) -> bool {
    let teks = |v: f64| if v.is_finite() { format!("{v}") } else { String::new() };
    let mut s: String = ui.data(|d| d.get_temp(id)).filter(|s: &String| s.trim().replace(',', ".").parse().unwrap_or(f64::NAN).to_bits() == v.to_bits() || (s.trim().is_empty() && v.is_nan())).unwrap_or_else(|| teks(*v));
    let ubah = ui.add(egui::TextEdit::singleline(&mut s).hint_text(petunjuk).desired_width(lebar)).changed();
    if ubah {
        *v = s.trim().replace(',', ".").parse().unwrap_or(f64::NAN);
    }
    ui.data_mut(|d| d.insert_temp(id, s));
    ubah
}

impl App {
    /// bulan tersimpan + bulan yang belum diterima
    fn fr_semua(&self) -> impl Iterator<Item = &Bulan> {
        self.fr.rk.iter().flat_map(|r| &r.bulan).chain(&self.fr.kini)
    }

    /// `planInit`: pit dasar mengikuti pit yang terbuka selama rangkaian masih kosong
    fn fr_siap(&mut self) -> bool {
        let Some(h) = self.pf.hasil.clone() else { return false };
        let ada = self.fr.rk.as_ref().is_some_and(|r| !r.bulan.is_empty());
        if ada || self.fr.jalan.is_some() || self.fr.dasar.as_ref().is_some_and(|d| Arc::ptr_eq(d, &h)) {
            return self.fr.rk.is_some();
        }
        let Some(pj) = self.pit_kini() else { return false };
        let l: Vec<Vec<[f64; 3]>> = h.hasil.s.iter().map(|q| q.pts.clone()).collect();
        self.fr.dasar = Some(h.clone());
        self.fr.kini = None;
        self.fr.mesh = None;
        self.fr.mesh_lama = None;
        self.kotor = true;
        match Rangkaian::baru(&pj, &l, h.surf.g.clone()) {
            Ok(mut r) => {
                r.sambung = self.fr.rk.as_ref().and_then(|q| q.sambung);
                self.fr.rk = Some(r);
            }
            Err(e) => {
                self.fr.rk = None;
                self.fr.galat = e;
            }
        }
        self.fr.ukur = Default::default();
        let u = self.fr.ukur.clone();
        std::thread::spawn(move || {
            let q = front::ukur_dinding(&l);
            if let Ok(mut g) = u.lock() {
                *g = Some(q);
            }
        });
        self.fr.rk.is_some()
    }

    pub(super) fn fr_buka(&mut self) {
        self.fr.buka = true;
        self.fr_siap();
    }

    /// `digStart` selesai untuk front / titik sambung / drop cut
    pub(super) fn fr_dig(&mut self, k: &str, pts: &[[f64; 3]]) {
        let kosong = |drop| Front { ring: Vec::new(), zb: f64::NAN, porsi: f64::NAN, drop };
        let Some(a) = pts.first() else { return };
        match k {
            "frp" if pts.len() < 3 => {
                self.pesan = t("Poligon minimal 3 titik.").into();
                return;
            }
            "frp" => self.fr.fronts.push(Front { ring: pts.iter().map(|p| [p[0], p[1]]).collect(), ..kosong(None) }),
            "frs" => {
                if let Some(r) = self.fr.rk.as_mut() {
                    r.sambung = Some([a[0], a[1]]);
                }
            }
            _ => {
                let b = pts.last().unwrap_or(a);
                let v = [b[0] - a[0], b[1] - a[1]];
                let v = (v[0].hypot(v[1]) > 3.0).then_some(v);
                self.fr.fronts.push(kosong(Some(Drop { s: Some([a[0], a[1]]), v, lf: f64::NAN })));
            }
        }
        self.dig = Default::default();
    }

    /// `planRun`; `tanya` = tampilkan konfirmasi
    fn fr_mulai(&mut self, konfirmasi: bool) {
        if self.fr.jalan.is_some() || !self.fr_siap() {
            return;
        }
        let (Some(pj), Some(rk), Some(d)) = (self.pit_kini(), self.fr.rk.clone(), self.fr.dasar.clone()) else { return };
        let mut is = self.fr.is.clone();
        is.runcing = self.fr.runcing_on.then_some(self.fr.runcing);
        self.fr.galat.clear();
        match rk.periksa(&pj, &self.fr.fronts, self.fr.zbase, &is) {
            Err(e) => {
                self.fr.galat = i18n::t_opsi(&e).map_or(e, String::from);
                return;
            }
            Ok(Some(q)) if konfirmasi && !tanya(&q) => return,
            _ => {}
        }
        self.fr_batalkan();
        let (fronts, zbase) = (self.fr.fronts.clone(), self.fr.zbase);
        let (hasil, maju) = (Arc::new(Mutex::new(None)), Arc::new(AtomicUsize::new(1)));
        let (h2, m2) = (hasil.clone(), maju.clone());
        std::thread::spawn(move || {
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let b = rk.hitung(&pj, &fronts, zbase, &is, &|i, _| m2.store(i, Ordering::Relaxed))?;
                let m = d.mesh_bulan(&rk.bulan.iter().chain([&b]).collect::<Vec<_>>());
                Ok((b, m))
            }))
            .unwrap_or_else(|_| Err(t("galat internal saat membuat front").into()));
            if let Ok(mut g) = h2.lock() {
                *g = Some(r);
            }
        });
        self.fr.jalan = Some(Kerja { hasil, maju });
    }

    pub(super) fn fr_cek(&mut self, ctx: &egui::Context) {
        // pit yang diganti saat jendela terbuka langsung menjadi pit dasar baru (bila belum ada bulan)
        if self.fr.buka {
            self.fr_siap();
        }
        let Some(k) = &self.fr.jalan else { return };
        let Some(r) = k.hasil.lock().ok().and_then(|mut g| g.take()) else {
            ctx.request_repaint_after(std::time::Duration::from_millis(150));
            return;
        };
        self.fr.jalan = None;
        match r {
            Ok((b, m)) => {
                self.fr.kini = Some(b);
                self.fr.mesh_lama = self.fr.mesh.replace(m);
                self.kotor = true;
                if std::mem::take(&mut self.fr.terima_nanti) {
                    self.fr_terima();
                }
            }
            Err(e) => self.fr.galat = e,
        }
    }

    fn fr_batalkan(&mut self) {
        if self.fr.kini.take().is_some() {
            self.fr.mesh = self.fr.mesh_lama.take();
            self.kotor = true;
        }
    }

    /// `planAccept` (konfirmasi kelayakan sudah dilakukan pemanggil)
    fn fr_terima(&mut self) {
        let (Some(b), Some(r)) = (self.fr.kini.take(), self.fr.rk.as_mut()) else { return };
        self.fr.zbase = b.zreach - 10.0;
        r.bulan.push(b);
        self.pesan = tr!("Bulan ke-{} disimpan. Permukaan kerja diperbarui — gambar front bulan berikutnya.", r.bulan.len());
        self.fr.fronts.clear();
        self.fr.mesh_lama = None;
        self.kotor = true;
    }

    /// `planReset`
    fn fr_reset(&mut self) {
        self.fr = FrUi { buka: self.fr.buka, is: self.fr.is.clone(), runcing: self.fr.runcing, runcing_on: self.fr.runcing_on, ..Default::default() };
        self.fr_siap();
        self.kotor = true;
    }

    /// `planExport(k)`
    fn fr_ekspor(&mut self, k: usize, dir: Option<&std::path::Path>) {
        let (Some(pj), Some(d), Some(l)) = (self.pit_kini(), &self.fr.dasar, self.fr.rk.as_ref().and_then(|r| r.bulan.get(..=k))) else { return };
        let (tgl, hari) = pit_ui::tanggal();
        let (nm, isi) = match d.bulan_str(&pj, &l[..k], &l[k], &tgl, self.pf.potong, self.pf.tutup) {
            Ok(q) => q,
            Err(e) => {
                self.pesan = tr!("⚠ Gagal mengekspor: {}", e);
                return;
            }
        };
        let nm = format!("{nm}_{hari}.str");
        let path = match dir {
            Some(d) => Some(d.join(&nm)),
            None => rfd::FileDialog::new().add_filter("str", &["str"]).set_file_name(&nm).save_file(),
        };
        let Some(path) = path else { return };
        self.pesan = match std::fs::write(&path, isi) {
            Ok(()) => tr!("Diekspor: {}", path.display()),
            Err(e) => tr!("⚠ Gagal mengekspor: {}", e),
        };
    }

    /// "Muat pit final…": string pit final → `fin` di project (batas Staging & front bulanan)
    fn fr_muat_final(&mut self) {
        let Some(p) = rfd::FileDialog::new().add_filter("STR / DXF / CSV / TXT", &["str", "dxf", "csv", "txt"]).pick_file() else { return };
        let nm = p.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        let r = std::fs::read(&p).map_err(|e| e.to_string()).and_then(|b| ps_core::berkas::baca_garis(&b, &nm)).map(|q| q.0);
        match r {
            Ok(l) if !l.is_empty() => {
                if let Some(pj) = self.pit.as_mut() {
                    pj["fin"] = serde_json::json!({ "nm": nm, "L": l });
                    self.pesan = tr!("Pit final dimuat: {} ({} string).", nm, l.len());
                }
            }
            Ok(_) => self.pesan = tr!("⚠ {}: tidak ada string berkoordinat", nm),
            Err(e) => self.pesan = format!("⚠ {nm}: {e}"),
        }
    }

    /// kait uji `PITSTUDIO_FRONT="rlbase|target|e,n;e,n;…[|s:e,n][|terima]"` (poligon dipisah `/`)
    pub(super) fn fr_kait(&mut self, v: &str) {
        self.fr_buka();
        let titik = |q: &str| -> Vec<[f64; 2]> {
            q.split(';').filter_map(|x| x.split_once(',')).filter_map(|(a, b)| Some([a.trim().parse().ok()?, b.trim().parse().ok()?])).collect()
        };
        let a: Vec<&str> = v.split('|').collect();
        self.fr.zbase = a.first().and_then(|x| x.parse().ok()).unwrap_or(f64::NAN);
        self.fr.is.target = a.get(1).and_then(|x| x.parse().ok()).unwrap_or(0.0);
        for r in a.get(2).unwrap_or(&"").split('/') {
            self.fr.fronts.push(Front { ring: titik(r), zb: f64::NAN, porsi: f64::NAN, drop: None });
        }
        for q in a.iter().skip(3) {
            if let (Some(p), Some(r)) = (q.strip_prefix("s:"), self.fr.rk.as_mut()) {
                r.sambung = titik(p).first().copied();
            }
            self.fr.terima_nanti |= *q == "terima";
        }
        self.fr_mulai(false);
    }

    /// rangkaian bulan sedang ditampilkan di 3D (`planDraw`): menggantikan mesh pit final
    pub(super) fn fr_mesh(&self, m: &mut Mesh, o: &[f64; 3]) -> bool {
        let Some((pit, topo)) = self.fr.mesh.as_ref().filter(|_| self.fr.buka) else { return false };
        let batas = |l: &[Potong]| l.iter().flat_map(|q| &q.z).fold((f64::MAX, f64::MIN), |(a, b), &z| (a.min(z), b.max(z)));
        let (a, b) = batas(pit);
        for q in pit {
            ps_core::tambah_segitiga(m, &q.x, &q.y, &q.z, &q.t, o, &|z| ps_core::warna_pit(z, a, b));
        }
        let (a, b) = batas(topo);
        for q in topo {
            ps_core::tambah_segitiga(m, &q.x, &q.y, &q.z, &q.t, o, &|z| ps_core::warna_topo(z, a, b));
        }
        !topo.is_empty()
    }

    /// string bulan-bulan untuk 3D
    pub(super) fn fr_string(&self) -> Vec<ps_core::desain::Str> {
        if self.fr.buka { self.fr_semua().flat_map(|b| b.string()).collect() } else { Vec::new() }
    }

    /// RL permukaan kerja (pit dasar + semua bulan)
    fn fr_z(&self, e: f64, n: f64) -> f64 {
        let z = self.fr.dasar.as_ref().map_or(f64::NAN, |d| d.surf_zf(e, n));
        let z = self.fr_semua().map(|b| ps_core::tin_pit::grid_z(&b.permukaan.g, e, n)).fold(z, f64::min);
        if z.is_finite() { z } else { 0.0 }
    }

    /// poligon front, titik sambung, arah drop cut, lintasan akses, label RL (`planRender` + `planDraw`)
    pub(super) fn fr_overlay(&self, p: &egui::Painter, ke: Ke) {
        if !self.fr.buka {
            return;
        }
        let label = |e: f64, n: f64, z: f64, s: &str, c: Color32| {
            if let Some(q) = ke(e, n, z) {
                let g = p.layout_no_wrap(s.into(), egui::FontId::proportional(12.0), Color32::WHITE);
                let r = egui::Align2::CENTER_BOTTOM.anchor_size(q, g.size() + egui::vec2(8.0, 4.0));
                p.rect_filled(r, 3.0, c);
                p.galley(r.min + egui::vec2(4.0, 2.0), g, Color32::WHITE);
            }
        };
        let garis = |l: &[[f64; 3]], dz: f64, s: Stroke| {
            for w in l.windows(2) {
                if let (Some(a), Some(b)) = (ke(w[0][0], w[0][1], w[0][2] + dz), ke(w[1][0], w[1][1], w[1][2] + dz)) {
                    p.line_segment([a, b], s);
                }
            }
        };
        let tepi = Color32::from_rgb(0xc2, 0x41, 0x0c);
        for (i, f) in self.fr.fronts.iter().enumerate() {
            if let Some(d) = &f.drop {
                let Some(s) = d.s.or_else(|| self.fr.rk.as_ref()?.bulan.last()?.ujung) else { continue };
                let z = self.fr_z(s[0], s[1]);
                if let Some(v) = d.v {
                    let l = v[0].hypot(v[1]).max(1e-9);
                    garis(&[[s[0], s[1], z], [s[0] + v[0] / l * 40.0, s[1] + v[1] / l * 40.0, z]], 0.8, Stroke::new(2.5, jingga()));
                }
                label(s[0], s[1], z + 3.0, &format!("↧ drop cut {}", i + 1), tepi);
                continue;
            }
            let r: Vec<[f64; 3]> = f.ring.iter().chain(f.ring.first()).map(|q| [q[0], q[1], 0.0]).collect();
            let r: Vec<[f64; 3]> = ps_core::permukaan_pit::densify(&r, 3.0).iter().map(|q| [q[0], q[1], self.fr_z(q[0], q[1])]).collect();
            garis(&r, 0.6, Stroke::new(2.5, jingga()));
            let n = f.ring.len().max(1) as f64;
            let c = f.ring.iter().fold([0.0, 0.0], |a, q| [a[0] + q[0] / n, a[1] + q[1] / n]);
            label(c[0], c[1], self.fr_z(c[0], c[1]) + 3.0, &format!("Front {}", i + 1), tepi);
        }
        let Some(rk) = &self.fr.rk else { return };
        if let Some(s) = rk.sambung {
            label(s[0], s[1], self.fr_z(s[0], s[1]) + 2.0, t("◎ sambung jalan"), hijau());
        }
        for (k, b) in rk.bulan.iter().enumerate() {
            for s in b.string().iter().filter(|s| s.t == "floor") {
                if let Some(q) = s.pts.iter().max_by(|a, b| a[0].total_cmp(&b[0])) {
                    label(q[0], q[1], s.z + 0.6, &tr!("Bln {} · RL {}", k + 1, angka(s.z, 1)), merah());
                }
            }
        }
        let hw = self.prm_f("rW").unwrap_or(15.0) / 2.0;
        let ungu = Color32::from_rgb(0x9c, 0x36, 0xb5);
        for a in self.fr_semua().last().iter().filter_map(|b| b.akses.as_ref()).flatten().filter(|a| a.ok) {
            // jalan lama yang dipakai: pita ungu selebar jalan rencana di sumbunya
            for l in a.ruas.iter().flat_map(|r| &r.sumbu) {
                let sisi = |sd: f64| -> Vec<[f64; 3]> {
                    (0..l.len())
                        .map(|i| {
                            let (q, r) = (l[(i + 1).min(l.len() - 1)], l[i.saturating_sub(1)]);
                            let (dx, dy) = (q[0] - r[0], q[1] - r[1]);
                            let d = dx.hypot(dy).max(1e-9);
                            [l[i][0] - dy / d * hw * sd, l[i][1] + dx / d * hw * sd, l[i][2]]
                        })
                        .collect()
                };
                let (u, v) = (sisi(1.0), sisi(-1.0));
                for i in 1..l.len() {
                    let q: Vec<egui::Pos2> = [u[i - 1], u[i], v[i], v[i - 1]].iter().filter_map(|c| ke(c[0], c[1], c[2] + 0.9)).collect();
                    if q.len() == 4 {
                        p.add(egui::Shape::convex_polygon(q, ungu.gamma_multiply(0.4), Stroke::NONE));
                    }
                }
                garis(&u, 0.9, Stroke::new(1.5, ungu));
                garis(&v, 0.9, Stroke::new(1.5, ungu));
            }
            garis(&a.lintasan, 0.8, Stroke::new(2.5, hijau()));
        }
    }

    pub(super) fn jendela_front(&mut self, ctx: &egui::Context) {
        if !self.fr.buka {
            return;
        }
        let mut buka = true;
        let siap = self.fr.rk.is_some();
        let bebas = self.fr.jalan.is_none();
        let pn = ["pA", "pB", "pN", "rW"].map(|k| self.prm_f(k).unwrap_or(0.0));
        let fin = self.pit.as_ref().map(|p| &p["fin"]).filter(|f| f["L"].as_array().is_some_and(|l| !l.is_empty())).map(|f| (f["nm"].as_str().unwrap_or("").to_string(), f["L"].as_array().map_or(0, Vec::len)));
        let (mut gambar, mut drop_auto, mut mulai, mut terima, mut batal, mut reset, mut ekspor, mut muat) = (None, false, false, false, false, false, None, false);
        egui::Window::new(t("Edit › Front galian bulanan")).open(&mut buka).default_pos([252.0, 84.0]).default_size([500.0, 700.0]).min_width(420.0).vscroll(true).show(ctx, |ui| {
            ui.small(RichText::new(t("Untuk rencana bulanan dari pit yang sudah ada. Gambar satu atau beberapa poligon front; tiap front digali dari permukaan kerja (topografi dikurangi pit dasar dan bulan-bulan sebelumnya) turun sampai RL bawahnya, tidak melewati pit final, dengan jalan masuk dari bibir terendah. Volume yang dilaporkan = tambahan galian bulan itu. Geoteknik & jalan memakai isian Desain.")).color(redup()));
            if !siap {
                ui.label(RichText::new(t("⚠ Buat pit dulu (Desain → Buat pit) sebagai pit dasar.")).color(merah()));
                return;
            }
            if self.pf.hasil.as_ref().zip(self.fr.dasar.as_ref()).is_some_and(|(a, b)| !Arc::ptr_eq(a, b)) {
                ui.small(RichText::new(t("⚠ Pit sudah berubah sejak rangkaian ini dimulai: bulan-bulan masih memakai pit dasar lama. Hapus rangkaian untuk memakai pit yang baru.")).color(jingga()));
            }
            ui.horizontal_wrapped(|ui| {
                muat = ui.button(t("▣ Muat pit final…")).clicked();
                ui.checkbox(&mut self.fr.is.jaga_final, t("Jangan melewati pit final")).on_hover_text(t("Dinding front dijepit ke dinding pit final (jarak tangkap sama dengan staging)"));
            });
            match &fin {
                Some((n, k)) => ui.small(tr!("Pit final: {} ({} string)", n, k)),
                None => ui.small(RichText::new(t("Pit final belum dimuat — hasil front tidak dibatasi.")).color(jingga())),
            };
            ui.checkbox(&mut self.fr.runcing_on, t("Dinding runcing (dinding sementara staging)"))
                .on_hover_text(t("Dinding front bulanan (dinding sementara staging) memakai sudut muka bench sendiri yang lebih curam dari dinding pit final. Sudut di luar rentang izin ditolak. Dinding yang menempel pit final tetap mengikuti pit final."));
            if self.fr.runcing_on {
                let r = &mut self.fr.runcing;
                ui.horizontal_wrapped(|ui| {
                    ui.small(t("Muka bench"));
                    ui.add(egui::DragValue::new(&mut r.a).speed(0.5).suffix("°"));
                    ui.small(t("izin"));
                    ui.add(egui::DragValue::new(&mut r.izin.0).speed(0.5));
                    ui.small("–");
                    ui.add(egui::DragValue::new(&mut r.izin.1).speed(0.5).suffix("°"));
                    ui.small(t("Berm"));
                    ui.add(egui::DragValue::new(&mut r.b).speed(0.1).range(0.0..=50.0).suffix(" m"));
                    ui.small(t("tiap"));
                    ui.add(egui::DragValue::new(&mut r.n).range(1.0..=20.0).max_decimals(0));
                    ui.small(t("bench"));
                });
                ui.checkbox(&mut r.kotak, t("Bangun dari lantai ke atas (uji coba; poligon = lantai)"))
                    .on_hover_text(t("Uji coba. Poligon yang digambar = LANTAI front di RL bawah. Bench dibangun dari lantai ke atas dengan garis sejajar, jalan naik menempel dinding sampai bertemu permukaan. Tanpa centang: poligon = batas di permukaan."));
            }
            let u = self.fr.ukur.lock().ok().and_then(|g| *g);
            if let Some(u) = u.filter(|u| u.n_curam + u.n_landai > 0) {
                ui.horizontal_wrapped(|ui| {
                    let mut s = t("Terukur dari pit dasar:").to_string();
                    if u.n_curam > 0 {
                        s += &tr!(" muka bench curam ±{}° ({}% titik)", angka(u.curam, 0), angka(100.0 * u.n_curam as f64 / (u.n_curam + u.n_landai) as f64, 0));
                    }
                    if u.n_landai > 0 {
                        s += &tr!(" · muka landai ±{}°", angka(u.landai, 0));
                    }
                    ui.small(s);
                    if u.n_curam > 0 && ui.small_button(tr!("pakai {}°", angka(u.curam, 0))).clicked() {
                        self.fr.runcing.a = u.curam.round();
                        self.fr.runcing_on = true;
                    }
                });
            }
            ui.separator();
            egui::Grid::new("fr_isian").num_columns(2).spacing([10.0, 4.0]).show(ui, |ui| {
                ui.label(tebal(t("RL base bulan ini")));
                ui.horizontal(|ui| {
                    isian(ui, ui.scope_id().with("fr_zb"), &mut self.fr.zbase, t("mis. 258"), 80.0);
                    ui.small("m");
                });
                ui.end_row();
                ui.label(t("Target volume"));
                ui.add(egui::DragValue::new(&mut self.fr.is.target).speed(500.0).range(0.0..=1e9).suffix(" m³"));
                ui.end_row();
                ui.label(t("Toleransi"));
                ui.add(egui::DragValue::new(&mut self.fr.is.toleransi).speed(0.5).range(0.1..=100.0).suffix(" %"));
                ui.end_row();
                ui.label(t("Beda antar bulan maks")).on_hover_text(t("Batas kenaikan / penurunan volume terhadap bulan sebelumnya (bulan pertama: terhadap pit dasar). Kosong = tidak diperiksa."));
                ui.horizontal(|ui| {
                    isian(ui, ui.scope_id().with("fr_bd"), &mut self.fr.is.beda_maks, "", 60.0);
                    ui.small("%");
                });
                ui.end_row();
            });
            ui.checkbox(&mut self.fr.is.otomatis, t("Sesuaikan ukuran poligon otomatis ke target (dibagi rata per front)"))
                .on_hover_text(t("Poligon tiap front diperbesar / diperkecil merata sampai volumenya = target dibagi jumlah front"));
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                let on = self.dig.aktif;
                let mut tb = |ui: &mut egui::Ui, k: &'static str, s: &str, tip: &str| {
                    let lb = if on == Some(k) { format!("✓ {}", t("Selesai")) } else { s.to_string() };
                    if ui.selectable_label(on == Some(k), lb).on_hover_text(tip).clicked() {
                        gambar = Some(k);
                    }
                };
                tb(ui, "frp", t("✚ Gambar poligon front"), t("klik titik-titik batas front, klik ganda = selesai"));
                tb(ui, "frs", t("◎ Titik sambung jalan"), t("Jalan front dimulai dari bibir yang paling dekat dengan titik ini. Kosong = ujung jalan bulan sebelumnya."));
                tb(ui, "frd", t("↧ Ramp turun di lantai (drop cut)"), t("Klik titik awal ramp di lantai pit (ujung bawah jalan lama), klik sekali lagi ke arah turun, Enter. Jalan lama diteruskan menuruni lantai lama (ramp + lantai kecil di RL bawah) tanpa memundurkan dinding."));
                if self.fr.rk.as_ref().and_then(|r| r.bulan.last()).is_some_and(|b| b.ujung.is_some())
                    && ui.button(t("↧ Drop cut dari jalan bulan lalu")).on_hover_text(t("Awal ramp = ujung bawah jalan bulan lalu, arah otomatis (lantai terpanjang)")).clicked()
                {
                    drop_auto = true;
                }
            });
            // daftar front
            let mut hapus = None;
            if self.fr.fronts.is_empty() {
                ui.small(RichText::new(t("Belum ada poligon front.")).color(redup()));
            }
            for (i, f) in self.fr.fronts.iter_mut().enumerate() {
                ui.push_id(i, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        let s = match &f.drop {
                            Some(d) if d.s.is_some() => t("drop cut").to_string(),
                            Some(_) => t("drop cut (awal = ujung jalan bulan lalu)").to_string(),
                            None => format!("{} m²", angka(luas(&f.ring), 0)),
                        };
                        ui.small(tebal(&format!("Front {} · {s}", i + 1)));
                        ui.small(t("RL bawah"));
                        isian(ui, ui.scope_id().with("zb"), &mut f.zb, t("base"), 56.0);
                        ui.small(t("porsi")).on_hover_text(t("Porsi volume front ini (% dari target). Kosong = sisa target dibagi rata."));
                        isian(ui, ui.scope_id().with("w"), &mut f.porsi, t("rata"), 40.0);
                        ui.small("%");
                        if ui.small_button("✕").clicked() {
                            hapus = Some(i);
                        }
                    });
                });
            }
            if let Some(i) = hapus {
                self.fr.fronts.remove(i);
            }
            if let Some(s) = self.fr.rk.as_ref().and_then(|r| r.sambung) {
                ui.horizontal(|ui| {
                    ui.small(tr!("Titik sambung jalan: E {} N {}", angka(s[0], 1), angka(s[1], 1)));
                    if ui.small_button("✕").clicked()
                        && let Some(r) = self.fr.rk.as_mut()
                    {
                        r.sambung = None;
                    }
                });
            }
            ui.add_space(4.0);
            if let Some(k) = &self.fr.jalan {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(tr!("Menghitung front {} dari {}…", k.maju.load(Ordering::Relaxed), self.fr.fronts.len()));
                });
            } else if ui.button(t("▶ Buat front bulan ini")).clicked() {
                mulai = true;
            }
            if !self.fr.galat.is_empty() {
                ui.label(tebal(t("✖ TIDAK BISA DIBUAT")).color(merah()));
                ui.label(RichText::new(&self.fr.galat).color(merah()));
                let s = front::saran_galat(&self.fr.galat);
                if !s.is_empty() && !self.fr.galat.contains("Saran:") {
                    ui.small(tr!("Saran: {}", i18n::t_opsi(s).unwrap_or(s)));
                }
            }
            if let (Some(b), Some(rk)) = (&self.fr.kini, &self.fr.rk) {
                ui.separator();
                hasil(ui, b, rk, &pn, self.fr.is.beda_maks);
                ui.horizontal(|ui| {
                    terima = ui.add_enabled(bebas, egui::Button::new(tr!("✓ Jadikan bulan ke-{} (lanjut bulan berikutnya)", rk.bulan.len() + 1))).clicked();
                    batal = ui.button(t("Batalkan")).clicked();
                });
            }
            if let Some(rk) = self.fr.rk.as_ref().filter(|r| !r.bulan.is_empty()) {
                ui.separator();
                egui::Grid::new("fr_bulan").striped(true).spacing([10.0, 4.0]).show(ui, |ui| {
                    for h in ["Bulan", "RL base", "Front", "Volume", "Δ", ""] {
                        ui.small(tebal(t(h)));
                    }
                    ui.end_row();
                    let mut pv = rk.dasar_vol;
                    for (k, b) in rk.bulan.iter().enumerate() {
                        ui.small((k + 1).to_string());
                        let z = angka(b.zreach, 1);
                        if b.zreach > b.zbase + 0.01 {
                            ui.small(RichText::new(tr!("{} (target {})", z, angka(b.zbase, 1))).color(merah()));
                        } else {
                            ui.small(z);
                        }
                        ui.small(b.fr.len().to_string());
                        ui.small(format!("{} m³", angka(b.jumlah, 0)));
                        ui.small(if pv > 0.0 { persen(100.0 * (b.jumlah - pv) / pv) } else { String::new() });
                        if ui.small_button(".str").clicked() {
                            ekspor = Some(k);
                        }
                        ui.end_row();
                        pv = b.jumlah;
                    }
                });
                reset = ui.add_enabled(bebas, egui::Button::new(RichText::new(t("✕ Hapus rangkaian bulan")).color(merah()))).clicked();
            }
        });
        if let Some(k) = gambar {
            if self.dig.aktif == Some(k) { self.dig_selesai() } else { self.dig_mulai(k) }
        }
        if drop_auto {
            self.fr.fronts.push(Front { ring: Vec::new(), zb: f64::NAN, porsi: f64::NAN, drop: Some(Drop { s: None, v: None, lf: f64::NAN }) });
        }
        if muat {
            self.fr_muat_final();
        }
        if mulai {
            self.fr_mulai(true);
        }
        if terima && let Some(b) = &self.fr.kini {
            let g: Vec<String> = b.syarat.iter().filter(|c| c.gagal).map(|c| format!("• {}", c.pesan)).collect();
            let n = self.fr.rk.as_ref().map_or(1, |r| r.bulan.len() + 1);
            if g.is_empty() || tanya(&tr!("Bulan ini BELUM LAYAK: {} syarat tidak terpenuhi.\n\n{}\n\nTetap simpan sebagai bulan ke-{}?", g.len(), g.join("\n"), n)) {
                self.fr_terima();
            }
        }
        if batal {
            self.fr_batalkan();
        }
        if let Some(k) = ekspor {
            self.fr_ekspor(k, None);
        }
        if reset && tanya(t("Hapus semua bulan dalam rangkaian ini?")) {
            self.fr_reset();
        }
        if !buka {
            self.fr.buka = false;
            self.kotor = true;
            if self.dig.aktif.is_some_and(|k| k.starts_with("fr")) {
                self.dig_batal();
            }
        }
    }
}

/// `planResult`; `pn` = muka bench, berm, tiap N bench, lebar jalan (isian Desain)
fn hasil(ui: &mut egui::Ui, b: &Bulan, rk: &Rangkaian, pn: &[f64; 4], beda_maks: f64) {
    let (prev, dt) = (rk.pembanding(), 100.0 * (b.jumlah - b.target) / b.target);
    let dp = 100.0 * (b.jumlah - prev) / prev;
    ui.label(tebal(&tr!("Bulan ke-{} · RL base {}", rk.bulan.len() + 1, angka(b.zreach, 1))));
    if b.zreach > b.zbase + 0.01 {
        ui.small(RichText::new(tr!("target RL {} belum tercapai: volume target tidak cukup untuk menurunkan lantai sedalam itu", angka(b.zbase, 1))).color(merah()));
    }
    egui::Grid::new("fr_hasil").striped(true).spacing([10.0, 4.0]).show(ui, |ui| {
        for h in ["Front", "RL bawah", "Luas", "Volume", "Geser"] {
            ui.small(tebal(t(h)));
        }
        ui.end_row();
        for (k, f) in b.fr.iter().enumerate() {
            ui.small((k + 1).to_string());
            let z = angka(f.zf, 1);
            if f.zf > f.zb + 0.01 {
                ui.small(RichText::new(tr!("{} (batas {})", z, angka(f.zb, 1))).color(jingga()));
            } else {
                ui.small(z);
            }
            ui.small(format!("{} m²", angka(f.luas, 0)));
            ui.small(format!("{} m³", angka(f.v, 0)));
            let g = format!("{}{} m", if f.d > 0.0 { "+" } else { "" }, angka(f.d, 1));
            ui.small(if f.mentok { RichText::new(format!("{g} ({})", t("mentok"))).color(jingga()) } else { RichText::new(g) });
            ui.end_row();
        }
    });
    ui.label(tebal(&tr!("Total tambahan galian: {} m³", angka(b.jumlah, 0))));
    // planFeasHtml
    let g = b.syarat.iter().filter(|c| c.gagal).count();
    let (c, s) = if g > 0 {
        (merah(), tr!("✖ BELUM LAYAK — {} syarat tidak terpenuhi, {} catatan", g, b.syarat.len() - g))
    } else if !b.syarat.is_empty() {
        (jingga(), tr!("⚠ LAYAK DENGAN CATATAN — {} hal perlu diperiksa", b.syarat.len()))
    } else {
        (hijau(), t("✔ LAYAK — semua syarat simulasi terpenuhi").to_string())
    };
    ui.label(tebal(&s).color(c));
    for q in &b.syarat {
        ui.small(RichText::new(format!("{} {}", if q.gagal { "✖" } else { "⚠" }, q.pesan)).color(if q.gagal { merah() } else { jingga() }));
        ui.small(RichText::new(tr!("Saran: {}", q.saran)).color(redup()));
    }
    ui.add_space(4.0);
    let warna = |ok: bool| if ok { hijau() } else { merah() };
    if dt.is_finite() {
        ui.small(RichText::new(tr!("Terhadap target {} m³: {} (toleransi ±{}%)", angka(b.target, 0), persen(dt), b.toleransi)).color(warna(dt.abs() <= b.toleransi)));
    }
    if dp.is_finite() {
        let ok = !(dp.abs() > beda_maks);
        let s = if rk.bulan.is_empty() { tr!("Terhadap pit dasar ({} m³): {}", angka(prev, 0), persen(dp)) } else { tr!("Terhadap bulan sebelumnya ({} m³): {}", angka(prev, 0), persen(dp)) };
        ui.small(RichText::new(s).color(warna(ok)));
    }
    match b.runcing {
        Some(r) => {
            ui.small(tr!("Dinding front: runcing — muka bench {}°, berm {} m tiap {} bench", r.a, r.b, r.n));
            if r.kotak {
                ui.small(t("Bentuk kotak: poligon = lantai; bench sejajar bersudut tajam dari lantai ke atas."));
            }
        }
        None => {
            ui.small(tr!("Dinding front: geoteknik Desain (muka bench {}°, berm {} m tiap {} bench)", pn[0], pn[1], pn[2]));
        }
    }
    match b.final_ {
        Some(f) if f.luar + f.dalam == 0 => ui.small(RichText::new(t("Batas pit final: tidak ada titik galian yang melewati pit final")).color(hijau())),
        Some(f) => ui.small(RichText::new(tr!("Batas pit final: {} titik melewati pit final (maks {} m)", f.luar + f.dalam, angka(f.maks, 1))).color(merah())),
        None => ui.small(RichText::new(t("Pit final belum dimuat — batas final tidak dijaga.")).color(jingga())),
    };
    if let Some(c) = b.cek.as_ref().filter(|c| c.1 > 0) {
        let n = b.putus(pn[3]);
        let s = if n > 0 { tr!("{} sambungan putus", n) } else { t("tersambung").to_string() };
        ui.small(RichText::new(tr!("Jalan: {} m · kemiringan maks {}% · {}", angka(c.0, 0), c.2, s)).color(if n > 0 { merah() } else { tx() }));
    }
    match &b.akses {
        Some(a) => {
            if a.iter().any(|a| a.ok && a.ruas.as_ref().is_some_and(|r| !r.sumbu.is_empty())) {
                ui.small(RichText::new(t("Di tampilan 3D: garis hijau = lintasan akses, pita ungu = jalan lama yang dipakai (selebar jalan rencana).")).color(redup()));
            }
            for (k, a) in a.iter().enumerate() {
                let kepala = tr!("Akses Front {} dari titik sambung: ", k + 1);
                let s = if a.ok {
                    let mut s = tr!("tersambung · RL {} → {}", angka(a.z0, 1), angka(a.zf, 1));
                    match &a.ruas {
                        Some(r) => {
                            s += &tr!(" · jalan lama / permukaan lama {} m", angka(r.lama, 0));
                            if r.lama > 20.0 {
                                s += &tr!(" (kemiringan sumbu maks {}%)", angka(r.g_lama * 100.0, 0));
                                if r.w_lama.is_finite() {
                                    s += &tr!(", lebar tersempit ±{} m", if r.w_lama >= 50.0 { "≥50".into() } else { angka(r.w_lama, 0) });
                                }
                            }
                            s += &tr!(" + jalan rancangan {} m", angka(r.baru, 0));
                        }
                        None => s += &tr!(" · {} m · kemiringan maks {}%", angka(a.len, 0), angka(a.kemiringan * 100.0, 0)),
                    }
                    if a.timbunan > 0.3 {
                        s += &tr!(" · timbunan jalan maks {} m", angka(a.timbunan, 1));
                    }
                    s
                } else if !a.mulai {
                    t("TERPUTUS — titik sambung tidak berada di permukaan yang bisa dilalui").to_string()
                } else {
                    let di = a.di.map_or(String::new(), |p| format!(" (E {} N {} RL {})", angka(p[0], 1), angka(p[1], 1), angka(p[2], 1)));
                    if a.dalam_front {
                        tr!("TERPUTUS — lintasan masuk front tetapi berhenti{}, belum sampai lantai RL {}", di, angka(a.zf, 1))
                    } else {
                        tr!("TERPUTUS — lintasan tidak sampai ke front; berhenti {} m dari lantainya{}", angka(a.celah, 0), di)
                    }
                };
                ui.small(RichText::new(kepala + &s).color(warna(a.ok)));
            }
        }
        None => {
            ui.small(RichText::new(t("Isi titik sambung jalan untuk memeriksa akses dari jalan utama.")).color(redup()));
        }
    }
    for (k, f) in b.fr.iter().enumerate() {
        if f.drop {
            ui.small(RichText::new(tr!("Front {}: drop cut — jalan lama diteruskan menuruni lantai lama; dinding lama hanya dipotong bila lantainya lebih sempit dari galian ramp + lantai baru.", k + 1)).color(redup()));
            if f.lebih {
                ui.small(RichText::new(t("Volume minimum drop cut ini sudah melebihi porsinya.")).color(jingga()));
            }
        }
        if f.pushback {
            ui.small(RichText::new(tr!("Front {}: menutupi jalan bulan sebelumnya → dinding berjalan dimundurkan selebar jalan dan jalan dibangun ulang di dinding baru dari pintu masuk yang sama.", k + 1)).color(redup()));
        }
        for w in &f.warn {
            let w = w.trim_start_matches(['⚠', ' ']);
            ui.small(RichText::new(format!("Front {}: {w}", k + 1)).color(if w.starts_with('ℹ') { redup() } else { jingga() }));
        }
    }
}
