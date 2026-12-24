//! Log geologi & label kadar di Penampang / Peta level (port `lgbar` / `lgDraw2` / `lab` HTML).

use crate::tema;
use crate::{App, Kunci};
use eframe::egui::{self, Color32, Pos2, Rect, RichText, Stroke};
use oreworks::log_geo::{self as lg, AU_CUT, AU_HI, AU_LO};
use oreworks::model::Iv;
use oreworks::penampang::Kumpulan;
use std::collections::HashMap;

/// `@as` = assay unsur aktif
pub const AS: &str = "@as";

#[derive(Clone, Copy, PartialEq)]
pub enum ModeLabel {
    Adaptif,
    Semua,
    Mati,
}

pub struct StateLog {
    pub kiri: String,
    pub kanan: String,
    /// pilihan kolom masih otomatis (belum diubah pengguna)
    pub auto: bool,
    pub label: ModeLabel,
    /// lebar pita (px), 0 = otomatis mengikuti zoom
    pub lebar: u8,
    /// tulis kadar tiap interval (`scgl`)
    pub kadar: bool,
    /// catatan di bilah (`lgn`)
    pub catatan: String,
    /// ringkasan kadar: (label tertulis, deret)
    pub n_kadar: (usize, usize),
}

impl Default for StateLog {
    fn default() -> Self {
        StateLog { kiri: String::new(), kanan: String::new(), auto: true, label: ModeLabel::Adaptif, lebar: 0, kadar: true, catatan: String::new(), n_kadar: (0, 0) }
    }
}

fn c32(c: [u8; 3]) -> Color32 {
    Color32::from_rgb(c[0], c[1], c[2])
}

impl App {
    fn ds_on_log(&self) -> Vec<bool> {
        self.proj.as_ref().map(|p| (0..p.dataset.len()).map(|i| self.tampil(Kunci::Dataset(i))).collect()).unwrap_or_default()
    }

    /// kolom geologi dataset tampil (`cols()`), ada assay (`ADA_AS`), `gcat` gabungan
    fn kolom_log(&self) -> (Vec<String>, bool, Vec<(String, String)>) {
        let Some(p) = &self.proj else { return (Vec::new(), false, Vec::new()) };
        let on = self.ds_on_log();
        let mut gs: Vec<String> = Vec::new();
        let mut gcat = Vec::new();
        let mut ada_as = false;
        for (i, d) in p.dataset.iter().enumerate() {
            if !on[i] {
                continue;
            }
            for c in &d.gcols {
                if !gs.contains(c) {
                    gs.push(c.clone());
                }
            }
            gcat.extend(d.gcat.iter().cloned());
            ada_as |= !d.ael.is_empty();
        }
        (gs, ada_as, gcat)
    }

    pub(crate) fn ada_log(&self) -> bool {
        let (gs, a, _) = self.kolom_log();
        !gs.is_empty() || a
    }

