//! Block model 3D di dalam desain (a60) dengan kelas & filter per unsur (a84). Mesin: `ps_core::bm3d`. Blok digambar sebagai kotak
//! instansi di GPU; pilihan ikut diperbarui saat desain, topografi, atau aturan kadar berubah. Pengaturan disimpan di samping .exe.
use super::*;
use ps_core::bm3d::{self as b3, Atur, Kelas, KelasUnsur, Pilihan, Saring, Siap, Skema};
use ps_core::cadangan::{Aturan, Kelas as KelasGt};
use ps_core::laporan_bm::{Permukaan, Raster};
use serde::{Deserialize, Serialize};

#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct Pref {
    atur: Atur,
    /// kelas buatan pengguna per unsur (unsur lain: otomatis dari kuantil blok)
    kelas: KelasUnsur,
}
#[derive(Default)]
pub struct B3Ui {
    pub buka: bool,
    pub on: bool,
    /// desain ke-i di [`App::b3_desain`]
    des: usize,
    p: Pref,
    kunci: String,
    siap: Option<Siap>,
    /// pengaturan & aturan yang menghasilkan `h`
    hitung: Option<(Pref, String)>,
    kls: KelasUnsur,
    h: Pilihan,
    /// pos 3, ukuran 3, warna 3 per blok
    pub inst: Arc<Vec<f32>>,
    pub versi: u64,
    pesan: Option<Result<String, String>>,
    /// unsur yang kelasnya sedang diatur
    pub edit: Option<String>,
}

fn berkas() -> Option<std::path::PathBuf> {
    std::env::current_exe().ok().map(|p| p.with_file_name("PitStudio_bm3d.json"))
}
impl B3Ui {
    pub fn muat() -> B3Ui {
        let p = berkas().and_then(|f| std::fs::read_to_string(f).ok()).and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
        B3Ui { p, ..Default::default() }
    }
    fn simpan(&self) {
        if let (Some(f), Ok(t)) = (berkas(), serde_json::to_string(&self.p)) {
            let _ = std::fs::write(f, t);
        }
    }
    pub fn kelas_unsur(&self) -> &KelasUnsur {
        &self.kls
    }
    /// skala kotak (celah) dan keburaman untuk GPU
    pub fn gpu(&self, solo: bool) -> [f32; 2] {
        [1.0 - self.p.atur.celah.clamp(0.0, 0.4), if self.on && !solo { self.p.atur.op } else { 0.0 }]
    }
}
pub(super) fn warna32(c: u32) -> Color32 {
    Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, c as u8)
}
pub(super) fn rentang(k: &Kelas) -> String {
    format!("{}{}", k.lo, k.hi.map_or("+".into(), |h| format!("–{h}")))
}
/// isian angka opsional (kosong = tanpa batas); true bila nilainya berubah
fn isian(ui: &mut egui::Ui, id: &str, v: &mut Option<f64>, petunjuk: &str) -> bool {
    let id = ui.scope_id().with(id);
    let mut s: String = ui.data(|d| d.get_temp(id)).unwrap_or_else(|| v.map_or(String::new(), |v| v.to_string()));
    let r = ui.add(egui::TextEdit::singleline(&mut s).desired_width(56.0).hint_text(petunjuk));
    if r.has_focus() || r.lost_focus() {
        ui.data_mut(|d| d.insert_temp(id, s.clone()));
    }
    if !r.lost_focus() {
        return false;
    }
    ui.data_mut(|d| d.remove::<String>(id));
    let s = s.trim().replace(',', ".");
    let b = if s.is_empty() { None } else { s.parse().ok().filter(|v: &f64| v.is_finite()).or(*v) };
    std::mem::replace(v, b) != b
}
pub(super) fn pilih_unsur(ui: &mut egui::Ui, id: &str, v: &mut String, nm: &[String]) -> bool {
    let lama = v.clone();
    egui::ComboBox::from_id_salt(id).width(90.0).selected_text(v.as_str()).show_ui(ui, |ui| {
        for n in nm {
            ui.selectable_value(v, n.clone(), n);
        }
    });
    *v != lama
}
pub(super) fn nama_bawah(a: &str, utama: &str) -> &'static str {
    if a == utama { "Waste" } else { t("di bawah kelas") }
}

