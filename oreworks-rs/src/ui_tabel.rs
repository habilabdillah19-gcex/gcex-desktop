//! Tab Tabel atribut: tabel penuh (virtual scroll) untuk collar, interval assay, GIS,
//! titik pick-up, interval channel dan fitur pemetaan; cari, urut kolom, ekspor CSV.

use crate::tema;
use crate::{fmt_angka, App, Kunci, Pilihan};
use eframe::egui::{self, Color32, RichText, Stroke};
use oreworks::lapangan::{fmk, stat_lubang, teks_nilai};
use oreworks::model::Project;
use std::sync::Arc;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sumber {
    Collar(usize),
    Assay(usize),
    Gis(usize),
    Titik(usize),
    Channel(usize),
    Fitur,
}

pub struct Tabel {
    pub kolom: Vec<String>,
    pub baris: Vec<Vec<String>>,
    /// nilai angka per sel (NaN bila bukan angka) untuk pengurutan
    pub angka: Vec<Vec<f64>>,
    pub lebar: Vec<f32>,
}

impl Tabel {
    fn baru(kolom: Vec<String>, baris: Vec<Vec<String>>) -> Tabel {
        let angka = baris.iter().map(|b| b.iter().map(|s| parse_angka(s)).collect()).collect();
        let lebar = (0..kolom.len())
            .map(|j| {
                let maks = baris.iter().take(300).map(|b| b.get(j).map(|s| s.chars().count()).unwrap_or(0)).max().unwrap_or(0).max(kolom[j].chars().count() + 2);
                (maks as f32 * 7.2 + 18.0).clamp(56.0, 280.0)
            })
            .collect();
        Tabel { kolom, baris, angka, lebar }
    }
}

/// angka gaya Indonesia ("1.234,5") atau biasa ("1234.5")
fn parse_angka(s: &str) -> f64 {
    let t = s.trim();
    if t.is_empty() || t == "—" {
        return f64::NAN;
    }
    let (tanda, badan) = t.strip_prefix('-').map(|b| (-1.0, b)).unwrap_or((1.0, t));
    // "1.234" / "12.345.678" = ribuan gaya Indonesia
    let grup: Vec<&str> = badan.split('.').collect();
    let ribuan = grup.len() > 1 && !badan.contains(',') && (1..=3).contains(&grup[0].len()) && grup[1..].iter().all(|g| g.len() == 3) && badan.chars().all(|c| c.is_ascii_digit() || c == '.');
    if !badan.contains(',') && !ribuan {
        return t.parse::<f64>().unwrap_or(f64::NAN);
    }
    badan.replace('.', "").replace(',', ".").parse::<f64>().map(|v| v * tanda).unwrap_or(f64::NAN)
}

pub struct StateTabel {
    pub sumber: Option<Sumber>,
    pub cari: String,
    pub urut: Option<(usize, bool)>,
    pub tabel: Option<(Sumber, Arc<Tabel>)>,
    /// indeks baris setelah saring + urut
    pub idx: Vec<usize>,
    pub idx_sig: (String, Option<(usize, bool)>, Option<Sumber>),
}

impl Default for StateTabel {
    fn default() -> Self {
        StateTabel { sumber: None, cari: String::new(), urut: None, tabel: None, idx: Vec::new(), idx_sig: (String::new(), None, None) }
    }
}

fn daftar_sumber(p: &Project) -> Vec<(Sumber, String, String)> {
    let mut v = Vec::new();
    for (i, d) in p.dataset.iter().enumerate() {
        v.push((Sumber::Collar(i), format!("{} · collar", d.nm), "Data bor".to_string()));
        v.push((Sumber::Assay(i), format!("{} · interval assay", d.nm), "Data bor".to_string()));
    }
    for (i, t) in p.lap.gis.iter().enumerate() {
        v.push((Sumber::Gis(i), t.nm.clone(), "Arsip GIS".to_string()));
    }
    if !p.lap.pemetaan.fitur.is_empty() {
        v.push((Sumber::Fitur, "Semua fitur pemetaan".into(), "Pemetaan".to_string()));
    }
    for (i, f) in p.lap.pemetaan.fitur.iter().enumerate() {
        if !f.iv.is_empty() {
            v.push((Sumber::Channel(i), format!("{} · interval", f.nm), "Pemetaan".to_string()));
        }
    }
    for (i, t) in p.lap.pemetaan.titik.iter().enumerate() {
        v.push((Sumber::Titik(i), t.nm.clone(), "Titik pick-up".to_string()));
    }
    v
}

