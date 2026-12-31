//! Studio Implisit mode Stratified / Laterit (HTML `slPanelL`, `slPanelR`, `slBangun`, `slEkspor`, kontak di penampang).
use crate::ui_implisit::c32;
use crate::{App, Kunci};
use eframe::egui::{self, Color32, Pos2, RichText, Stroke};
use oreworks::fmt_id;
use oreworks::model::{ImTanda, Wireframe};
use oreworks::penampang::Sayatan;
use oreworks::strata::{self as sl, BidangSl, HasilSl, Strata};
use std::sync::Arc;

/// keadaan mode strata di jendela Studio Implisit
#[derive(Default)]
pub struct StateSl {
    pub data: Strata,
    pub r: Option<HasilSl>,
    pub msg: String,
    pub jadwal: Option<f64>,
    pub lj: bool,
}

fn hex(c: Color32) -> String {
    format!("#{:02x}{:02x}{:02x}", c.r(), c.g(), c.b())
}

impl App {
    /// muat blok `strata` (`msRestore`); dibangun ulang bila tersimpan dalam keadaan dibangun
    pub(crate) fn sl_muat(&mut self) {
        let j = self.ms.data.lain.get("strata").cloned();
        self.im.sl = StateSl::default();
        let Some(j) = j.filter(|j| j.is_object()) else { return };
        self.im.sl.data = Strata::dari(&j);
        // wireframe lapisan lama (dari simpanan) dikenali dari namanya lalu diganti hasil bangun ulang
        if let Some(p) = self.proj.as_mut() {
            let p = Arc::make_mut(p);
            let l = &self.im.sl.data.l;
            for w in p.wireframe.iter_mut().filter(|w| !w.dihapus && w.ms.is_none() && w.im.is_none()) {
                if let Some(i) = l.iter().position(|x| w.nm == format!("Lapisan {}", x.nm)) {
                    w.im = Some(ImTanda::Lapis(i));
                } else if l.iter().any(|x| w.nm == format!("Atap {}", x.nm)) {
                    w.im = Some(ImTanda::Atap);
                }
            }
        }
        if self.im.sl.data.dibangun {
            self.sl_bangun(true);
        }
    }

    /// blok `strata` untuk disimpan
    pub(crate) fn sl_json(&self) -> Option<serde_json::Value> {
        self.im.sl.data.json(self.im.sl.r.is_some())
    }

    fn sl_hapus_wi(&mut self) {
        let Some(p) = self.proj.as_mut() else { return };
        let p = Arc::make_mut(p);
        for (i, w) in p.wireframe.iter_mut().enumerate() {
            if !w.dihapus && matches!(w.im, Some(ImTanda::Lapis(_) | ImTanda::Atap)) {
                w.dihapus = true;
                w.on = false;
                self.on.insert(Kunci::Wireframe(i), false);
                self.item.remove(&Kunci::Wireframe(i));
            }
        }
    }

    fn sl_pasang(&mut self, t: ImTanda, nm: String, col: &str, op: f64, on: bool, v: Vec<f64>, tt: Vec<u32>) {
        let warna = oreworks::lapangan::hex_rgb(col).unwrap_or([0xc2, 0x41, 0x0c]);
        let Some(p) = self.proj.as_mut() else { return };
        let p = Arc::make_mut(p);
        p.wireframe.push(Wireframe { nm, on, warna, opasitas: op as f32, v, t: tt, dom: None, use_dom: Some(false), dihapus: false, ganti: 0, ms: None, im: Some(t) });
        let i = p.wireframe.len() - 1;
        self.on.insert(Kunci::Wireframe(i), on);
    }

    fn sl_bidang(&self) -> Vec<sl::Sesar> {
        let l = self.str_list();
        let bd: Vec<BidangSl> = l
            .iter()
            .map(|s| BidangSl { id: s.id, nm: &s.nm, e: s.e, n: s.n, z: s.z, strike: s.strike, dip: s.dip, mesh: s.mesh.as_ref().map(|(v, t)| (v.as_slice(), t.as_slice())) })
            .collect();
        sl::sesar(&bd, &self.im.sl.data.o.fs)
    }