/// `ufFltUi`: daftar baris filter unsur; mengembalikan unsur yang kelasnya mau diatur
pub(super) fn baris_saring(ui: &mut egui::Ui, saring: &mut Vec<Saring>, nm: &[String], kls: &KelasUnsur, utama: &str) -> Option<String> {
    let mut edit = None;
    let mut hapus = None;
    for (i, f) in saring.iter_mut().enumerate() {
        ui.push_id(("b3f", i), |ui| {
            ui.horizontal(|ui| {
                if pilih_unsur(ui, "a", &mut f.a, nm) {
                    *f = Saring { a: f.a.clone(), kelas: f.kelas, ..Default::default() };
                }
                if ui.selectable_label(!f.kelas, t("rentang")).clicked() {
                    f.kelas = false;
                }
                if ui.selectable_label(f.kelas, t("kelas")).clicked() {
                    f.kelas = true;
                }
                if ui.small_button("✕").on_hover_text(t("Hapus filter ini")).clicked() {
                    hapus = Some(i);
                }
            });
            if f.kelas {
                ui.horizontal_wrapped(|ui| {
                    let r = kls.get(&f.a).cloned().unwrap_or_default();
                    let l = r.iter().enumerate().map(|(i, k)| (i as i32, format!("{} {}", k.m, rentang(k))));
                    for (c, s) in l.chain([(-1, nama_bawah(&f.a, utama).into())]) {
                        let mut on = !f.tutup.contains(&c);
                        if ui.checkbox(&mut on, s).changed() {
                            if on { f.tutup.remove(&c) } else { f.tutup.insert(c) };
                        }
                    }
                    if ui.small_button(t("atur kelas")).clicked() {
                        edit = Some(f.a.clone());
                    }
                });
            } else {
                ui.horizontal(|ui| {
                    ui.label(t("dari"));
                    isian(ui, "lo", &mut f.lo, "");
                    ui.label(t("sampai"));
                    isian(ui, "hi", &mut f.hi, "");
                });
            }
        });
    }
    if let Some(i) = hapus {
        saring.remove(i);
    }
    ui.horizontal(|ui| {
        if ui.button(t("+ filter unsur")).clicked() {
            saring.push(Saring { a: utama.to_string(), ..Default::default() });
        }
        ui.small(RichText::new(if saring.is_empty() { t("belum ada filter: semua blok tampil") } else { t("semua filter berlaku bersamaan") }).color(redup()));
    });
    edit
}

impl App {
    /// aturan kadar yang dipilih pengguna, selain itu bawaan HTML (au, sg, LG ≥ 0,4, HG ≥ 1)
    pub(super) fn b3_aturan(&self, m: &ps_core::mdl::ModelBlok) -> Aturan {
        if let Some(a) = self.aturan_ui.as_ref().filter(|a| m.num.contains_key(&a.attr)) {
            return a.clone();
        }
        let cari = |n: &[&str]| n.iter().find_map(|n| m.num.keys().find(|x| x.eq_ignore_ascii_case(n))).cloned();
        let k = |nama: &str, lo, hi| KelasGt { nama: nama.into(), lo, hi };
        Aturan {
            attr: cari(&["au", "au_ppm", "grade", "kadar"]).or_else(|| m.num.keys().next().cloned()).unwrap_or_default(),
            sg: cari(&["sg", "density", "den", "bd"]),
            sgc: 2.6,
            proporsional: false,
            kelas: vec![k("LG", 0.4, Some(1.0)), k("HG", 1.0, None)],
            sg_vol: 2.5,
            rinci: Default::default(),
        }
    }
    /// `schDes`: hasil jenis desain aktif, jenis lainnya, desain impor
    pub(super) fn b3_desain(&self) -> Vec<(String, Option<&Arc<ps_core::pit_final::PitFinal>>)> {
        let nm = |s: bool| if s { "Staging".to_string() } else { t("Pit final").into() };
        let mut o = Vec::new();
        for (p, s) in [(&self.pf.hasil, self.staging()), (&self.sg.lain, !self.staging())] {
            if p.is_some() {
                o.push((nm(s), p.as_ref()));
            }
        }
        if let Some(d) = &self.lap_bm.des {
            o.push((d.nama.clone(), None));
        }
        o
    }