fn bangun_tabel(p: &Project, s: Sumber) -> Tabel {
    let l = &p.lap;
    let st = |a: &[&str]| a.iter().map(|x| x.to_string()).collect::<Vec<String>>();
    let o = p.origin;
    match s {
        Sumber::Collar(i) => {
            let kp = &l.kampanye;
            let baris = p.dataset[i]
                .lubang
                .iter()
                .map(|h| {
                    let s = stat_lubang(h, kp.cw_cut, kp.cw_len);
                    let c = h.p.first().copied().unwrap_or([f64::NAN; 3]);
                    let f = |v: f64, d| if v.is_finite() { fmt_angka(v, d) } else { "—".into() };
                    vec![
                        h.id.clone(),
                        h.src.clone(),
                        h.kp.clone().unwrap_or_else(|| if h.src == "EKS" { "eks".into() } else { "gc".into() }),
                        f(c[0] + o[0], 2),
                        f(c[1] + o[1], 2),
                        f(h.collar_rl, 2),
                        f(h.kedalaman(), 2),
                        h.au.iter().filter(|v| v.is_finite()).count().to_string(),
                        f(s.max, 3),
                        f(s.avg, 3),
                        if s.ore { "ya" } else { "tidak" }.into(),
                    ]
                })
                .collect();
            Tabel::baru(st(&["Hole ID", "Jenis", "Kampanye", "E", "N", "RL", "Kedalaman", "N assay", "Au maks", "Au rata-rata", "Ore"]), baris)
        }
        Sumber::Assay(i) => {
            let mut baris = Vec::new();
            for h in &p.dataset[i].lubang {
                let mut dari = 0.0;
                for (k, w) in h.p.windows(2).enumerate() {
                    let pj = ((w[1][0] - w[0][0]).powi(2) + (w[1][1] - w[0][1]).powi(2) + (w[1][2] - w[0][2]).powi(2)).sqrt();
                    let au = h.au.get(k).copied().unwrap_or(f64::NAN);
                    if au.is_finite() {
                        let tengah = [(w[0][2] + w[1][2]) / 2.0 + o[2]];
                        baris.push(vec![h.id.clone(), fmt_angka(dari, 2), fmt_angka(dari + pj, 2), fmt_angka(pj, 2), fmt_angka(tengah[0], 1), fmt_angka(au, 3)]);
                    }
                    dari += pj;
                }
            }
            Tabel::baru(st(&["Hole ID", "Dari", "Sampai", "Panjang", "RL tengah", "Au (g/t)"]), baris)
        }
        Sumber::Gis(i) => {
            let t = &l.gis[i];
            let baris = t.baris.iter().map(|r| r.iter().map(teks_nilai).collect()).collect();
            Tabel::baru(t.kolom.clone(), baris)
        }
        Sumber::Titik(i) => {
            let t = &l.pemetaan.titik[i];
            let baris = t.p.iter().map(|(id, q, k)| vec![id.clone(), fmt_angka(q[0], 3), fmt_angka(q[1], 3), fmt_angka(q[2], 3), k.clone()]).collect();
            Tabel::baru(st(&["ID", "E", "N", "RL", "Kode"]), baris)
        }
        Sumber::Channel(i) => {
            let f = &l.pemetaan.fitur[i];
            let mut kol: Vec<String> = Vec::new();
            for v in &f.iv {
                for k in v.v.keys() {
                    if !kol.contains(k) {
                        kol.push(k.clone());
                    }
                }
            }
            let baris = f
                .iv
                .iter()
                .map(|v| [v.sid.clone(), fmt_angka(v.f, 2), fmt_angka(v.t, 2), fmt_angka(v.t - v.f, 2)].into_iter().chain(kol.iter().map(|k| v.v.get(k).map(|x| fmt_angka(*x, 3)).unwrap_or_default())).collect())
                .collect();
            Tabel::baru(st(&["Sample ID", "Dari", "Sampai", "Panjang"]).into_iter().chain(kol).collect(), baris)
        }
        Sumber::Fitur => {
            let fs = &l.pemetaan.fitur;
            let mut kol: Vec<String> = Vec::new();
            for f in fs {
                for k in f.a.keys() {
                    if k != "v" && !kol.contains(k) {
                        kol.push(k.clone());
                    }
                }
            }
            let baris = fs
                .iter()
                .map(|f| [f.nm.clone(), fmk(&f.k).0.to_string(), f.pts.len().to_string(), f.iv.len().to_string()].into_iter().chain(kol.iter().map(|k| if f.a.contains_key(k) { f.attr_s(k) } else { String::new() })).collect())
                .collect();
            Tabel::baru(st(&["Nama", "Jenis", "Titik", "Interval"]).into_iter().chain(kol).collect(), baris)
        }
    }
}