    /// bilah "Log geologi" (tampil bila ada kolom geologi atau assay)
    pub(crate) fn bilah_log(&mut self, ui: &mut egui::Ui) -> bool {
        let (gs, ada_as, gcat) = self.kolom_log();
        if gs.is_empty() && !ada_as {
            return false;
        }
        // nilai ganda: pilihan sama untuk kiri & kanan tetap boleh (palet kanan tidak digeser)
        let lgs = &mut self.pn.lg;
        let sah = |v: &str| gs.iter().any(|c| c == v) || (v == AS && ada_as);
        for (v, kat, cocok) in [(&mut lgs.kiri, "lith", lg::cocok_lith as fn(&str) -> bool), (&mut lgs.kanan, "alt", lg::cocok_alt)] {
            if !sah(v) {
                v.clear();
            }
            if lgs.auto && v.is_empty() {
                *v = lg::kolom_bawaan(&gs, &gcat, kat, cocok);
            }
        }
        let nama = |v: &str| match v {
            "" => "(tidak ada)".to_string(),
            AS => "Assay: Au (unsur aktif)".to_string(),
            c => c.to_string(),
        };
        ui.horizontal_centered(|ui| {
            ui.spacing_mut().item_spacing.x = 5.0;
            ui.label(RichText::new("Log geologi").size(12.0).strong());
            let mut ubah = false;
            for (lbl, v, id) in [("kiri", &mut lgs.kiri, "lgl"), ("kanan", &mut lgs.kanan, "lgr")] {
                ui.label(RichText::new(lbl).size(12.0));
                egui::ComboBox::from_id_salt(id).width(130.0).selected_text(nama(v)).show_ui(ui, |ui| {
                    let mut opsi = vec![String::new()];
                    if ada_as {
                        opsi.push(AS.into());
                    }
                    opsi.extend(gs.iter().cloned());
                    for o in opsi {
                        if ui.selectable_label(*v == o, nama(&o)).clicked() && *v != o {
                            *v = o;
                            ubah = true;
                        }
                    }
                });
            }
            if ubah {
                lgs.auto = false;
            }
            ui.label(RichText::new("label").size(12.0)).on_hover_text("Label kode / nilai di pita log. Adaptif: hanya kode selain batuan dominan & nilai ≥ cut-off, label yang bertabrakan tidak digambar");
            let nm_l = |m: ModeLabel| match m {
                ModeLabel::Adaptif => "adaptif",
                ModeLabel::Semua => "semua",
                ModeLabel::Mati => "mati",
            };
            egui::ComboBox::from_id_salt("lgkm").width(70.0).selected_text(nm_l(lgs.label)).show_ui(ui, |ui| {
                for m in [ModeLabel::Adaptif, ModeLabel::Semua, ModeLabel::Mati] {
                    ui.selectable_value(&mut lgs.label, m, nm_l(m));
                }
            });
            ui.label(RichText::new("lebar").size(12.0)).on_hover_text("Lebar pita log (px). Otomatis = mengikuti zoom");
            let nm_w = |w: u8| if w == 0 { "otomatis".to_string() } else { w.to_string() };
            egui::ComboBox::from_id_salt("lgwd").width(70.0).selected_text(nm_w(lgs.lebar)).show_ui(ui, |ui| {
                for w in [0u8, 3, 5, 7, 10, 14] {
                    ui.selectable_value(&mut lgs.lebar, w, nm_w(w));
                }
            });
            tema::pemisah_v(ui, tema::garis());
            ui.checkbox(&mut lgs.kadar, RichText::new("Kadar").size(12.0)).on_hover_text("Tulis kadar unsur aktif di tiap interval");
            if !lgs.catatan.is_empty() {
                ui.label(RichText::new(&lgs.catatan).size(11.5).color(tema::redup()));
            }
        });
        true
    }