    pub(super) fn b3_buka(&mut self) {
        self.b3.buka = true;
        self.b3.on = true;
    }

    /// demo bab N: gradasi satu unsur, blok sampai RL `zhi`
    pub(super) fn b3_gradasi(&mut self, unsur: &str, zhi: Option<f64>) {
        let a = &mut self.b3.p.atur;
        (a.gradasi, a.attr, a.zhi) = (true, unsur.into(), zhi);
    }

    /// naskah video: blok di bawah kelas (waste) disembunyikan
    pub(super) fn b3_hanya_ore(&mut self, unsur: &str) {
        self.b3.p.atur.tutup.entry(unsur.into()).or_default().insert(-1);
    }

    /// ore di bawah topografi juga tampil sebelum ada desain
    pub(super) fn b3_semua(&mut self) {
        (self.b3.on, self.b3.p.atur.dalam) = (true, false);
    }

    /// `b3Run`: siapkan ulang bila model / permukaan berganti, pilih ulang bila pengaturan berubah
    pub(super) fn b3_perbarui(&mut self) {
        if !self.b3.on {
            return;
        }
        self.lapbm_permukaan();
        let mut b = std::mem::take(&mut self.b3);
        let r = self.b3_isi(&mut b);
        if r.is_err() {
            if !b.inst.is_empty() {
                b.inst = Arc::default();
                b.versi += 1;
            }
            (b.siap, b.h, b.hitung) = (None, Pilihan::default(), None);
            b.kunci.clear();
        }
        b.pesan = Some(r);
        self.b3 = b;
    }
    fn b3_isi(&self, b: &mut B3Ui) -> Result<String, String> {
        let l = self.lapisan.iter().find(|l| l.bm.is_some()).ok_or_else(|| t("Muat block model .mdl dulu (File → Impor block model).").to_string())?;
        let m = l.bm.as_ref().expect("bm");
        let daftar = self.b3_desain();
        b.des = b.des.min(daftar.len().saturating_sub(1));
        // sebelum ada desain: semua blok di bawah topografi (melihat ore dulu, baru menggambar lantai pit)
        let tanpa = (t("Topografi").to_string(), None);
        let datar = daftar.is_empty() && !b.p.atur.dalam;
        let (nama, pf) = if datar { &tanpa } else { daftar.get(b.des).ok_or_else(|| t("Belum ada desain: buat pit, staging, atau impor desain dulu.").to_string())? };
        let tp = self.lap_bm.topo.as_ref().ok_or_else(|| t("Muat topografi dulu.").to_string())?;
        let o = self.proyek.pusat();
        let kunci = format!("{}|{}|{}|{nama}|{:?}|{o:?}", self.lap_bm.kunci_pub(), l.nama, m.n, pf.map(Arc::as_ptr));
        if b.kunci != kunci || b.siap.is_none() {
            let topo = Permukaan { raster: &tp.raster, tin: tp.tin.as_ref() };
            let s = match pf {
                Some(p) => {
                    let (g, q) = (&p.surf.g, &p.surf.tin);
                    let r = Raster { x0: g.x0, y0: g.y0, cell: g.cell, nx: g.nx, ny: g.ny, z: g.z.clone() };
                    b3::siapkan(m, topo, Permukaan { raster: &r, tin: ps_core::tin::tinz_tri(&q.x, &q.y, &q.z, &q.t).as_ref() })
                }
                None if datar => {
                    let dasar = (0..m.n).map(|i| m.z[i] - m.sz[i] as f64).fold(f64::MAX, f64::min);
                    let r = Raster { z: tp.raster.z.iter().map(|z| if z.is_finite() { dasar as _ } else { *z }).collect(), ..tp.raster.clone() };
                    b3::siapkan(m, topo, Permukaan { raster: &r, tin: None })
                }
                None => {
                    let d = self.lap_bm.des.as_ref().expect("desain impor");
                    b3::siapkan(m, topo, Permukaan { raster: &d.raster, tin: d.tin.as_ref() })
                }
            };
            b.siap = Some(s.map_err(|_| tr!("Desain \"{}\" tidak memotong topografi.", nama))?);
            b.kunci = kunci;
            b.hitung = None;
        }
        let s = b.siap.as_ref().expect("siap");
        let a = self.b3_aturan(m);
        for k in [&mut b.p.atur.attr, &mut b.p.atur.ka] {
            if !m.num.contains_key(k) {
                *k = a.attr.clone();
            }
        }
        // celah & keburaman tidak mengubah pilihan blok
        let mut p = b.p.clone();
        (p.atur.op, p.atur.celah) = (1.0, 0.0);
        let k = (p, format!("{a:?}"));
        if b.hitung.as_ref() != Some(&k) {
            b.kls = s.m.num.iter().map(|(n, v)| (n.clone(), b.p.kelas.get(n).cloned().unwrap_or_else(|| b3::kelas_otomatis(v)))).collect();
            b.kls.insert(a.attr.clone(), b3::kelas_utama(&a));
            b.h = s.pilih(&b.p.atur, &a, &b.kls);
            let w = b3::warna(s, &b.h, &b.p.atur, &b.kls);
            let mut v = Vec::with_capacity(w.len() * 9);
            for (&i, w) in b.h.blok.iter().zip(&w) {
                let i = i as usize;
                v.extend([(s.m.x[i] - o[0]) as f32, (s.m.y[i] - o[1]) as f32, (s.m.z[i] - o[2]) as f32, s.m.sx[i], s.m.sy[i], s.m.sz[i], w[0], w[1], w[2]]);
            }
            b.inst = Arc::new(v);
            b.versi += 1;
            b.hitung = Some(k);
        }
        Ok(if b.h.blok.is_empty() {
            t("Tidak ada blok yang lolos filter.").into()
        } else {
            let k = if b.p.atur.dalam { t("di dalam desain, pusat blok") } else { t("semua di bawah topografi") };
            tr!("{} blok · {} ({})", angka(b.h.blok.len() as f64, 0), nama, k)
        })
    }

