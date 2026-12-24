//! Ortofoto (a96): jendela File → Ortofoto, tempelan di 3D, panel Lapisan, latar Layout peta, dan simpan / buka di project
//! (`orto` di `.pit.json`, gambar JPEG ≤ 4096 px — sama dengan Pit Studio HTML).
use super::*;
use crate::foto;
use ps_core::layout::{Op, Peta};
use ps_core::orto;
use serde_json::{Value, json};
use std::sync::mpsc::{Receiver, channel};

pub struct Lapis {
    g: foto::Gambar,
    /// isi yang ditulis ke project
    src: Arc<str>,
    pub on: bool,
    op: f64,
    shade: bool,
    id: u64,
    /// segitiga topografi yang tertimpa; `None` = belum ditempel / topografi tidak tampil
    tri: Option<usize>,
}
pub(super) enum Pesan {
    Foto(String, Result<Box<(foto::Gambar, Arc<str>)>, String>),
    /// dari project: nilai asli + gambarnya
    Pulih(Value, Result<foto::Gambar, String>),
    Selesai,
}
#[derive(Default)]
pub struct OrUi {
    pub buka: bool,
    pub l: Vec<Lapis>,
    pub(super) rx: Option<Receiver<Pesan>>,
    /// belum selesai dibaca dari project / tidak terbaca: ditulis kembali apa adanya
    tunda: Vec<Value>,
    pesan: Vec<Result<u64, String>>,
    urut: u64,
}

/// terjemahan teks yang datang sebagai `String` (galat pembaca)
fn tb(s: &str) -> &str {
    i18n::t_opsi(s).unwrap_or(s)
}
fn src_jpeg(g: &foto::Gambar) -> Result<Arc<str>, String> {
    Ok(format!("data:image/jpeg;base64,{}", orto::ke_base64(&foto::jpeg(g.w, g.h, &g.rgba)?)).into())
}
fn dari_nilai(q: &Value) -> Result<foto::Gambar, String> {
    let b = q["src"].as_str().and_then(orto::dari_data_url).ok_or("data gambar rusak")?;
    let g = foto::dekode(&b)?;
    let mut a: orto::Affine = [0.0; 6];
    for (i, v) in a.iter_mut().enumerate() {
        *v = q["aff"][i].as_f64().ok_or("georeferensi rusak")?;
    }
    if a[0] * a[3] - a[2] * a[1] == 0.0 {
        return Err("georeferensi rusak".into());
    }
    let (w, h) = (g.width() as usize, g.height() as usize);
    // `aff` project berlaku untuk ukuran w × h yang tercatat
    let u = |k: &str, d: usize| q[k].as_u64().filter(|v| *v > 0).map_or(d, |v| v as usize);
    let aff = orto::skala(a, (u("w", w), u("h", h)), (w, h));
    let s = |k: &str| q[k].as_str().unwrap_or_default().to_string();
    Ok(foto::Gambar { nm: s("nm"), w, h, rgba: Arc::new(g.into_raw()), aff, full: s("full"), catatan: String::new() })
}

impl App {
    /// ambil `orto` dari project yang baru dibuka (gambar tidak ikut tersalin di tiap perhitungan)
    pub(super) fn or_buka(&mut self, pj: &mut Value) {
        self.or = OrUi { buka: self.or.buka, urut: self.or.urut, ..Default::default() };
        let Some(Value::Array(l)) = pj.as_object_mut().and_then(|o| o.remove("orto")) else { return };
        if l.is_empty() {
            return;
        }
        self.or.tunda = l.clone();
        let (tx, rx) = channel();
        self.or.rx = Some(rx);
        std::thread::spawn(move || {
            for q in l {
                let r = dari_nilai(&q);
                let _ = tx.send(Pesan::Pulih(q, r));
            }
            let _ = tx.send(Pesan::Selesai);
        });
    }
    /// `orSave`
    pub(super) fn or_simpan(&self, pj: &mut Value) {
        let v: Vec<Value> = (self.or.l.iter())
            .map(|l| json!({"nm": l.g.nm, "src": &*l.src, "w": l.g.w, "h": l.g.h, "aff": l.g.aff, "op": l.op, "on": l.on, "shade": l.shade, "full": l.g.full}))
            .chain(self.or.tunda.iter().cloned())
            .collect();
        if !v.is_empty() {
            pj["orto"] = v.into();
        }
    }

    pub(super) fn or_impor(&mut self, fs: Vec<std::path::PathBuf>) {
        if self.or.rx.is_some() || fs.is_empty() {
            return;
        }
        self.or.pesan.clear();
        let (tx, rx) = channel();
        self.or.rx = Some(rx);
        std::thread::spawn(move || {
            for (nm, r) in foto::baca(&fs) {
                let _ = tx.send(Pesan::Foto(nm, r.and_then(|g| src_jpeg(&g).map(|s| Box::new((g, s))))));
            }
            let _ = tx.send(Pesan::Selesai);
        });
    }

