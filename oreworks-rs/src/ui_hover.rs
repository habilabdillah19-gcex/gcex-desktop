//! Hover & menu klik kanan di tampilan 3D (HTML: `pointermove` + `holeTip`, `#ctxm`):
//! - hover lubang bor / collar (Hole ID, kedalaman, kadar unsur aktif), titik struktur, fitur pemetaan, RL topografi;
//! - klik kanan (tanpa geser) pada objek: Arahkan kamera, Salin Hole_ID, Filter hanya lubang ini, Ubah / Sembunyikan /
//!   Hapus (dengan Batal), dan di titik permukaan: Salin koordinat, Tambah titik struktur di sini.

use crate::tema;
use crate::{fmt_angka, App, Kunci};
use eframe::egui::{self, Color32, Pos2, Rect};
use oreworks::pilih::{lubang_terdekat, Kena, Layar};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Obj {
    Lubang(Kena),
    Stp(usize),
    Fitur(usize),
    Str(usize),
}

pub struct StateHover {
    /// hover lubang bor & collar (`hhv`, bawaan aktif)
    pub bor: bool,
    /// hover RL permukaan (`sfhv`, bawaan mati)
    pub sf: bool,
    /// sasaran menu klik kanan (objek, titik dunia absolut)
    menu: Option<(Option<Obj>, Option<[f64; 3]>)>,
}

impl Default for StateHover {
    fn default() -> Self {
        StateHover { bor: true, sf: false, menu: None }
    }
}

const BATAS: f32 = 7.0;

impl App {
    fn hv_layar(&self, rect: Rect, jangkau: f32) -> Layar {
        Layar { vp: self.kam.view_proj(rect.width() / rect.height(), jangkau), r: [rect.left(), rect.top(), rect.width(), rect.height()] }
    }

    /// objek terdekat dari kursor: titik struktur & fitur titik dulu, lalu lubang, fitur garis, bidang struktur
    pub(crate) fn hv_pilih(&self, pos: Pos2, rect: Rect, jangkau: f32, lubang: bool) -> Option<Obj> {
        let p = self.proj.as_ref()?;
        let o = p.origin;
        let ly = self.hv_layar(rect, jangkau);
        let lok = |e: f64, n: f64, z: f64| [e - o[0], n - o[1], z - o[2]];
        let dekat = |q: [f64; 3]| ly.titik(q).map(|(s, _)| ((s[0] - pos.x).powi(2) + (s[1] - pos.y).powi(2)).sqrt()).filter(|d| *d <= BATAS);
        let mut best: Option<(f32, Obj)> = None;
        let catat = |d: f32, ob: Obj, best: &mut Option<(f32, Obj)>| {
            if best.as_ref().is_none_or(|b| d < b.0) {
                *best = Some((d, ob));
            }
        };
        if self.tampil(Kunci::Stp) {
            for (i, s) in p.lap.titik_struktur.iter().enumerate().filter(|(_, s)| s.on && s.e.is_finite() && s.n.is_finite()) {
                if let Some(d) = dekat(lok(s.e, s.n, if s.z.is_finite() { s.z } else { o[2] })) {
                    catat(d, Obj::Stp(i), &mut best);
                }
            }
        }
        for (i, f) in p.lap.pemetaan.fitur.iter().enumerate() {
            if !self.tampil(Kunci::Fitur(i)) {
                continue;
            }
            let pts: Vec<[f64; 3]> = f.pts.iter().copied().filter(|q| q.iter().all(|v| v.is_finite())).map(|q| lok(q[0], q[1], q[2])).collect();
            if pts.len() == 1 {
                if let Some(d) = dekat(pts[0]) {
                    catat(d - 1.0, Obj::Fitur(i), &mut best);
                }
            } else {
                let sc: Vec<Option<[f32; 2]>> = pts.iter().map(|q| ly.titik(*q).map(|x| x.0)).collect();
                for w in sc.windows(2) {
                    if let (Some(a), Some(b)) = (w[0], w[1]) {
                        let (d, _) = oreworks::pilih::jarak_seg([pos.x, pos.y], a, b);
                        if d <= BATAS - 2.0 {
                            catat(d + 1.0, Obj::Fitur(i), &mut best);
                        }
                    }
                }
            }
        }
        if best.is_some() {
            return best.map(|b| b.1);
        }
        if lubang {
            if let Some(k) = self.hv_lubang(&ly, pos) {
                return Some(Obj::Lubang(k));
            }
        }
        for (i, s) in p.lap.struktur.iter().enumerate() {
            if self.tampil(Kunci::Struktur(i)) {
                if let Some(d) = dekat(lok(s.e, s.n, s.z)) {
                    catat(d, Obj::Str(i), &mut best);
                }
            }
        }
        best.map(|b| b.1)
    }