    /// kursor di atas blok = isi blok
    pub(super) fn b3_kursor(&self, resp: &egui::Response, rect: egui::Rect, vp: Mat4) {
        let b = &self.b3;
        let (Some(s), Some(m)) = (b.siap.as_ref().filter(|_| b.on && !self.lx.solo && !b.h.blok.is_empty()), resp.hover_pos()) else { return };
        if resp.dragged() || resp.ctx.input(|i| i.pointer.any_down()) || self.dig.aktif.is_some() {
            return;
        }
        let inv = vp.inverse();
        let q = |z| inv.project_point3(Vec3::new((m.x - rect.left()) / rect.width() * 2.0 - 1.0, 1.0 - (m.y - rect.top()) / rect.height() * 2.0, z));
        let (a, d) = (q(0.0), (q(1.0) - q(0.0)).normalize());
        let Some((i, _)) = b3::kena(s, &b.h, &self.proyek.pusat(), a.to_array(), d.to_array(), b.p.atur.celah) else { return };
        let i = i as usize;
        let ka = &b.p.atur.ka;
        let c = b3::kelas_dari(&b.kls[ka], s.m.num[ka][i] as f64);
        let k = if c < 0 { nama_bawah(ka, &self.b3_utama()) } else { b.kls[ka][c as usize].m.as_str() };
        resp.clone().on_hover_ui_at_pointer(|ui| {
            ui.label(format!("{} E {} · N {} · RL {}", t("Blok"), angka(s.m.x[i], 1), angka(s.m.y[i], 1), angka(s.m.z[i], 1)));
            ui.small(format!("{}×{}×{} m · {ka}: {k}", s.m.sx[i], s.m.sy[i], s.m.sz[i]));
            for (n, v) in s.m.num.iter().take(8) {
                let v = v[i] as f64;
                ui.small(format!("{n}: {}", if v.is_nan() { "—".into() } else { angka(v, if v.abs() >= 100.0 { 1 } else { 3 }) }));
            }
        });
    }
    /// unsur utama (kelas Laporan G×T) untuk blok tambang
    pub(super) fn un_utama(&self) -> String {
        self.lapisan.iter().find_map(|l| l.bm.as_ref()).map_or(String::new(), |m| self.b3_aturan(m).attr)
    }
    /// kelas unsur untuk warna & filter blok tambang: yang belum ada dibuat (utama = aturan kadar, lain = tersimpan / kuantil)
    pub(super) fn b3_siapkan_kelas(&mut self, nm: &[String]) {
        let Some(m) = self.lapisan.iter().find_map(|l| l.bm.as_ref()) else { return };
        let a = self.b3_aturan(m);
        let baru: Vec<(String, Vec<Kelas>)> = (nm.iter())
            .filter(|n| **n == a.attr || !self.b3.kls.contains_key(*n))
            .filter_map(|n| Some((n.clone(), if *n == a.attr { b3::kelas_utama(&a) } else { self.b3.p.kelas.get(n).cloned().unwrap_or_else(|| b3::kelas_otomatis(m.num.get(n).unwrap_or(&Default::default()))) })))
            .collect();
        self.b3.kls.extend(baru);
    }