    pub(super) fn cek_orto(&mut self, ctx: &egui::Context) {
        while let Some(m) = self.or.rx.as_ref().and_then(|r| r.try_recv().ok()) {
            match m {
                Pesan::Foto(nm, Err(e)) => self.or.pesan.push(Err(format!("{nm}: {}", tb(&e)))),
                Pesan::Foto(_, Ok(b)) => {
                    let id = self.or_tambah(b.0, b.1, 1.0, true, true);
                    self.or.pesan.push(Ok(id));
                }
                Pesan::Pulih(q, Ok(g)) => {
                    self.or.tunda.retain(|v| *v != q);
                    let src = q["src"].as_str().unwrap_or_default().into();
                    self.or_tambah(g, src, q["op"].as_f64().unwrap_or(1.0).clamp(0.2, 1.0), q["on"] != false, q["shade"] != false);
                }
                Pesan::Pulih(q, Err(e)) => {
                    let s = tr!("Ortofoto {} tidak terbaca ({}); datanya tetap disimpan di project.", q["nm"].as_str().unwrap_or("?"), tb(&e));
                    self.or.pesan.push(Err(s.clone()));
                    self.pesan = s;
                }
                Pesan::Selesai => self.or.rx = None,
            }
        }
        if self.or.rx.is_some() {
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
        }
    }
    fn or_tambah(&mut self, g: foto::Gambar, src: Arc<str>, op: f64, on: bool, shade: bool) -> u64 {
        self.or.urut += 1;
        let id = self.or.urut;
        self.or.l.push(Lapis { g, src, on, op, shade, id, tri: None });
        self.kotor = true;
        id
    }
    /// demo bab S: foto latihan yang dibuat di memori
    pub(super) fn or_latihan(&mut self, g: foto::Gambar) {
        if let Ok(src) = src_jpeg(&g) {
            self.or_tambah(g, src, 0.9, true, true);
        }
    }
    fn or_hapus(&mut self, id: u64) {
        self.or.l.retain(|l| l.id != id);
        self.or.pesan.retain(|p| *p != Ok(id));
        self.kotor = true;
    }

    /// tempelan semua foto pada mesh topografi yang baru dibangun
    pub(super) fn or_mesh(&mut self) -> Vec<render3d::Foto> {
        let ada = !self.or.l.is_empty() && self.mesh.tri_blok.contains(&ps_core::TOPO);
        let o = self.proyek.pusat();
        (self.or.l.iter_mut())
            .map(|l| {
                let verts = if ada { orto::tempel(&self.mesh, &o, &l.g.aff, l.g.w, l.g.h, l.shade.then_some(&self.wr.topo)) } else { Vec::new() };
                l.tri = ada.then_some(verts.len() / 18);
                render3d::Foto { id: l.id, w: l.g.w as u32, h: l.g.h as u32, rgba: l.g.rgba.clone(), verts }
            })
            .collect()
    }
    /// keburaman tiap foto (0 = disembunyikan)
    pub(super) fn or_op(&self) -> Vec<f32> {
        self.or.l.iter().map(|l| if l.on { l.op as f32 } else { 0.0 }).collect()
    }

    /// `ortoPeta`: latar Layout peta
    pub(super) fn or_latar(&self, p: &Peta) -> Vec<Op> {
        (self.or.l.iter().filter(|l| l.on))
            .map(|l| {
                let [a, d, b, e, c, f] = l.g.aff;
                let m = [a * p.k, -d * p.k, b * p.k, -e * p.k, p.x(c - a / 2.0 - b / 2.0), p.y(f - d / 2.0 - e / 2.0)];
                Op::Raster { m, nx: l.g.w, ny: l.g.h, rgba: l.g.rgba.clone(), alfa: l.op }
            })
            .collect()
    }
    pub(super) fn or_kunci(&self) -> String {
        self.or.l.iter().filter(|l| l.on).map(|l| format!("{}:{};", l.id, l.op)).collect()
    }