    fn hv_lubang(&self, ly: &Layar, pos: Pos2) -> Option<Kena> {
        let p = self.proj.as_ref()?;
        let (gc, pdh) = (self.lp("gc"), self.lp("pdh"));
        let it = p.dataset.iter().enumerate().filter(|(di, _)| self.tampil(Kunci::Dataset(*di))).flat_map(|(di, d)| {
            d.lubang.iter().enumerate().filter(move |(_, h)| h.p.len() >= 2 && (if h.src == "EKS" { pdh } else { gc }) && self.fl.lolos(h, &p.lap.kampanye, &self.kp_on)).map(move |(hi, h)| (di, hi, h.p.as_slice()))
        });
        lubang_terdekat(ly, it, [pos.x, pos.y], BATAS)
    }

    fn hv_jenis(src: &str) -> &'static str {
        match src {
            "GC" => "GC",
            "CH" => "Channel",
            _ => "Eksplorasi",
        }
    }

    /// teks tooltip objek
    fn hv_teks(&self, ob: Obj) -> Option<String> {
        let p = self.proj.as_ref()?;
        let o = p.origin;
        Some(match ob {
            Obj::Lubang(k) => {
                let h = &p.dataset.get(k.di)?.lubang.get(k.hi)?;
                if k.collar {
                    let c = h.p[0];
                    format!("{} · {} · collar\nE {} · N {} · RL {}\nPanjang lubang {} m", h.id, Self::hv_jenis(&h.src), fmt_angka(c[0] + o[0], 1), fmt_angka(c[1] + o[1], 1), fmt_angka(h.collar_rl, 1), fmt_angka(h.kedalaman(), 1))
                } else {
                    let d0: f64 = h.p.windows(2).take(k.seg).map(|w| oreworks::bor::hypot3(w[1][0] - w[0][0], w[1][1] - w[0][1], w[1][2] - w[0][2])).sum();
                    let (a, b) = (h.p[k.seg], h.p[k.seg + 1]);
                    let d1 = d0 + oreworks::bor::hypot3(b[0] - a[0], b[1] - a[1], b[2] - a[2]);
                    let el = crate::ui_unsur::uns();
                    let v = match self.ue_tersimpan() {
                        Some((_, m, _, _)) => m.get(&h.id).and_then(|v| v.get(k.seg)).copied().unwrap_or(f64::NAN),
                        None => h.au.get(k.seg).copied().unwrap_or(f64::NAN),
                    };
                    let nilai = if v.is_finite() { format!("{} {}{}", el, fmt_angka(v, if v < 10.0 { 2 } else { 1 }), crate::ui_unsur::satuan(" ")) } else { format!("{el}: tanpa data") };
                    let rl = a[2] + (b[2] - a[2]) * k.t as f64 + o[2];
                    format!("{} · {}\nKedalaman {}–{} m · {}\nRL {}", h.id, Self::hv_jenis(&h.src), fmt_angka(d0, 1), fmt_angka(d1, 1), nilai, fmt_angka(rl, 0))
                }
            }
            Obj::Stp(i) => {
                let s = p.lap.titik_struktur.get(i)?;
                let kat = if s.kat == "vein" { "Struktur vein" } else { "Struktur geologi" };
                let mut t = format!("{} · {} · {}\nDip {:.0}° → {:.0}° ({}) · strike {:.0}°", s.nm, kat, s.jenis, s.dip, s.dd, oreworks::penampang::arah_nama(s.dd), (s.dd + 270.0) % 360.0);
                if let Some(tb) = s.tebal {
                    t += &format!(" · tebal {} m", fmt_angka(tb, 2));
                }
                t += &format!("\nE {} · N {} · RL {}", fmt_angka(s.e, 1), fmt_angka(s.n, 1), fmt_angka(s.z, 1));
                if !s.ket.is_empty() {
                    t += &format!("\n{}", s.ket);
                }
                t
            }
            Obj::Fitur(i) => {
                let ff = self.fm_f();
                let f = ff.get(i)?;
                let jenis = oreworks::pemetaan::fmk(&oreworks::pemetaan::kunci(f)).1;
                let n = oreworks::pemetaan::pts(f).len();
                format!("{} · {}\n{} titik · layer {}", oreworks::plan::teks(&f["nm"]), jenis, n, oreworks::pemetaan::fm_grp(f))
            }
            Obj::Str(i) => {
                let s = p.lap.struktur.get(i)?;
                format!("{}{}{}\n{} · strike {:.0}° · dip {:.0}°{}", if s.usulan { "Usulan: " } else { "" }, s.nm, if s.warn { " ⚠" } else { "" }, if s.src.is_empty() { "Bidang struktur" } else { s.src.as_str() }, s.strike, s.dip, if s.ev.is_empty() { String::new() } else { format!("\n{}", s.ev) })
            }
        })
    }

    fn hv_kotak(painter: &egui::Painter, rect: Rect, pos: Pos2, s: String) {
        let g = painter.layout(s, egui::FontId::proportional(11.5), Color32::WHITE, 340.0);
        let mut a = pos + egui::vec2(14.0, 14.0);
        a.x = a.x.min(rect.right() - g.size().x - 18.0);
        a.y = a.y.min(rect.bottom() - g.size().y - 14.0);
        let r = Rect::from_min_size(a, g.size() + egui::vec2(16.0, 10.0));
        painter.rect_filled(r, 5.0, Color32::from_rgba_unmultiplied(0x1b, 0x2a, 0x4e, 0xf0));
        painter.galley(a + egui::vec2(8.0, 5.0), g, Color32::WHITE);
    }

    /// tooltip hover (dipanggil saat tidak ada alat aktif)
    pub(crate) fn hv_hover(&self, resp: &egui::Response, rect: Rect, jangkau: f32, painter: &egui::Painter) -> bool {
        if self.hv.menu.is_some() || resp.dragged() {
            return false;
        }
        let Some(pos) = resp.hover_pos() else { return false };
        if let Some(ob) = self.hv_pilih(pos, rect, jangkau, self.hv.bor) {
            if let Some(t) = self.hv_teks(ob) {
                // sorot titik objek
                Self::hv_kotak(painter, rect, pos, t);
                return true;
            }
        }
        if self.hv.sf {
            // string topografi / desain pit (`sfhv`): RL titik terdekat di garis string yang tampil
            if let Some(p) = self.proj.clone() {
                let o = p.origin;
                let ly = self.hv_layar(rect, jangkau);
                let sf: Vec<usize> = (0..p.permukaan.len()).filter(|&i| self.tampil(Kunci::Permukaan(i)) && !p.permukaan[i].garis.is_empty()).collect();
                let garis: Vec<(usize, &[[f64; 3]])> = sf.iter().flat_map(|&i| p.permukaan[i].garis.iter().map(move |g| (i, g.as_slice()))).collect();
                if let Some((gi, q, _)) = oreworks::pilih::garis_terdekat(&ly, garis.iter().map(|x| x.1), |a| [a[0] - o[0], a[1] - o[1], a[2] - o[2]], [pos.x, pos.y], 7.0) {
                    let nm = &p.permukaan[garis[gi].0].nm;
                    Self::hv_kotak(painter, rect, pos, format!("RL {} · string {nm}\nE {} · N {}", fmt_angka(q[2] + o[2], 1), fmt_angka(q[0] + o[0], 0), fmt_angka(q[1] + o[1], 0)));
                    return true;
                }
            }
            if let Some(w) = self.titik_drape(pos, rect, jangkau) {
                Self::hv_kotak(painter, rect, pos, format!("RL {} · permukaan\nE {} · N {}", fmt_angka(w[2], 1), fmt_angka(w[0], 0), fmt_angka(w[1], 0)));
                return true;
            }
        }
        false
    }

    /// klik kanan tanpa geser → menu konteks objek / titik
    pub(crate) fn hv_menu(&mut self, resp: &egui::Response, rect: Rect, jangkau: f32) {
        if resp.secondary_clicked() {
            if let Some(pos) = resp.interact_pointer_pos() {
                let ob = self.hv_pilih(pos, rect, jangkau, true);
                let pt = self.titik_drape(pos, rect, jangkau);
                self.hv.menu = (ob.is_some() || pt.is_some()).then_some((ob, pt));
            }
        }
        if self.hv.menu.is_none() {
            return;
        }
        let mut tutup = true;
        resp.context_menu(|ui| {
            tutup = false;
            ui.set_min_width(210.0);
            if let Some((ob, pt)) = self.hv.menu {
                self.hv_isi_menu(ui, ob, pt);
            }
        });
        if tutup {
            self.hv.menu = None;
        }
    }

    fn hv_isi_menu(&mut self, ui: &mut egui::Ui, ob: Option<Obj>, pt: Option<[f64; 3]>) {
        let kepala = |ui: &mut egui::Ui, t: String| {
            ui.label(egui::RichText::new(t).strong().size(12.0).color(tema::redup()));
        };
        let Some(p) = self.proj.clone() else { return };
        let o = p.origin;
        match ob {
            Some(Obj::Lubang(k)) => {
                let Some(h) = p.dataset.get(k.di).and_then(|d| d.lubang.get(k.hi)) else { return };
                kepala(ui, format!("Lubang bor {}", h.id));
                if ui.button("Arahkan kamera").clicked() {
                    let q: Vec<[f64; 3]> = h.p.iter().map(|q| [q[0] + o[0], q[1] + o[1], q[2] + o[2]]).collect();
                    self.fm_zoom(&q);
                    ui.close();
                }
                if ui.button("Salin Hole_ID").clicked() {
                    ui.ctx().copy_text(h.id.clone());
                    self.pesan = format!("Disalin: {}", h.id);
                    ui.close();
                }
                if ui.button("Filter: hanya lubang ini").clicked() {
                    self.flt.edit.id = h.id.clone();
                    self.flt.sejak = None;
                    self.fl = self.flt.edit.clone();
                    self.kotor = true;
                    self.pesan = format!("Filter Hole_ID = {} (reset di Data bor → Filter)", h.id);
                    ui.close();
                }
            }
            Some(Obj::Stp(i)) => {
                let Some(s) = p.lap.titik_struktur.get(i) else { return };
                kepala(ui, format!("Titik struktur {} · {}", s.nm, s.jenis));
                if ui.button("Ubah atribut…").clicked() {
                    self.st.buka = true;
                    self.st.buka_rinci = Some(s.id);
                    ui.close();
                }
                if ui.button("Arahkan kamera").clicked() {
                    self.fm_zoom(&[[s.e, s.n, s.z]]);
                    ui.close();
                }
                if ui.button("Sembunyikan").clicked() {
                    if let Some(x) = self.stp_mut() {
                        x[i].on = false;
                    }
                    self.item.remove(&Kunci::Stp);
                    ui.close();
                }
                ui.separator();
                if ui.button(egui::RichText::new("Hapus").color(crate::tema::jelas(Color32::from_rgb(0xc6, 0x28, 0x28)))).clicked() {
                    self.bt_catat(vec![(i, oreworks::batal::Isi::Stp(s.clone()))]);
                    if let Some(x) = self.stp_mut() {
                        x.remove(i);
                    }
                    self.item.remove(&Kunci::Stp);
                    ui.close();
                }
            }
            Some(Obj::Fitur(i)) => {
                let ff = self.fm_f();
                let Some(f) = ff.get(i) else { return };
                kepala(ui, format!("{} · {}", oreworks::pemetaan::fmk(&oreworks::pemetaan::kunci(f)).1, oreworks::plan::teks(&f["nm"])));
                if ui.button("Ubah atribut…").clicked() {
                    self.fm.edit = Some(i);
                    ui.close();
                }
                if ui.button("Arahkan kamera").clicked() {
                    self.fm_zoom(&oreworks::pemetaan::pts(f));
                    ui.close();
                }
                if ui.button("Sembunyikan").clicked() {
                    self.on.insert(Kunci::Fitur(i), false);
                    self.kotor = true;
                    ui.close();
                }
                ui.separator();
                if ui.button(egui::RichText::new("Hapus").color(crate::tema::jelas(Color32::from_rgb(0xc6, 0x28, 0x28)))).clicked() {
                    self.bt_catat(vec![(i, oreworks::batal::Isi::Fitur(f.clone()))]);
                    self.fm.edit = None;
                    self.fm.geom = None;
                    self.fm_ubah(|j| {
                        if let Some(a) = j["F"].as_array_mut() {
                            if i < a.len() {
                                a.remove(i);
                            }
                        }
                    });
                    ui.close();
                }
            }
            Some(Obj::Str(i)) => {
                let Some(s) = p.lap.struktur.get(i) else { return };
                kepala(ui, format!("{}{}", if s.usulan { "Usulan struktur " } else { "Bidang struktur " }, s.nm));
                if ui.button("Arahkan kamera").clicked() {
                    self.fm_zoom(&[[s.e, s.n, s.z]]);
                    ui.close();
                }
                if ui.button("Sembunyikan").clicked() {
                    self.on.insert(Kunci::Struktur(i), false);
                    self.kotor = true;
                    ui.close();
                }
                ui.separator();
                let t = if s.usulan { "Tolak usulan" } else { "Hapus" };
                if ui.button(egui::RichText::new(t).color(crate::tema::jelas(Color32::from_rgb(0xc6, 0x28, 0x28)))).clicked() {
                    let mut l = self.str_list_on();
                    if i < l.len() {
                        if s.src.starts_with("usul") {
                            if let Some(k) = s.j.get("key").map(oreworks::plan::teks) {
                                self.st.tolak.push(k);
                            }
                        }
                        self.bt_catat(vec![(i, oreworks::batal::Isi::Str(l[i].clone()))]);
                        l.remove(i);
                        self.str_ganti(l);
                    }
                    ui.close();
                }
            }
            None => {}
        }
        if let Some(w) = pt {
            if ob.is_some() {
                ui.separator();
            } else {
                kepala(ui, "Titik di topografi".into());
            }
            if ui.button("Salin koordinat (E, N, RL)").clicked() {
                let t = format!("{:.2}, {:.2}, {:.2}", w[0], w[1], w[2]);
                ui.ctx().copy_text(t.clone());
                self.pesan = format!("Disalin: {t}");
                ui.close();
            }
            if ui.button("Tambah titik struktur di sini").clicked() {
                self.st.buka = true;
                self.st.f_e = format!("{:.2}", w[0]);
                self.st.f_n = format!("{:.2}", w[1]);
                self.st.f_z = format!("{:.2}", w[2]);
                ui.close();
            }
        }
    }
}