    fn b3_utama(&self) -> String {
        self.b3.siap.as_ref().map_or(String::new(), |s| self.b3_aturan(&s.m).attr)
    }

    /// bagian Block model di Legenda (`b3LegHtml`)
    pub(super) fn b3_legenda(&self, ui: &mut egui::Ui) {
        let b = &self.b3;
        if !b.on || b.h.blok.is_empty() {
            return;
        }
        let (o, utama) = (&b.p.atur, self.b3_utama());
        ui.small(RichText::new(tr!("Block model 3D · {} blok", angka(b.h.blok.len() as f64, 0))).strong());
        let sw = |ui: &mut egui::Ui, c: u32, s: String| {
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(Vec2::new(18.0, 11.0), egui::Sense::hover());
                ui.painter().rect_filled(r, 1.0, warna32(c));
                ui.small(s);
            });
        };
        if o.gradasi {
            let l = b3::batas(o, &b.h);
            ui.horizontal(|ui| {
                ui.small(format!("{} {}", o.attr, angka(l[0], 2)));
                pita(ui, o.skema, 80.0);
                ui.small(angka(l[1], 2));
            });
        } else {
            let tutup = |c: i32| o.tutup.get(&o.ka).is_some_and(|t| t.contains(&c));
            for (_, k) in b.kls[&o.ka].iter().enumerate().filter(|(i, _)| !tutup(*i as i32)) {
                sw(ui, k.c, format!("{} · {} {}", k.m, o.ka, rentang(k)));
            }
            if !tutup(-1) {
                sw(ui, b3::WASTE, if o.ka == utama { "Waste".into() } else { format!("{} {}", o.ka, t("di bawah kelas")) });
            }
        }
        let mut f: Vec<String> = Vec::new();
        for q in &o.saring {
            if q.kelas && !q.tutup.is_empty() {
                let Some(r) = b.kls.get(&q.a) else { continue };
                let on = r.iter().enumerate().filter(|(i, _)| !q.tutup.contains(&(*i as i32))).map(|(_, k)| k.m.as_str());
                f.push(format!("{}: {}", q.a, on.chain((!q.tutup.contains(&-1)).then(|| nama_bawah(&q.a, &utama))).collect::<Vec<_>>().join(", ")));
            } else if let (false, Some(s)) = (q.kelas, batas_teks(q.lo, q.hi)) {
                f.push(format!("{} {s}", q.a));
            }
        }
        f.extend(batas_teks(o.zlo, o.zhi).map(|s| format!("RL {s}")));
        if !f.is_empty() {
            ui.small(RichText::new(format!("Filter: {}", f.join(" · "))).color(Color32::from_rgb(0xd9, 0x7a, 0x1a)));
        }
    }

    pub(super) fn jendela_bm3d(&mut self, ctx: &egui::Context) {
        if !self.b3.buka {
            // *atur kelas* dari blok tambang
            if self.b3.edit.is_some() {
                let utama = self.un_utama();
                let mut b = std::mem::take(&mut self.b3);
                let lama = b.p.clone();
                self.b3_kelas(ctx, &mut b, &utama);
                if b.p != lama {
                    b.simpan();
                }
                self.b3 = b;
            }
            return;
        }
        let desain: Vec<String> = self.b3_desain().into_iter().map(|d| d.0).collect();
        let utama = self.b3_utama();
        let mut b = std::mem::take(&mut self.b3);
        let lama = b.p.clone();
        let mut buka = true;
        let pos = if self.rect_3d == egui::Rect::NOTHING { egui::pos2(300.0, 100.0) } else { self.rect_3d.min + Vec2::new(10.0, 40.0) };
        egui::Window::new(t("Block model 3D")).id(egui::Id::unique("bm3d")).open(&mut buka).default_width(350.0).default_pos(pos).show(ctx, |ui| {
            ui.checkbox(&mut b.on, tebal(t("Tampilkan block model di 3D")));
            ui.horizontal(|ui| {
                ui.label(t("Desain"));
                let s = desain.get(b.des).map_or(t("— belum ada —"), |s| s.as_str());
                egui::ComboBox::from_id_salt("b3ds").width(200.0).selected_text(s).show_ui(ui, |ui| {
                    for (i, d) in desain.iter().enumerate() {
                        ui.selectable_value(&mut b.des, i, d);
                    }
                });
            });
            ui.horizontal(|ui| {
                ui.radio_value(&mut b.p.atur.dalam, true, t("di dalam desain"));
                ui.radio_value(&mut b.p.atur.dalam, false, t("semua di bawah topografi"));
            });
            if let Some(s) = b.siap.as_ref() {
                let nm: Vec<String> = s.m.num.keys().cloned().collect();
                let o = &mut b.p.atur;
                egui::CollapsingHeader::new(t("Warna")).default_open(true).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.radio_value(&mut o.gradasi, false, t("kelas G×T"));
                        ui.radio_value(&mut o.gradasi, true, t("gradasi atribut"));
                    });
                    if o.gradasi {
                        ui.horizontal(|ui| {
                            ui.label(t("Atribut"));
                            if pilih_unsur(ui, "b3at", &mut o.attr, &nm) {
                                (o.lo, o.hi) = (None, None);
                            }
                            ui.label(t("Skema"));
                            egui::ComboBox::from_id_salt("b3rp").width(80.0).selected_text(o.skema.nama()).show_ui(ui, |ui| {
                                for k in Skema::SEMUA {
                                    ui.selectable_value(&mut o.skema, k, k.nama());
                                }
                            });
                        });
                        pita(ui, o.skema, ui.available_width().min(320.0));
                        let l = b.h.v.unwrap_or([0.0, 1.0]).map(|v| angka(v, 2));
                        ui.horizontal(|ui| {
                            ui.label(t("bawah"));
                            isian(ui, "b3lo", &mut o.lo, &l[0]);
                            ui.label(t("atas"));
                            isian(ui, "b3hi", &mut o.hi, &l[1]);
                        });
                    } else {
                        ui.horizontal(|ui| {
                            ui.label(t("Kelas unsur"));
                            pilih_unsur(ui, "b3ka", &mut o.ka, &nm);
                            if ui.small_button(t("atur kelas")).clicked() {
                                b.edit = Some(o.ka.clone());
                            }
                        });
                        let r = b.kls.get(&o.ka).cloned().unwrap_or_default();
                        let tutup = o.tutup.entry(o.ka.clone()).or_default();
                        let n = r.len();
                        let bawah = Kelas { m: nama_bawah(&o.ka, &utama).into(), lo: f64::NAN, hi: None, c: b3::WASTE };
                        for (i, k) in r.iter().chain([&bawah]).enumerate() {
                            let c = if i == n { -1 } else { i as i32 };
                            ui.horizontal(|ui| {
                                let mut on = !tutup.contains(&c);
                                if ui.checkbox(&mut on, "").on_hover_text(t("Tampilkan / sembunyikan kelas ini")).changed() {
                                    if on { tutup.remove(&c) } else { tutup.insert(c) };
                                }
                                let (q, _) = ui.allocate_exact_size(Vec2::splat(12.0), egui::Sense::hover());
                                ui.painter().rect_filled(q, 2.0, warna32(k.c));
                                ui.label(if i == n { k.m.clone() } else { format!("{} · {} {}", k.m, o.ka, rentang(k)) });
                                if let (Some(j), Some(q)) = (b.h.n.get(i), b.h.ton.get(i)) {
                                    ui.small(RichText::new(tr!("{} blok · {} t", angka(*j as f64, 0), angka(*q, 0))).color(redup()));
                                }
                            });
                        }
                        o.tutup.retain(|_, t| !t.is_empty());
                    }
                    ui.horizontal(|ui| {
                        ui.spacing_mut().slider_width = 80.0;
                        ui.label(t("Transparansi"));
                        ui.add(egui::Slider::new(&mut o.op, 0.2..=1.0).step_by(0.05).show_value(false));
                        ui.label(t("Celah"));
                        ui.add(egui::Slider::new(&mut o.celah, 0.0..=0.3).step_by(0.02).show_value(false));
                    });
                });
                egui::CollapsingHeader::new(t("Filter")).default_open(!o.saring.is_empty() || o.zlo.is_some() || o.zhi.is_some()).show(ui, |ui| {
                    if let Some(a) = baris_saring(ui, &mut o.saring, &nm, &b.kls, &utama) {
                        b.edit = Some(a);
                    }
                    let z = b.h.z.map(|z| z.map(|v| angka(v, 1))).unwrap_or_default();
                    ui.horizontal(|ui| {
                        ui.label(t("RL dari"));
                        isian(ui, "zlo", &mut o.zlo, &z[0]);
                        ui.label(t("sampai"));
                        isian(ui, "zhi", &mut o.zhi, &z[1]);
                    });
                    if ui.button(t("Hapus filter")).clicked() {
                        (o.zlo, o.zhi) = (None, None);
                        o.saring.clear();
                        o.tutup.clear();
                    }
                });
            }
            match &b.pesan {
                Some(Ok(s)) if b.on => drop(ui.small(s.as_str())),
                Some(Err(e)) => drop(ui.colored_label(BURUK, e.as_str())),
                _ => {}
            }
        });
        b.buka = buka;
        self.b3_kelas(ctx, &mut b, &utama);
        if b.p != lama {
            b.simpan();
        }
        self.b3 = b;
    }

    /// `ufKlsDlg`: kelas kadar satu unsur
    fn b3_kelas(&mut self, ctx: &egui::Context, b: &mut B3Ui, utama: &str) {
        let Some(a) = b.edit.clone() else { return };
        let mut buka = true;
        egui::Window::new(format!("{} — {a}", t("Kelas kadar"))).id(egui::Id::unique("b3kls")).open(&mut buka).resizable(false).collapsible(false).show(ctx, |ui| {
            if a == utama {
                ui.label(t("Kelas unsur utama mengikuti kelas laporan block model (Properti block model)."));
                return;
            }
            ui.small(RichText::new(t("Batas bawah ≤ nilai < batas atas. Batas atas kosong = tanpa batas.")).color(redup()));
            let awal = b.kls.get(&a).cloned().unwrap_or_default();
            let (mut r, mut hapus) = (awal.clone(), None);
            egui::Grid::new("b3klsg").num_columns(5).show(ui, |ui| {
                for (i, k) in r.iter_mut().enumerate() {
                    ui.push_id(i, |ui| ui.add(egui::TextEdit::singleline(&mut k.m).desired_width(80.0)));
                    let mut lo = Some(k.lo);
                    ui.push_id(i, |ui| isian(ui, "lo", &mut lo, ""));
                    k.lo = lo.unwrap_or(k.lo);
                    ui.push_id(i, |ui| isian(ui, "hi", &mut k.hi, "∞"));
                    let mut c = [(k.c >> 16) as u8, (k.c >> 8) as u8, k.c as u8];
                    ui.color_edit_button_srgb(&mut c);
                    k.c = u32::from_be_bytes([0, c[0], c[1], c[2]]);
                    if ui.small_button("✕").clicked() {
                        hapus = Some(i);
                    }
                    ui.end_row();
                }
            });
            if let Some(i) = hapus {
                r.remove(i);
            }
            ui.horizontal(|ui| {
                if ui.button(t("+ kelas")).clicked() {
                    let lo = r.last().map_or(0.0, |l| l.hi.unwrap_or(if l.lo != 0.0 { l.lo * 2.0 } else { 1.0 }));
                    if let Some(l) = r.last_mut() {
                        l.hi = Some(lo);
                    }
                    r.push(Kelas { m: format!("K{}", r.len() + 1), lo, hi: None, c: 0x7048e8 });
                }
                if ui.button(t("Otomatis (kuantil)")).on_hover_text(t("Ganti dengan kelas kuantil P50 / P75 / P90 dari blok yang dimuat")).clicked() {
                    b.p.kelas.remove(&a);
                    b.kls.remove(&a);
                    b.hitung = None;
                    self.kotor = true;
                    r = awal.clone();
                }
            });
            if r != awal {
                b.kls.insert(a.clone(), r.clone());
                self.kotor = true;
                b.p.kelas.insert(a.clone(), r);
            }
        });
        if !buka {
            b.edit = None;
        }
    }
}
fn batas_teks(lo: Option<f64>, hi: Option<f64>) -> Option<String> {
    match (lo, hi) {
        (Some(a), Some(b)) => Some(format!("{a}–{b}")),
        (Some(a), None) => Some(format!("≥ {a}")),
        (None, Some(b)) => Some(format!("≤ {b}")),
        _ => None,
    }
}
/// pita gradasi skema
pub(super) fn pita(ui: &mut egui::Ui, s: Skema, w: f32) {
    let (r, _) = ui.allocate_exact_size(Vec2::new(w, 9.0), egui::Sense::hover());
    let n = 40;
    for i in 0..n {
        let c = s.warna((i as f64 + 0.5) / n as f64).map(|v| (v * 255.0) as u8);
        let q = egui::Rect::from_min_size(r.min + Vec2::new(w * i as f32 / n as f32, 0.0), Vec2::new(w / n as f32 + 0.5, 9.0));
        ui.painter().rect_filled(q, 0.0, Color32::from_rgb(c[0], c[1], c[2]));
    }
}