    /// baris panel Lapisan
    pub(super) fn or_lapisan(&mut self, ui: &mut egui::Ui) {
        let mut hapus = None;
        for l in &mut self.or.l {
            ui.horizontal(|ui| {
                ui.add_space(6.0);
                ui.checkbox(&mut l.on, "");
                let (r, _) = ui.allocate_exact_size(Vec2::new(16.0, 12.0), egui::Sense::hover());
                for (i, c) in [0x5b7a3a, 0x899060, 0xb79a6a, 0x8aa0ad].into_iter().enumerate() {
                    let c = Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, c as u8);
                    ui.painter().rect_filled(egui::Rect::from_min_size(r.min + Vec2::new(i as f32 * 4.0, 0.0), Vec2::new(4.0, 12.0)), 0.0, c);
                }
                if ui.small_button("✕").on_hover_text(t("Hapus")).clicked() {
                    hapus = Some(l.id);
                }
                ui.add(egui::Label::new(format!("{} · {}", t("Ortofoto"), l.g.nm)).truncate()).on_hover_text(&l.g.nm);
            });
        }
        if let Some(id) = hapus {
            self.or_hapus(id);
        }
    }

    pub(super) fn jendela_orto(&mut self, ctx: &egui::Context) {
        if !self.or.buka {
            return;
        }
        let (mut buka, mut impor, mut hapus) = (true, false, None);
        let topo = self.lapisan.iter().any(|l| l.jenis == impor::Jenis::Topo);
        egui::Window::new(t("Ortofoto")).id(egui::Id::unique("ortofoto")).open(&mut buka).default_width(380.0).default_pos(egui::pos2(300.0, 120.0)).show(ctx, |ui| {
            ui.small(RichText::new(t("Foto udara / citra yang ditempel pada permukaan topografi, tetap dengan shading dan relief. Pilih gambar + world file (mis. foto.jpg + foto.jgw) sekaligus, atau GeoTIFF (.tif). Koordinatnya harus sama dengan topografi.")).color(redup()));
            ui.horizontal(|ui| {
                let sibuk = self.or.rx.is_some();
                impor = ui.add_enabled(topo && !sibuk, egui::Button::new(format!("⇧ {}", t("Impor ortofoto…")))).clicked();
                if sibuk {
                    ui.spinner();
                    ui.label(t("Membaca…"));
                }
            });
            if !topo {
                ui.colored_label(BURUK, t("Impor topografi dulu: ortofoto ditempel pada permukaan topografi."));
            }
            for p in &self.or.pesan {
                match p {
                    Err(e) => drop(ui.colored_label(BURUK, format!("✗ {e}"))),
                    Ok(id) => {
                        let Some(l) = self.or.l.iter().find(|l| l.id == *id) else { continue };
                        let nm = if l.g.catatan.is_empty() { l.g.nm.clone() } else { format!("{} · {}", l.g.nm, tb(&l.g.catatan)) };
                        if l.tri == Some(0) {
                            ui.colored_label(BURUK, format!("⚠ {nm}: {}", t("tidak menimpa topografi yang dimuat (periksa sistem koordinat / world file)")));
                        } else {
                            ui.colored_label(OK, format!("✓ {nm}"));
                        }
                    }
                }
            }
            if self.or.l.is_empty() {
                ui.small(RichText::new(t("Belum ada ortofoto.")).color(redup()));
            }
            for l in &mut self.or.l {
                ui.separator();
                ui.horizontal(|ui| {
                    ui.checkbox(&mut l.on, "").on_hover_text(t("Tampilkan"));
                    if ui.small_button("✕").on_hover_text(t("Hapus")).clicked() {
                        hapus = Some(l.id);
                    }
                    ui.add(egui::Label::new(&l.g.nm).truncate()).on_hover_text(&l.g.nm);
                });
                ui.horizontal(|ui| {
                    let luar = if l.tri == Some(0) { format!(" · {}", t("di luar topografi")) } else { String::new() };
                    ui.small(RichText::new(format!("{}{luar}", l.g.full)).color(redup()));
                    if ui.checkbox(&mut l.shade, t("Bayangan relief")).on_hover_text(t("Dikalikan hillshade topografi supaya lereng dan teras tetap terbaca")).changed() {
                        self.kotor = true;
                    }
                    ui.spacing_mut().slider_width = 80.0;
                    ui.add(egui::Slider::new(&mut l.op, 0.2..=1.0).step_by(0.05).show_value(false)).on_hover_text(t("Transparansi"));
                });
            }
        });
        self.or.buka = buka;
        if let Some(id) = hapus {
            self.or_hapus(id);
        }
        if impor && let Some(f) = rfd::FileDialog::new().add_filter(t("Gambar + world file / GeoTIFF"), &foto::ekstensi()).pick_files() {
            self.or_impor(f);
        }
    }
}

#[cfg(test)]
mod uji {
    use super::*;
    /// ortofoto di project: gambar terbaca, `aff` disesuaikan bila ukuran tercatat berbeda; data rusak jadi galat, bukan panik
    #[test]
    fn dari_project() {
        let g = foto::Gambar { nm: "a".into(), w: 8, h: 4, rgba: Arc::new([90, 120, 60, 255].repeat(32)), aff: [2.0, 0.0, 0.0, -2.0, 101.0, 199.0], full: "8×4 px".into(), catatan: String::new() };
        let mut q = json!({"nm": "a", "src": &*src_jpeg(&g).unwrap(), "w": 8, "h": 4, "aff": g.aff, "full": "8×4 px"});
        let b = dari_nilai(&q).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!((b.w, b.h, b.aff, b.full.as_str()), (8, 4, g.aff, "8×4 px"));
        assert!(b.rgba[0].abs_diff(90) < 6 && b.rgba[1].abs_diff(120) < 6);
        q["w"] = 16.into();
        q["h"] = 8.into();
        assert_eq!(dari_nilai(&q).unwrap_or_else(|e| panic!("{e}")).aff, [4.0, 0.0, 0.0, -4.0, 102.0, 198.0]);
        q["aff"] = json!([1, 0, 0]);
        assert!(dari_nilai(&q).is_err());
        q["src"] = "data:image/jpeg;base64,AAAA".into();
        assert!(dari_nilai(&q).is_err());
    }
}