    /// `slBangun`
    pub(crate) fn sl_bangun(&mut self, diam: bool) {
        self.im.sl.msg.clear();
        let f = self.sl_bidang();
        let t0 = std::time::Instant::now();
        let s = self.im.sl.data.clone();
        let r = self.im_dgn(|cx| sl::bangun(&s, cx, &f)).unwrap_or_else(|| Err("project belum dibuka".into()));
        self.sl_hapus_wi();
        match r {
            Err(e) => {
                self.im.sl.r = None;
                self.im.sl.msg = e.clone();
                if !diam {
                    self.pesan = format!("Stratified: {e}");
                }
            }
            Ok(r) => {
                self.im.sl.msg = r.msg.clone();
                let op = self.im.sl.data.op;
                for (l, m) in r.solid.iter().enumerate() {
                    let ly = &self.im.sl.data.l[l];
                    if !m.1.is_empty() {
                        let (nm, col, vis) = (format!("Lapisan {}", ly.nm), ly.col.clone(), ly.vis);
                        self.sl_pasang(ImTanda::Lapis(l), nm, &col, op, vis, m.0.clone(), m.1.clone());
                    }
                }
                if let Some(m) = &r.dasar {
                    let ly = &self.im.sl.data.l[r.nt];
                    if !m.1.is_empty() {
                        let (nm, col, vis) = (format!("Atap {}", ly.nm), ly.col.clone(), ly.vis);
                        self.sl_pasang(ImTanda::Atap, nm, &col, (op + 0.15).min(0.85), vis, m.0.clone(), m.1.clone());
                    }
                }
                if !diam {
                    let atap = if r.has_b { format!(" + atap {}", self.im.sl.data.l[r.nt].nm) } else { String::new() };
                    self.pesan = format!("Lapisan dibangun: {} solid{atap} ({} s).", r.nt, fmt_id(t0.elapsed().as_secs_f64(), 1));
                }
                self.im.sl.r = Some(r);
            }
        }
        self.an.pt.c = None;
    }

    /// `slKotor`: bangun ulang 350 ms sesudah perubahan bila sudah pernah dibangun
    fn sl_kotor(&mut self) {
        self.kotor = true;
        if self.im.sl.r.is_some() {
            self.im.sl.jadwal = Some(-1.0);
        }
    }

    pub(crate) fn sl_jadwal(&mut self, ctx: &egui::Context) {
        let kini = ctx.input(|i| i.time);
        if let Some(t) = self.im.sl.jadwal {
            if t < 0.0 {
                self.im.sl.jadwal = Some(kini + 0.35);
            } else if kini >= t {
                self.im.sl.jadwal = None;
                self.sl_bangun(true);
            }
            ctx.request_repaint_after(std::time::Duration::from_millis(60));
        }
    }

    /// `slBuka`: preset otomatis dari kode log bila belum ada lapisan
    pub(crate) fn sl_buka(&mut self) {
        self.im.strata = true;
        self.im.mode = None;
        self.sl_kol();
        if self.im.sl.data.l.is_empty() && !self.im.sl.data.kol.is_empty() {
            let kol = self.im.sl.data.kol.clone();
            let all: Vec<String> = self.im_dgn(|cx| cx.kode_di(&kol).into_iter().map(|x| x.0).collect()).unwrap_or_default();
            let re = |p: &str| regex::Regex::new(p).unwrap();
            if all.iter().any(|c| re("(?i)LIM|SAP").is_match(c)) {
                self.sl_preset("lat");
            } else if all.iter().any(|c| re("(?i)BX|BAUX").is_match(c)) {
                self.sl_preset("bx");
            }
        }
    }