    /// pita log + label kode + legenda + label kadar; mengembalikan teks hover (`scft`)
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn gambar_log(&mut self, p: &egui::Painter, rect: Rect, g: &Kumpulan, pt: &dyn Fn([f64; 2]) -> Pos2, skala: f64, dipakai: &mut Vec<(f32, f32, f32)>, kursor: Option<Pos2>) -> Option<String> {
        let pj = self.proj.clone()?;
        let on = self.ds_on_log();
        let (cl, cr) = (self.pn.lg.kiri.clone(), self.pn.lg.kanan.clone());
        let ga = oreworks::ekspor::interval_aktif(&pj, &|i| on[i], |d| &d.geo);
        let butuh_as = cl == AS || cr == AS || kursor.is_some();
        let asv = if butuh_as { oreworks::ekspor::interval_aktif(&pj, &|i| on[i], |d| &d.ael) } else { Vec::new() };
        let gmap: HashMap<&str, &Vec<Iv>> = ga.iter().map(|(k, v)| (*k, *v)).collect();
        let amap: HashMap<&str, &Vec<Iv>> = asv.iter().map(|(k, v)| (*k, *v)).collect();
        let f10 = egui::FontId::proportional(10.0);
        let mut hover: Option<String> = None;
        let lgs = &self.pn.lg;
        if !cl.is_empty() || !cr.is_empty() {
            let pl = (!cl.is_empty() && cl != AS).then(|| lg::pal(&ga, &cl, 0));
            let pr = (!cr.is_empty() && cr != AS).then(|| lg::pal(&ga, &cr, if cr == cl { 0 } else { 5 }));
            let warna_dari = |pal: &Vec<(String, [u8; 3])>, v: &str| pal.iter().find(|(k, _)| k == v).map(|x| x.1).unwrap_or([140, 140, 140]);
            let w2 = if lgs.lebar > 0 { lgs.lebar as f32 } else { (skala * 0.9).clamp(3.0, 7.0) as f32 };
            let gap = 2.5f32;
            let dom = [pl.as_ref().and_then(|x| x.first()).map(|x| x.0.clone()), pr.as_ref().and_then(|x| x.first()).map(|x| x.0.clone())];
            let mut seen: [Vec<(String, [u8; 3])>; 2] = [Vec::new(), Vec::new()];
            let mut last: HashMap<(usize, usize), String> = HashMap::new();
            struct Calon {
                tx: String,
                v: String,
                k: usize,
                sg: f32,
                ax: f32,
                ay: f32,
                as_: bool,
                nv: f64,
            }
            let mut cand: Vec<Calon> = Vec::new();
            let mut n = 0usize;
            let mut terdekat: Option<(f32, usize, f32)> = None;
            for (si, s) in g.log.iter().enumerate() {
                let (mut a, mut b) = (pt(s.p0), pt(s.p1));
                let (mut d0, mut d1) = (s.d0, s.d1);
                if a.y > b.y {
                    std::mem::swap(&mut a, &mut b);
                    std::mem::swap(&mut d0, &mut d1);
                }
                let l2 = (b - a).length();
                if l2 < 0.3 {
                    continue;
                }
                let nv = egui::vec2(-(b.y - a.y) / l2, (b.x - a.x) / l2);
                n += 1;
                let id = g.id_lubang[s.lubang].as_str();
                let dm = (s.d0 + s.d1) / 2.0;
                if let Some(k) = kursor {
                    let ab = b - a;
                    let t = (((k - a).dot(ab)) / ab.length_sq()).clamp(0.0, 1.0);
                    let d = (a + ab * t - k).length();
                    if d < terdekat.map(|x| x.0).unwrap_or(7.0) {
                        terdekat = Some((d, si, t));
                    }
                }
                let _ = (d0, d1);
                for (k, col, pal, sg) in [(0usize, &cl, &pl, -1.0f32), (1, &cr, &pr, 1.0)] {
                    if col.is_empty() {
                        continue;
                    }
                    let (v, c, nilai) = if col == AS {
                        let x = lg::nilai_au(amap.get(id).copied(), dm);
                        if x.is_finite() {
                            (lg::ufmt(x), lg::ucol(x), x)
                        } else {
                            (String::new(), [224, 224, 224], f64::NAN)
                        }
                    } else {
                        let v = lg::kode(gmap.get(id).copied(), dm, col);
                        let c = if v.is_empty() { [224, 224, 224] } else { warna_dari(pal.as_ref().unwrap(), &v) };
                        (v, c, f64::NAN)
                    };
                    let o = sg * (gap + w2 / 2.0 + 1.2);
                    p.line_segment([a + nv * o, b + nv * o], Stroke::new(w2, c32(c)));
                    if !v.is_empty() && col != AS && !seen[k].iter().any(|x| x.0 == v) {
                        seen[k].push((v.clone(), c));
                    }
                    if lgs.label != ModeLabel::Mati && !v.is_empty() {
                        let key = (s.lubang, k);
                        if last.get(&key) != Some(&v) {
                            last.insert(key, v.clone());
                            cand.push(Calon { tx: lg::ringkas(&v), v, k, sg, ax: a.x + nv.x * o, ay: a.y, as_: col == AS, nv: nilai });
                        }
                    }
                }
            }
            // label kode / nilai: sesudah semua pita, berprioritas, cek tabrakan dengan Hole ID & label lain
            let kd = lgs.kadar;
            let mut c2: Vec<(f64, Calon)> = cand
                .into_iter()
                .filter(|c| lgs.label == ModeLabel::Semua || if c.as_ { !kd && c.nv.is_finite() && c.nv >= AU_CUT } else { Some(&c.v) != dom[c.k].as_ref() })
                .map(|c| (if c.as_ { 2.0 + c.nv.max(1e-6).log10() } else { 1.0 }, c))
                .collect();
            c2.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
            let kena = |lx: f32, ly: f32, tw: f32, used: &Vec<(f32, f32, f32)>| {
                lx < rect.left() || lx + tw > rect.right() || ly - 9.0 < rect.top() || ly > rect.bottom() || used.iter().any(|r| lx - 2.0 < r.0 + r.2 && lx + tw + 2.0 > r.0 && ly - 11.0 < r.1 && ly + 2.0 > r.1 - 9.0)
            };
            for (_, c) in &c2 {
                let warna = if c.as_ { Color32::from_rgb(0x1b, 0x2a, 0x4e) } else { Color32::from_rgb(0x33, 0x33, 0x33) };
                let gl = p.layout_no_wrap(c.tx.clone(), f10.clone(), warna);
                let tw = gl.size().x;
                let gx = 2.0;
                let mut ok = None;
                for dy in [0.0, 11.0, -11.0, 22.0] {
                    let lx = if c.sg < 0.0 { c.ax - w2 - tw - gx } else { c.ax + w2 + gx };
                    let ly = c.ay + 4.0 + dy;
                    if !kena(lx, ly, tw, dipakai) {
                        ok = Some((lx, ly));
                        break;
                    }
                }
                let Some((lx, ly)) = ok else { continue };
                dipakai.push((lx, ly, tw));
                tema::teks_halo(p, Pos2::new(lx, ly), egui::Align2::LEFT_BOTTOM, &c.tx, f10.clone(), warna);
            }
            // legenda kode
            let skala_as = || {
                let mid = (AU_LO * AU_HI).sqrt();
                vec![(format!("≤ {}", lg::ufmt(AU_LO)), lg::ucol(AU_LO)), (lg::ufmt(mid), lg::ucol(mid)), (format!("≥ {}", lg::ufmt(AU_HI)), lg::ucol(AU_HI))]
            };
            let mut rows: Vec<(String, Vec<(String, [u8; 3])>)> = Vec::new();
            if !cl.is_empty() {
                rows.push(if cl == AS { ("Au".into(), skala_as()) } else { (cl.clone(), seen[0].clone()) });
            }
            if !cr.is_empty() {
                rows.push(if cr == AS { ("Au".into(), skala_as()) } else { (cr.clone(), seen[1].clone()) });
            }
            let mut y = rect.bottom() - 60.0 - rows.len() as f32 * 14.0;
            let lebar_maks = rect.width() * 0.7;
            for (nm, it) in rows {
                if it.is_empty() {
                    continue;
                }
                let it: Vec<_> = it.into_iter().take(10).collect();
                let ukur = |t: &str| p.layout_no_wrap(t.to_string(), f10.clone(), Color32::BLACK).size().x;
                let kepala = format!("{nm}:");
                let mut tw = ukur(&kepala) + 10.0;
                for (v, _) in &it {
                    tw += ukur(v) + 18.0;
                }
                p.rect_filled(Rect::from_min_size(Pos2::new(rect.left() + 4.0, y - 10.0), egui::vec2(tw.min(lebar_maks), 14.0)), 0.0, Color32::from_rgba_unmultiplied(255, 255, 255, 230));
                let mut xx = rect.left() + 8.0;
                p.text(Pos2::new(xx, y + 2.0), egui::Align2::LEFT_BOTTOM, &kepala, f10.clone(), Color32::from_rgb(0x1f, 0x2d, 0x6b));
                xx += ukur(&kepala) + 6.0;
                for (v, c) in &it {
                    if xx > rect.left() + lebar_maks - 20.0 {
                        break;
                    }
                    p.rect_filled(Rect::from_min_size(Pos2::new(xx, y - 8.0), egui::vec2(9.0, 9.0)), 0.0, c32(*c));
                    xx += 11.0;
                    p.text(Pos2::new(xx, y + 2.0), egui::Align2::LEFT_BOTTOM, v, f10.clone(), Color32::from_rgb(0x33, 0x33, 0x33));
                    xx += ukur(v) + 7.0;
                }
                y += 14.0;
            }
            self.pn.lg.catatan = if n == 0 && !ga.is_empty() { "tidak ada lubang ber-geologi di slab ini".into() } else { String::new() };
            // hover: lubang · kedalaman · interval geologi · kadar
            if let Some((_, si, t)) = terdekat {
                let s = &g.log[si];
                let (a, b) = (pt(s.p0), pt(s.p1));
                let (d0, d1) = if a.y > b.y { (s.d1, s.d0) } else { (s.d0, s.d1) };
                let dep = d0 + (d1 - d0) * t as f64;
                let id = g.id_lubang[s.lubang].as_str();
                let mut txt = format!("{id} · {} m", oreworks::komposit::to_fixed_s(dep, 1));
                match lg::iv_pada(gmap.get(id).copied(), dep) {
                    Some(iv) => {
                        txt += &format!(" · {}–{} m", oreworks::bor::js_angka(iv.f), oreworks::bor::js_angka(iv.t));
                        for (k, v) in &iv.v {
                            let sv = oreworks::ekspor::js_str(v);
                            if !sv.trim().is_empty() {
                                txt += &format!(" · {k} {sv}");
                            }
                        }
                    }
                    None => txt += " · tanpa geologi",
                }
                if let Some(iv) = lg::iv_pada(amap.get(id).copied(), dep) {
                    let v = iv.v.get("Au").or_else(|| iv.v.values().next());
                    if let Some(v) = v.filter(|v| !v.is_null()) {
                        let x = oreworks::komposit::num(Some(v)).unwrap_or(f64::NAN);
                        txt += &format!(" · Au {}", lg::lokal_id(x));
                    }
                }
                hover = Some(txt);
            }
        } else {
            self.pn.lg.catatan.clear();
        }
        // label kadar tiap deret segmen berkadar sama (`lab`)
        let lgs = &self.pn.lg;
        if lgs.kadar {
            let min = if lgs.label == ModeLabel::Adaptif { AU_CUT } else { f64::NAN };
            let mut runs: Vec<&([f64; 2], f64)> = g.kadar.iter().filter(|r| !(r.1 < min)).collect();
            runs.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
            let fz = 9.0f32;
            let hh = (fz + 4.0).round();
            let font = egui::FontId::proportional(fz);
            let mut occ: Vec<[f32; 4]> = dipakai.iter().map(|r| [r.0 - 2.0, r.1 - 11.0, r.0 + r.2 + 2.0, r.1 + 2.0]).collect();
            let mut n = 0;
            for r in &runs {
                let c = pt(r.0);
                if !rect.contains(c) {
                    continue;
                }
                let t = lg::fmt_kadar(r.1);
                let gl = p.layout_no_wrap(t.clone(), font.clone(), Color32::BLACK);
                let tw = gl.size().x + 2.0;
                let x0 = c.x + 6.0;
                let bx = [x0, c.y - hh / 2.0, x0 + tw, c.y + hh / 2.0];
                if bx[2] > rect.right() || occ.iter().any(|o| bx[0] < o[2] && bx[2] > o[0] && bx[1] < o[3] && bx[3] > o[1]) {
                    continue;
                }
                occ.push(bx);
                dipakai.push((bx[0], bx[3] - 1.0, tw));
                n += 1;
                tema::teks_halo(p, Pos2::new(bx[0] + 1.0, (bx[1] + bx[3]) / 2.0 + 0.5), egui::Align2::LEFT_CENTER, &t, font.clone(), Color32::from_rgb(0x1d, 0x24, 0x33));
            }
            self.pn.lg.n_kadar = (n, runs.len());
        } else {
            self.pn.lg.n_kadar = (0, 0);
        }
        hover
    }
}