fn csv(t: &Tabel, idx: &[usize]) -> String {
    let sel = |s: &str| if s.contains([',', '"', '\n', ';']) { format!("\"{}\"", s.replace('"', "\"\"")) } else { s.to_string() };
    let mut o = t.kolom.iter().map(|k| sel(k)).collect::<Vec<_>>().join(",");
    o.push('\n');
    for &i in idx {
        // angka ditulis dengan titik desimal agar terbaca Excel/GIS
        let r: Vec<String> = t.baris[i].iter().zip(&t.angka[i]).map(|(s, a)| if a.is_finite() { format!("{a}") } else { sel(s) }).collect();
        o.push_str(&r.join(","));
        o.push('\n');
    }
    o
}

impl App {
    /// sumber bawaan mengikuti pilihan di Project Tree
    fn sumber_dari_pilihan(&self) -> Option<Sumber> {
        match self.pilih {
            Pilihan::Objek(Kunci::Dataset(i)) => Some(Sumber::Collar(i)),
            Pilihan::Objek(Kunci::Gis(i)) => Some(Sumber::Gis(i)),
            Pilihan::Objek(Kunci::Titik(i)) => Some(Sumber::Titik(i)),
            Pilihan::Objek(Kunci::Fitur(i)) => Some(if self.proj.as_ref().is_some_and(|p| !p.lap.pemetaan.fitur[i].iv.is_empty()) { Sumber::Channel(i) } else { Sumber::Fitur }),
            _ => None,
        }
    }