    fn sl_kol(&mut self) {
        let kol = self.im_kolom_geo_pub();
        let s = &mut self.im.sl.data;
        if s.kol.is_empty() || !kol.contains(&s.kol) {
            let re = regex::Regex::new("(?i)^(zona|zone|lith|lito|litologi|horizon|layer|lapisan|weath|profil)").unwrap();
            s.kol = kol.iter().find(|c| re.is_match(c)).or(kol.first()).cloned().unwrap_or_default();
        }
    }

    fn sl_preset(&mut self, k: &str) {
        let els = self.im_kolom_as_pub();
        let mut s = std::mem::take(&mut self.im.sl.data);
        self.im_dgn(|cx| s.preset(k, cx, &els));
        self.im.sl.data = s;
        self.sl_kotor();
    }

    // ------------------------------------------------------------------ panel

    pub(crate) fn sl_kiri(&mut self, ui: &mut egui::Ui) {
        self.sl_kol();
        let kol = self.im_kolom_geo_pub();
        let skol = self.im.sl.data.kol.clone();
        let kd: Vec<(String, usize)> = if skol.is_empty() { Vec::new() } else { self.im_dgn(|cx| cx.kode_di(&skol)).unwrap_or_default() };
        ui.label(RichText::new("Profil").strong());
        egui::Grid::new("sl-prof").num_columns(2).show(ui, |ui| {
            ui.label("Kolom log");
            let mut k = skol.clone();
            egui::ComboBox::from_id_salt("sl-kol").selected_text(&k).width(170.0).show_ui(ui, |ui| {
                for c in &kol {
                    ui.selectable_value(&mut k, c.clone(), c);
                }
            });
            if k != skol {
                self.im.sl.data.kol = k;
                for l in &mut self.im.sl.data.l {
                    l.codes.clear();
                }
                self.sl_kotor();
            }
            ui.end_row();
            ui.label("Preset");
            let mut pr = String::new();
            egui::ComboBox::from_id_salt("sl-pre").selected_text("pilih…").width(170.0).show_ui(ui, |ui| {
                for p in sl::PRESET.iter() {
                    ui.selectable_value(&mut pr, p.0.to_string(), p.1);
                }
            });
            if !pr.is_empty() {
                self.sl_preset(&pr);
            }
            ui.end_row();
        });
        ui.add_space(4.0);
        ui.label(RichText::new("Lapisan (atas → bawah)").strong());
        let n = self.im.sl.data.l.len();
        if n == 0 {
            ui.small("Pilih preset atau tambah lapisan.");
        }
        let (mut naik, mut hapus, mut ubah, mut segar_wi) = (None::<(usize, i32)>, None::<usize>, false, false);
        for i in 0..n {
            let l = &mut self.im.sl.data.l[i];
            egui::Frame::group(ui.style()).inner_margin(4.0).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    let mut c = c32(&l.col);
                    if ui.color_edit_button_srgba(&mut c).changed() {
                        l.col = hex(c);
                        ubah = true;
                    }
                    let mut nm = l.nm.clone();
                    let r = ui.add(egui::TextEdit::singleline(&mut nm).desired_width(150.0));
                    if r.changed() {
                        l.nm = nm;
                    }
                    if r.lost_focus() {
                        if l.nm.trim().is_empty() {
                            l.nm = format!("Lapisan {}", i + 1);
                        }
                        ubah = true;
                    }
                    if ui.checkbox(&mut l.vis, "").on_hover_text("Tampilkan").changed() {
                        segar_wi = true;
                    }
                    if ui.small_button("▲").on_hover_text("Naik").clicked() {
                        naik = Some((i, -1));
                    }
                    if ui.small_button("▼").on_hover_text("Turun").clicked() {
                        naik = Some((i, 1));
                    }
                    if ui.small_button(RichText::new("×").color(crate::tema::jelas(Color32::from_rgb(0xc6, 0x28, 0x28)))).on_hover_text("Hapus").clicked() {
                        hapus = Some(i);
                    }
                });
                ui.horizontal(|ui| {
                    ui.label("ρ");
                    ui.add(egui::DragValue::new(&mut l.dens).speed(0.01).max_decimals(3)).on_hover_text("Densitas basah (t/m³)");
                    ui.label("air %");
                    ui.add(egui::DragValue::new(&mut l.moist).speed(0.1).max_decimals(2)).on_hover_text("Kadar air (%)");
                    let k = if l.codes.is_empty() { "tanpa kode".to_string() } else { l.codes.join(", ") };
                    ui.label(RichText::new(k).small().color(crate::tema::jelas(Color32::from_rgb(0x5c, 0x66, 0x72))));
                });
            });
        }
        if let Some((i, d)) = naik {
            let j = i as i32 + d;
            if j >= 0 && (j as usize) < n {
                let x = self.im.sl.data.l.remove(i);
                self.im.sl.data.l.insert(j as usize, x);
                ubah = true;
            }
        }
        if let Some(i) = hapus {
            self.im.sl.data.l.remove(i);
            ubah = true;
        }
        if segar_wi {
            self.sl_vis();
        }
        if ui.button("+ Lapisan").clicked() {
            let n = self.im.sl.data.l.len();
            let x = self.im.sl.data.baru(n);
            self.im.sl.data.l.push(x);
            self.kotor = true;
        }
        if !kd.is_empty() {
            egui::CollapsingHeader::new("Kode → lapisan").default_open(true).show(ui, |ui| {
                egui::Grid::new("sl-kode").striped(true).num_columns(3).show(ui, |ui| {
                    ui.strong("Kode");
                    ui.strong("n");
                    ui.strong("Lapisan");
                    ui.end_row();
                    for (c, cn) in kd.iter().take(40) {
                        ui.label(c);
                        ui.label(cn.to_string());
                        let cur = self.im.sl.data.l.iter().position(|l| l.codes.contains(c));
                        let mut v = cur;
                        let tx = v.map(|i| self.im.sl.data.l[i].nm.clone()).unwrap_or("—".into());
                        egui::ComboBox::from_id_salt(("sl-kd", c)).selected_text(tx).width(150.0).show_ui(ui, |ui| {
                            ui.selectable_value(&mut v, None, "—");
                            for (i, l) in self.im.sl.data.l.iter().enumerate() {
                                ui.selectable_value(&mut v, Some(i), &l.nm);
                            }
                        });
                        if v != cur {
                            for l in &mut self.im.sl.data.l {
                                l.codes.retain(|x| x != c);
                            }
                            if let Some(i) = v {
                                self.im.sl.data.l[i].codes.push(c.clone());
                            }
                            ubah = true;
                        }
                        ui.end_row();
                    }
                });
            });
        }
        if ubah {
            self.sl_kotor();
        }
    }

    /// centang tampil lapisan → wireframe
    fn sl_vis(&mut self) {
        let nt = self.im.sl.r.as_ref().map(|r| r.nt);
        let vis: Vec<bool> = self.im.sl.data.l.iter().map(|l| l.vis).collect();
        let Some(p) = &self.proj else { return };
        let mut set = Vec::new();
        for (i, w) in p.wireframe.iter().enumerate() {
            match w.im {
                Some(ImTanda::Lapis(l)) if !w.dihapus => set.push((i, vis.get(l).copied().unwrap_or(true))),
                Some(ImTanda::Atap) if !w.dihapus => set.push((i, nt.and_then(|n| vis.get(n).copied()).unwrap_or(true))),
                _ => {}
            }
        }
        for (i, on) in set {
            self.on.insert(Kunci::Wireframe(i), on);
        }
        self.kotor = true;
    }

    pub(crate) fn sl_kanan(&mut self, ui: &mut egui::Ui) {
        let mut ubah = false;
        ui.horizontal(|ui| {
            ui.label(RichText::new("Permukaan & solid").strong());
            if ui.button("▶ Bangun").clicked() {
                self.sl_bangun(false);
            }
        });
        {
            let o = &mut self.im.sl.data.o;
            egui::Grid::new("sl-o").num_columns(4).show(ui, |ui| {
                ui.label("Sel grid (m)").on_hover_text("Ukuran sel grid permukaan");
                ubah |= ui.add(egui::DragValue::new(&mut o.cell).speed(0.5).range(0.5..=1000.0)).changed();
                ui.label("Ekstrapolasi maks (m)").on_hover_text("Permukaan tidak diperpanjang lebih jauh dari ini dari bor terdekat");
                ubah |= ui.add(egui::DragValue::new(&mut o.ext).speed(1.0).range(0.0..=10000.0)).changed();
                ui.end_row();
                ui.label("Atap");
                let t0 = o.top.clone();
                egui::ComboBox::from_id_salt("sl-top").selected_text(if o.top == "kontak" { "Elevasi kontak" } else { "Topografi bila ada" }).show_ui(ui, |ui| {
                    ui.selectable_value(&mut o.top, "auto".to_string(), "Topografi bila ada");
                    ui.selectable_value(&mut o.top, "kontak".to_string(), "Elevasi kontak");
                });
                ubah |= t0 != o.top;
                ui.label("Lantai dari").on_hover_text("Ketebalan: lantai = atap − tebal (isopach). Elevasi: lantai dari elevasi kontak (urutan dipaksa)");
                let s0 = o.sm.clone();
                egui::ComboBox::from_id_salt("sl-sm").selected_text(if o.sm == "elev" { "Elevasi kontak" } else { "Ketebalan" }).show_ui(ui, |ui| {
                    ui.selectable_value(&mut o.sm, "tebal".to_string(), "Ketebalan");
                    ui.selectable_value(&mut o.sm, "elev".to_string(), "Elevasi kontak");
                });
                ubah |= s0 != o.sm;
                ui.end_row();
            });
            ubah |= ui.checkbox(&mut o.base, "Lapisan terakhir = batuan dasar").on_hover_text("Lapisan terakhir hanya permukaan atap (tanpa solid / volume)").changed();
        }
        let fs: Vec<(u64, String)> = self.str_list().iter().map(|s| (s.id, if s.nm.is_empty() { format!("Bidang {}", s.id) } else { s.nm.clone() })).collect();
        let r = egui::CollapsingHeader::new("Lanjutan").default_open(self.im.sl.lj).show(ui, |ui| {
            let o = &mut self.im.sl.data.o;
            ui.horizontal(|ui| {
                ui.label("IDW pangkat");
                ubah |= ui.add(egui::DragValue::new(&mut o.p).speed(0.1).range(0.5..=10.0)).changed();
                ui.label("Tetangga maks");
                ubah |= ui.add(egui::DragValue::new(&mut o.nmax).speed(1.0).range(1.0..=100.0)).changed();
            });
            ui.small("Sesar (batas keras)");
            if fs.is_empty() {
                ui.small(RichText::new("Belum ada bidang struktur.").color(Color32::GRAY));
            }
            for (id, nm) in &fs {
                let mut on = o.fs.contains(id);
                if ui.checkbox(&mut on, nm).changed() {
                    o.fs.retain(|x| x != id);
                    if on {
                        o.fs.push(*id);
                    }
                    ubah = true;
                }
            }
        });
        self.im.sl.lj = r.openness > 0.5;
        if !self.im.sl.msg.is_empty() {
            ui.colored_label(Color32::from_rgb(0xb2, 0x6a, 0x00), &self.im.sl.msg);
        }
        if let Some(r) = &self.im.sl.r {
            let s = &self.im.sl.data;
            ui.add_space(4.0);
            ui.label(RichText::new("Laporan per lapisan").strong());
            let f = |x: f64, d: usize| fmt_id(x, d);
            egui::ScrollArea::horizontal().id_salt("sl-lap").show(ui, |ui| {
                egui::Grid::new("sl-lap-g").striped(true).show(ui, |ui| {
                    for h in ["Lapisan", "Tebal", "m³", "DMT"] {
                        ui.strong(h);
                    }
                    for e in &s.els {
                        ui.strong(e);
                    }
                    ui.end_row();
                    let (mut tv, mut tw, mut td) = (0.0, 0.0, 0.0);
                    for (k, l) in s.l.iter().enumerate() {
                        let v = (k < r.nt).then(|| r.vol[k]);
                        let wm = v.map(|v| v * l.dens);
                        let dm = wm.map(|w| w * (1.0 - l.moist / 100.0));
                        if let (Some(v), Some(w), Some(d)) = (v, wm, dm) {
                            tv += v;
                            tw += w;
                            td += d;
                        }
                        ui.label(RichText::new(&l.nm).strong().color(c32(&l.col)));
                        ui.label(r.st.get(k).map(|x| f(x.tav, 1)).unwrap_or("–".into()));
                        ui.label(v.map(|v| f(v, 0)).unwrap_or("dasar".into()));
                        ui.label(dm.map(|d| f(d, 0)).unwrap_or_default()).on_hover_text(format!("WMT {} t", wm.map(|w| f(w, 0)).unwrap_or("-".into())));
                        for i in 0..s.els.len() {
                            ui.label(r.kadar.get(k).and_then(|x| x.get(i)).filter(|x| x.is_finite()).map(|x| f(*x, 2)).unwrap_or("–".into()));
                        }
                        ui.end_row();
                    }
                    ui.strong("Jumlah");
                    ui.label("");
                    ui.strong(f(tv, 0));
                    ui.strong(f(td, 0)).on_hover_text(format!("WMT {} t", f(tw, 0)));
                    ui.end_row();
                });
            });
            ui.small(format!("{} bor · sel {} m{}{}", r.h.len(), f(r.cell, 1), if r.topo { " · atap dari topografi" } else { "" }, if r.nf > 0 { format!(" · {} sesar", r.nf) } else { String::new() }))
                .on_hover_text("Kadar = rata-rata komposit tertimbang panjang dari bor yang menembus lapisan");
        }
        let els = self.im_kolom_as_pub();
        let mut kadar_ulang = false;
        egui::CollapsingHeader::new("Unsur di laporan").show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                for x in &els {
                    let mut on = self.im.sl.data.els.contains(x);
                    if ui.checkbox(&mut on, x).changed() {
                        self.im.sl.data.els.retain(|y| y != x);
                        if on {
                            self.im.sl.data.els.push(x.clone());
                        }
                        kadar_ulang = true;
                    }
                }
            });
        });
        if kadar_ulang {
            self.kotor = true;
            if let Some(mut r) = self.im.sl.r.take() {
                let s = self.im.sl.data.clone();
                r.kadar = self.im_dgn(|cx| sl::kadar(&s, &r, cx)).unwrap_or_default();
                self.im.sl.r = Some(r);
            }
        }
        let mut x = String::new();
        egui::ComboBox::from_id_salt("sl-x").selected_text("⇩ Ekspor…").width(200.0).show_ui(ui, |ui| {
            for (k, t) in [("csv", "Laporan CSV"), ("obj", "Solid lapisan · OBJ"), ("dxf", "Solid lapisan · DXF"), ("str", "Solid lapisan · STR + DTM"), ("sdtm", "Permukaan · STR + DTM"), ("sdxf", "Permukaan · DXF"), ("grid", "Grid permukaan · CSV")] {
                ui.selectable_value(&mut x, k.to_string(), t);
            }
        });
        if !x.is_empty() {
            self.sl_ekspor(&x);
        }
        ui.horizontal(|ui| {
            ui.label("Opasitas");
            let mut op = self.im.sl.data.op as f32;
            if ui.add(egui::Slider::new(&mut op, 0.1..=1.0).step_by(0.05)).changed() {
                self.im.sl.data.op = op as f64;
                if let Some(p) = self.proj.as_mut() {
                    for w in Arc::make_mut(p).wireframe.iter_mut() {
                        match w.im {
                            Some(ImTanda::Lapis(_)) => w.opasitas = op,
                            Some(ImTanda::Atap) => w.opasitas = (op + 0.15).min(0.85),
                            _ => {}
                        }
                    }
                }
                self.kotor = true;
            }
            if ui.checkbox(&mut self.im.sl.data.ctc, "Kontak di penampang").changed() {
                self.kotor = true;
            }
        });
        if ubah {
            self.sl_kotor();
        }
    }

    /// `slEkspor`
    fn sl_ekspor(&mut self, f: &str) {
        let Some(r) = &self.im.sl.r else {
            self.pesan = "Bangun lapisan dulu.".into();
            return;
        };
        let s = &self.im.sl.data;
        let tulis = |nm: &str, isi: String| Self::im_tulis_pub(nm.to_string(), "csv", isi);
        let hasil = match f {
            "csv" => Some(tulis("Laporan_lapisan.csv", sl::laporan_csv(s, r))),
            "grid" => Some(tulis("Grid_permukaan_lapisan.csv", sl::grid_csv(s, r))),
            _ => None,
        };
        if let Some(h) = hasil {
            match h {
                Ok(p) => self.pesan = format!("Tersimpan: {p}"),
                Err(e) if !e.is_empty() => self.pesan = e,
                _ => {}
            }
            return;
        }
        if matches!(f, "obj" | "dxf" | "str") {
            let l: Vec<(String, Vec<f64>, Vec<u32>)> = r.solid.iter().enumerate().filter(|(_, m)| !m.1.is_empty()).map(|(l, m)| (format!("Lapisan_{}", s.l[l].nm), m.0.clone(), m.1.clone())).collect();
            self.im_ekspor_pub(l, f, "Lapisan_stratified");
            return;
        }
        let pm: Vec<(String, Vec<f64>, Vec<u32>)> = (0..r.s.len())
            .map(|q| {
                let m = sl::permukaan(r, &r.s[q]);
                (sl::nama_permukaan(s, q), m.0, m.1)
            })
            .filter(|x| !x.2.is_empty())
            .collect();
        if f == "sdtm" {
            self.im_ekspor_pub(pm, "str", "Permukaan");
        } else {
            self.im_ekspor_pub(pm, "dxf", "Permukaan_lapisan");
        }
    }

    /// kontak atap lapisan di penampang (segitiga warna lapisan)
    pub(crate) fn sl_overlay(&self, p: &egui::Painter, q: &Sayatan, pt: &dyn Fn([f64; 2]) -> Pos2) {
        if !self.im.buka || !self.im.strata || !self.im.sl.data.ctc {
            return;
        }
        let Some(r) = &self.im.sl.r else { return };
        for h in &r.h {
            for (k, x) in h.l.iter().enumerate() {
                let Some(x) = x else { continue };
                if !x.pres {
                    continue;
                }
                let w = x.pt;
                if q.dist(w[0], w[1], w[2]).abs() > q.t {
                    continue;
                }
                let c = pt(q.proj(w[0], w[1], w[2]));
                let col = self.im.sl.data.l.get(k).map(|l| c32(&l.col)).unwrap_or(Color32::GRAY);
                p.add(egui::Shape::convex_polygon(vec![c + egui::vec2(-5.0, -5.0), c + egui::vec2(5.0, -5.0), c + egui::vec2(0.0, 2.0)], col, Stroke::new(1.0, Color32::WHITE)));
            }
        }
    }
}