    pub(crate) fn tab_tabel(&mut self, ui: &mut egui::Ui, rect: egui::Rect) {
        ui.painter().rect_filled(rect, 0.0, Color32::WHITE);
        let Some(p) = self.proj.clone() else {
            ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, "Buka project untuk melihat tabel atribut", egui::FontId::proportional(14.0), tema::REDUP);
            return;
        };
        let daftar = daftar_sumber(&p);
        if self.tb.sumber.is_none() {
            self.tb.sumber = self.sumber_dari_pilihan().or(daftar.first().map(|d| d.0));
        }
        let (r_kiri, r_isi) = rect.split_left_right_at_x(rect.left() + 230.0);
        // daftar sumber
        let mut kiri = ui.new_child(egui::UiBuilder::new().max_rect(r_kiri));
        kiri.painter().rect_filled(r_kiri, 0.0, tema::PANEL);
        kiri.painter().line_segment([r_kiri.right_top(), r_kiri.right_bottom()], Stroke::new(1.0, tema::GARIS));
        egui::ScrollArea::vertical().id_salt("tb-sumber").auto_shrink([false, false]).show(&mut kiri, |ui| {
            ui.add_space(4.0);
            let mut grup = "";
            for (s, nm, g) in &daftar {
                if g != grup {
                    grup = g;
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        ui.add_space(8.0);
                        ui.label(RichText::new(g.as_str()).size(11.5).strong().color(tema::REDUP));
                    });
                }
                ui.horizontal(|ui| {
                    ui.add_space(8.0);
                    let r = ui.add(egui::Button::selectable(self.tb.sumber == Some(*s), RichText::new(nm.as_str()).size(12.0)).truncate());
                    if r.clicked() {
                        self.tb.sumber = Some(*s);
                        self.tb.urut = None;
                    }
                });
            }
        });
        let Some(sumber) = self.tb.sumber else { return };
        let t = match &self.tb.tabel {
            Some((s, t)) if *s == sumber => t.clone(),
            _ => {
                let t = Arc::new(bangun_tabel(&p, sumber));
                self.tb.tabel = Some((sumber, t.clone()));
                t
            }
        };
        let sig = (self.tb.cari.clone(), self.tb.urut, Some(sumber));
        if self.tb.idx_sig != sig || self.tb.idx.len() > t.baris.len() {
            let c = self.tb.cari.to_lowercase();
            let mut idx: Vec<usize> = (0..t.baris.len()).filter(|&i| c.is_empty() || t.baris[i].iter().any(|s| s.to_lowercase().contains(&c))).collect();
            if let Some((k, naik)) = self.tb.urut {
                idx.sort_by(|&a, &b| {
                    let (x, y) = (t.angka[a][k], t.angka[b][k]);
                    let o = if x.is_finite() && y.is_finite() { x.total_cmp(&y) } else if x.is_finite() != y.is_finite() { y.is_finite().cmp(&x.is_finite()).reverse() } else { t.baris[a][k].cmp(&t.baris[b][k]) };
                    if naik { o } else { o.reverse() }
                });
            }
            self.tb.idx = idx;
            self.tb.idx_sig = sig;
        }

        let mut isi = ui.new_child(egui::UiBuilder::new().max_rect(r_isi.shrink(8.0)));
        let ui = &mut isi;
        ui.horizontal(|ui| {
            let nm = daftar.iter().find(|d| d.0 == sumber).map(|d| d.1.clone()).unwrap_or_default();
            ui.label(RichText::new(nm).strong().size(13.0));
            ui.add_space(10.0);
            ui.add(egui::TextEdit::singleline(&mut self.tb.cari).hint_text("Cari di tabel…").desired_width(220.0));
            ui.label(RichText::new(format!("{} dari {} baris · {} kolom", crate::fmt_ribu(self.tb.idx.len()), crate::fmt_ribu(t.baris.len()), t.kolom.len())).size(12.0).color(tema::REDUP));
            if ui.button("Ekspor CSV").on_hover_text("Simpan baris yang tampil (hasil cari & urut) ke CSV").clicked() {
                let nm = format!("{}.csv", daftar.iter().find(|d| d.0 == sumber).map(|d| d.1.replace(['/', '\\', ':', '·'], "_")).unwrap_or("tabel".into()).trim());
                if let Some(f) = rfd::FileDialog::new().set_file_name(nm).add_filter("CSV", &["csv"]).save_file() {
                    self.pesan = match std::fs::write(&f, csv(&t, &self.tb.idx)) {
                        Ok(()) => format!("CSV disimpan: {}", f.display()),
                        Err(e) => format!("Gagal menyimpan CSV: {e}"),
                    };
                }
            }
        });
        ui.add_space(6.0);
        let tinggi = 22.0;
        let lebar_total: f32 = t.lebar.iter().sum::<f32>() + 8.0;
        egui::ScrollArea::horizontal().id_salt("tb-h").auto_shrink([false, false]).show(ui, |ui| {
            ui.set_min_width(lebar_total);
            // kepala kolom (klik untuk urut)
            let (rk, _) = ui.allocate_exact_size(egui::vec2(lebar_total, 26.0), egui::Sense::hover());
            ui.painter().rect_filled(rk, 0.0, tema::SEKSI);
            let mut x = rk.left();
            for (j, k) in t.kolom.iter().enumerate() {
                let rc = egui::Rect::from_min_size(egui::pos2(x, rk.top()), egui::vec2(t.lebar[j], rk.height()));
                let tr = ui.painter().with_clip_rect(rc.shrink(2.0)).text(rc.left_center() + egui::vec2(6.0, 0.0), egui::Align2::LEFT_CENTER, k, egui::FontId::proportional(12.0), tema::TEKS);
                if let Some((c, naik)) = self.tb.urut {
                    if c == j {
                        let m = egui::pos2(tr.right() + 8.0, rc.center().y);
                        let (a, b) = if naik { (-3.5, 3.0) } else { (3.5, -3.0) };
                        ui.painter().add(egui::Shape::convex_polygon(vec![m + egui::vec2(0.0, a), m + egui::vec2(4.0, b), m + egui::vec2(-4.0, b)], tema::AKSEN, Stroke::NONE));
                    }
                }
                ui.painter().line_segment([rc.right_top(), rc.right_bottom()], Stroke::new(1.0, tema::GARIS));
                let r = ui.interact(rc, ui.scope_id().with(("kol", j)), egui::Sense::click()).on_hover_text(format!("{k} — klik untuk mengurutkan"));
                if r.clicked() {
                    self.tb.urut = match self.tb.urut {
                        Some((c, true)) if c == j => Some((j, false)),
                        Some((c, false)) if c == j => None,
                        _ => Some((j, true)),
                    };
                }
                x += t.lebar[j];
            }
            let idx = &self.tb.idx;
            egui::ScrollArea::vertical().id_salt("tb-v").auto_shrink([false, false]).show_rows(ui, tinggi, idx.len(), |ui, rentang| {
                for n in rentang {
                    let i = idx[n];
                    let (rb, resp) = ui.allocate_exact_size(egui::vec2(lebar_total, tinggi), egui::Sense::hover());
                    if n % 2 == 1 {
                        ui.painter().rect_filled(rb, 0.0, Color32::from_rgb(0xf7, 0xf8, 0xf9));
                    }
                    if resp.hovered() {
                        ui.painter().rect_filled(rb, 0.0, tema::AKSEN_MUDA);
                    }
                    let mut x = rb.left();
                    for (j, s) in t.baris[i].iter().enumerate() {
                        let w = *t.lebar.get(j).unwrap_or(&80.0);
                        let rc = egui::Rect::from_min_size(egui::pos2(x, rb.top()), egui::vec2(w, tinggi));
                        let angka = t.angka[i].get(j).is_some_and(|a| a.is_finite());
                        let (pos, al) = if angka { (rc.right_center() - egui::vec2(6.0, 0.0), egui::Align2::RIGHT_CENTER) } else { (rc.left_center() + egui::vec2(6.0, 0.0), egui::Align2::LEFT_CENTER) };
                        ui.painter().with_clip_rect(rc.shrink(1.0)).text(pos, al, s, egui::FontId::proportional(12.0), tema::TEKS);
                        x += w;
                    }
                    ui.painter().line_segment([rb.left_bottom(), rb.right_bottom()], Stroke::new(1.0, tema::GARIS_HALUS));
                }
            });
        });
    }
}

#[cfg(test)]
mod uji {
    use super::parse_angka;
    #[test]
    fn angka_indonesia() {
        assert_eq!(parse_angka("1.234,5"), 1234.5);
        assert_eq!(parse_angka("12.5"), 12.5);
        assert_eq!(parse_angka("1.234"), 1234.0);
        assert_eq!(parse_angka("-123.456,25"), -123456.25);
        assert!(parse_angka("GC-01").is_nan());
    }
}
