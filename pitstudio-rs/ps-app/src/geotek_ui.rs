//! Jendela Desain › Geoteknik per bench / RL (a62 Pit Studio HTML): tabel satu baris per bench (RL lantai → crest) dengan
//! Tipe berm (ikut pola / Standar / Catch / Tanpa), Zona (nilai zona geoteknik tanpa poligon), Muka ° dan Berm m sendiri.
//! Baris disimpan di `ovr` project (format HTML `{z0,z1,A,B,N,_B,bench:true,bt,zn}`; kosong = kunci dihilangkan = NaN).
//! Mesin pemakainya (`prmAt` / `pB` / `offS` a62) di `ps_core::desain::bangkit`, paritas `tests/geotek_paritas.rs`.

use super::*;
use serde_json::{Map, Value, json};

pub(super) fn num(v: Option<&Value>) -> f64 {
    match v {
        Some(Value::Number(n)) => n.as_f64().unwrap_or(f64::NAN),
        Some(Value::String(s)) => s.trim().replace(',', ".").parse().unwrap_or(f64::NAN),
        _ => f64::NAN,
    }
}

/// `pB` project (berm umum), bawaan 4.
fn berm_umum(pj: &Value) -> f64 {
    let b = num(pj["prm"].get("pB"));
    if b == 0.0 || b.is_nan() { 4.0 } else { b }
}

/// `gbB`: lebar berm menurut tipe (Standar = berm umum, Catch = maks(2 × berm umum, 8 m), Tanpa = 0).
pub(super) fn gb_b(pj: &Value, bt: &str) -> f64 {
    let b = berm_umum(pj);
    let g = pj["gbh"].as_array().map(|a| [num(a.first()), num(a.get(1))]);
    match (bt, g) {
        ("std", Some(g)) => return g[0],
        ("catch", Some(g)) => return g[1],
        _ => {}
    }
    match bt {
        "std" => b,
        "catch" => (b * 2.0).max(8.0),
        "none" => 0.0,
        _ => f64::NAN,
    }
}

/// `gbRange`: lantai desain (BASE.z, selain itu RL string terendah) → puncak topografi, dibatasi puncak desain + 1 bench.
pub(super) fn rentang(pj: &Value, zt_topo: f64, s_z: &[f64]) -> Option<(f64, f64, f64)> {
    let h = {
        let v = num(pj["prm"].get("pH"));
        if v > 0.0 { v } else { 5.0 }
    };
    let mut zb = num(pj["base"].get("z"));
    if !zb.is_finite() {
        zb = s_z.iter().copied().filter(|z| z.is_finite()).fold(f64::INFINITY, f64::min);
    }
    let mut zt = zt_topo;
    let m = s_z.iter().copied().filter(|z| z.is_finite()).fold(-1e18, f64::max);
    if m > -1e17 {
        zt = if zt.is_finite() { zt.min(m + h) } else { m + h };
    }
    (zb.is_finite() && zt.is_finite()).then_some((zb, zt, h))
}

/// `gbFill`: baris per bench baru dari lantai sampai puncak; isian baris lama (RL lantai sama) dipertahankan.
pub(super) fn isi_daftar(pj: &mut Value, zb: f64, zt: f64, h: f64) {
    let lama: Vec<Value> = pj["ovr"].as_array().cloned().unwrap_or_default();
    let mut simpan: Vec<(i64, Value)> = Vec::new();
    let mut o: Vec<Value> = Vec::new();
    for r in lama {
        if r["bench"].as_bool() == Some(true) {
            simpan.push(((num(r.get("z0")) * 100.0).round() as i64, r));
        } else {
            o.push(r);
        }
    }
    let mut z = zb;
    while z < zt + h - 1e-6 {
        let k = (z * 100.0).round() as i64;
        let mut r = simpan.iter().find(|q| q.0 == k).map(|q| q.1.clone()).unwrap_or_else(|| json!({"bench": true, "bt": "", "zn": ""}));
        r["z0"] = json!(z);
        r["z1"] = json!(z + h);
        o.push(r);
        z += h;
    }
    pj["ovr"] = Value::Array(o);
}

/// Setelah baris diubah: B = gbB(tipe), N = 1 bila bertipe (seperti handler tabel HTML).
fn rapikan(pj: &Value, r: &mut Map<String, Value>) {
    let bt = r.get("bt").and_then(Value::as_str).unwrap_or("").to_string();
    let b = gb_b(pj, &bt);
    if b.is_finite() {
        r.insert("B".into(), json!(b));
    } else {
        r.remove("B");
    }
    if bt.is_empty() {
        r.remove("N");
    } else {
        r.insert("N".into(), json!(1));
    }
}

#[derive(Default)]
pub struct GtUi {
    pub buka: bool,
    /// teks isian yang sedang diketik: (indeks ovr, kolom) → teks
    ketik: Ketik,
}

impl App {
    fn gt_rentang(&mut self) -> Option<(f64, f64, f64)> {
        self.lapbm_permukaan();
        let pj = self.pit.as_ref()?;
        let zt = self.lap_bm.topo.as_ref().map_or(f64::NAN, |s| s.raster.z.iter().filter(|z| !z.is_nan()).fold(f32::MIN, |m, &z| m.max(z)) as f64);
        let zt = if zt < -1e30 { f64::NAN } else { zt };
        let s_z: Vec<f64> = self.pf.hasil.as_ref().map_or(Vec::new(), |h| h.hasil.s.iter().map(|q| q.z).collect());
        rentang(pj, zt, &s_z)
    }

    pub(super) fn jendela_geotek(&mut self, ctx: &egui::Context) {
        if !self.gt.buka {
            return;
        }
        let mut buka = true;
        let (mut isi, mut kosong) = (false, false);
        let mut ubah: Vec<(usize, &'static str, Value)> = Vec::new();
        let mut gbh = None;
        let (mut tambah, mut hapus) = (false, None);
        let Some(pj) = self.pit.clone() else {
            self.gt.buka = false;
            return;
        };
        let zona: Vec<String> = pj["sect"].as_array().map_or(Vec::new(), |a| a.iter().filter_map(|s| s["nm"].as_str().map(String::from)).collect());
        let ovr: Vec<Value> = pj["ovr"].as_array().cloned().unwrap_or_default();
        let mut baris: Vec<usize> = (0..ovr.len()).filter(|&i| ovr[i]["bench"].as_bool() == Some(true)).collect();
        baris.sort_by(|&a, &b| num(ovr[b].get("z0")).partial_cmp(&num(ovr[a].get("z0"))).unwrap_or(std::cmp::Ordering::Equal));
        let pa = {
            let v = num(pj["prm"].get("pA"));
            if v > 0.0 { v } else { 68.0 }
        };
        egui::Window::new(t("Geoteknik per bench / RL"))
            .id(egui::Id::unique("geotek"))
            .title_bar(false)
            .default_width(560.0)
            .default_pos(self.rect_3d.left_top() + Vec2::new(40.0, 60.0))
            .frame(Frame::window(&ctx.global_style()).inner_margin(0).fill(panel()))
            .show(ctx, |ui| {
                Frame::new().fill(navy()).inner_margin(Margin::symmetric(10, 6)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(format!("{} › {}", t("Desain"), t("Geoteknik per bench / RL"))).color(menu_tx()).strong());
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.button("✕").clicked() {
                                buka = false;
                            }
                        });
                    });
                });
                Frame::new().inner_margin(Margin::symmetric(10, 8)).show(ui, |ui| {
                    ui.small(RichText::new(t("Satu baris = satu bench (RL lantai → RL crest). Kosong = ikut zona poligon / umum. Zona = pakai nilai zona geoteknik untuk seluruh bench tanpa poligon.")).color(redup()));
                    ui.horizontal(|ui| {
                        let mut g = [gb_b(&pj, "std"), gb_b(&pj, "catch")];
                        let mut u = false;
                        for (k, nm) in [t("Berm Standar"), t("Catch")].into_iter().enumerate() {
                            ui.label(nm);
                            u |= ui.add(egui::DragValue::new(&mut g[k]).speed(0.1).range(0.0..=100.0).max_decimals(2).suffix(" m")).changed();
                        }
                        if u {
                            gbh = Some(json!(g));
                        }
                        if ui.add_enabled(pj["gbh"].is_array(), egui::Button::new(t("Bawaan")).small()).on_hover_text(t("Standar = berm umum, Catch = 2 × berm umum (minimal 8 m)")).clicked() {
                            gbh = Some(Value::Null);
                        }
                    });
                    ui.horizontal(|ui| {
                        isi = ui.button(format!("↻ {}", t("Isi daftar bench"))).clicked();
                        kosong = ui.add_enabled(!baris.is_empty(), egui::Button::new(t("Kosongkan"))).on_hover_text(t("Hapus semua baris per bench")).clicked();
                    });
                    egui::CollapsingHeader::new(tr!("Per rentang RL ({})", ovr.len() - baris.len())).id_salt("gt_rtg").default_open(ovr.len() > baris.len()).show(ui, |ui| {
                        egui::Grid::new("gt_rentang").num_columns(6).spacing([8.0, 3.0]).show(ui, |ui| {
                            for h in [t("RL dari"), t("sampai"), t("Muka °"), t("Berm m"), t("tiap N bench"), ""] {
                                ui.label(RichText::new(h).strong().small());
                            }
                            ui.end_row();
                            for i in (0..ovr.len()).filter(|i| !baris.contains(i)) {
                                for kol in ["z0", "z1", "A", "B", "N"] {
                                    gt_isian(ui, &mut self.gt.ketik, &mut ubah, (i, kol), num(ovr[i].get(kol)));
                                }
                                if ui.small_button("✕").on_hover_text(t("Hapus")).clicked() {
                                    hapus = Some(i);
                                }
                                ui.end_row();
                            }
                        });
                        tambah = ui.button(t("+ rentang RL")).clicked();
                    });
                    self.zn_panel(ui);
                    if baris.is_empty() {
                        ui.label(RichText::new(t("Belum ada daftar bench. Klik Isi daftar bench (dari lantai desain sampai puncak topografi).")).color(redup()));
                        return;
                    }
                    egui::ScrollArea::vertical().max_height(420.0).show(ui, |ui| {
                        egui::Grid::new("gt_tabel").striped(true).num_columns(6).spacing([8.0, 3.0]).show(ui, |ui| {
                            for h in ["Bench RL", "Tipe berm", "Zona", "Muka °", "Berm m", "Hasil"] {
                                ui.label(RichText::new(t(h)).strong().small());
                            }
                            ui.end_row();
                            for &i in &baris {
                                let r = &ovr[i];
                                let (z0, z1) = (num(r.get("z0")), num(r.get("z1")));
                                let bt = r["bt"].as_str().unwrap_or("").to_string();
                                let zn = r["zn"].as_str().unwrap_or("").to_string();
                                let diubah = !bt.is_empty() || !zn.is_empty() || num(r.get("A")).is_finite() || num(r.get("_B")).is_finite();
                                let lb = RichText::new(format!("{:.0}–{:.0}", z0, z1));
                                ui.label(if diubah { lb.strong().color(pri()) } else { lb });
                                let nm_bt = |v: &str| match v {
                                    "std" => t("Standar"),
                                    "catch" => t("Catch"),
                                    "none" => t("Tanpa"),
                                    _ => t("ikut pola"),
                                };
                                let mut b2 = bt.clone();
                                egui::ComboBox::from_id_salt(("gt_bt", i)).width(84.0).selected_text(nm_bt(&b2)).show_ui(ui, |ui| {
                                    for v in ["", "std", "catch", "none"] {
                                        ui.selectable_value(&mut b2, v.to_string(), nm_bt(v));
                                    }
                                });
                                if b2 != bt {
                                    ubah.push((i, "bt", json!(b2)));
                                }
                                let mut z2 = zn.clone();
                                egui::ComboBox::from_id_salt(("gt_zn", i)).width(110.0).selected_text(if z2.is_empty() { "—".to_string() } else { z2.clone() }).show_ui(ui, |ui| {
                                    ui.selectable_value(&mut z2, String::new(), "—");
                                    for n in &zona {
                                        ui.selectable_value(&mut z2, n.clone(), n);
                                    }
                                });
                                if z2 != zn {
                                    ubah.push((i, "zn", json!(z2)));
                                }
                                for (kol, aktif) in [("A", true), ("_B", !bt.is_empty() && bt != "none")] {
                                    let v = num(r.get(kol));
                                    let slot = self.gt.ketik.iter().position(|q| q.0 == (i, kol));
                                    let mut s = slot.map_or_else(|| if v.is_finite() { angka(v, 1) } else { String::new() }, |k| self.gt.ketik[k].1.clone());
                                    let hint = if kol == "_B" && aktif { angka(gb_b(&pj, &bt), 1) } else { String::new() };
                                    let re = ui.add_enabled(aktif, egui::TextEdit::singleline(&mut s).desired_width(44.0).hint_text(hint));
                                    if re.changed() {
                                        match slot {
                                            Some(k) => self.gt.ketik[k].1 = s.clone(),
                                            None => self.gt.ketik.push(((i, kol), s.clone())),
                                        }
                                    }
                                    if re.lost_focus() {
                                        let p = s.trim().replace('.', "").replace(',', ".");
                                        let p = if s.contains(',') { p } else { s.trim().to_string() };
                                        ubah.push((i, kol, p.parse::<f64>().ok().filter(|x| x.is_finite()).map_or(Value::Null, |x| json!(x))));
                                        self.gt.ketik.retain(|q| q.0 != (i, kol));
                                    }
                                }
                                // nilai yang dipakai: muka bench (sendiri → zona → umum) · berm crest (tipe / Berm m / zona)
                                let sz = pj["sect"].as_array().and_then(|a| a.iter().find(|s| !zn.is_empty() && s["nm"].as_str() == Some(zn.as_str())));
                                let a = [num(r.get("A")), sz.map_or(f64::NAN, |s| num(s.get("A")))].into_iter().find(|v| v.is_finite() && *v > 0.0).unwrap_or(pa);
                                let b = if !bt.is_empty() {
                                    if bt == "none" { 0.0 } else { Some(num(r.get("_B"))).filter(|v| v.is_finite() && *v >= 0.0).unwrap_or(gb_b(&pj, &bt)) }
                                } else {
                                    sz.map_or(f64::NAN, |s| num(s.get("B")))
                                };
                                ui.label(RichText::new(format!("{:.0}° {}", a, if b.is_finite() { if b > 0.0 { format!("B {}", angka(b, 1)) } else { "—".into() } } else { t("ikut pola").to_string() })).small().color(redup()));
                                ui.end_row();
                            }
                        });
                    });
                    let n = baris.iter().filter(|&&i| {
                        let r = &ovr[i];
                        !r["bt"].as_str().unwrap_or("").is_empty() || !r["zn"].as_str().unwrap_or("").is_empty() || num(r.get("A")).is_finite() || num(r.get("_B")).is_finite()
                    }).count();
                    ui.small(tr!("{} bench · {} diubah · klik Buat pit / perbarui desain untuk menerapkan.", baris.len(), n));
                });
            });
        if !buka {
            self.gt.buka = false;
        }
        if isi {
            match self.gt_rentang() {
                Some((zb, zt, h)) => {
                    if let Some(pj) = self.pit.as_mut() {
                        isi_daftar(pj, zb, zt, h);
                    }
                }
                None => self.pesan = t("Butuh lantai desain (bentuk awal / pit) dan topografi untuk membuat daftar bench.").into(),
            }
        }
        if let (Some(g), Some(pj)) = (gbh, self.pit.as_mut()) {
            if g.is_null() {
                pj.as_object_mut().map(|o| o.remove("gbh"));
            } else {
                pj["gbh"] = g;
            }
            // `B` baris bench = lebar menurut tipe (ikut tersimpan seperti HTML)
            let salin = pj.clone();
            pj["ovr"].as_array_mut().into_iter().flatten().filter(|r| r["bench"].as_bool() == Some(true)).filter_map(Value::as_object_mut).for_each(|r| rapikan(&salin, r));
        }
        if tambah && let Some(pj) = self.pit.as_mut() {
            // sama seperti HTML: mulai dari lantai desain, 30 m, muka 55°
            let z = num(pj["base"].get("z"));
            let mut r = json!({"A": 55});
            if z.is_finite() {
                (r["z0"], r["z1"]) = (json!(z), json!(z + 30.0));
            }
            match pj["ovr"].as_array_mut() {
                Some(a) => a.push(r),
                None => pj["ovr"] = json!([r]),
            }
        }
        if let (Some(i), Some(a)) = (hapus, self.pit.as_mut().and_then(|p| p["ovr"].as_array_mut())) {
            a.remove(i);
            self.gt.ketik.clear();
        }
        if kosong && let Some(pj) = self.pit.as_mut() {
            let o: Vec<Value> = pj["ovr"].as_array().cloned().unwrap_or_default().into_iter().filter(|r| r["bench"].as_bool() != Some(true)).collect();
            pj["ovr"] = Value::Array(o);
        }
        if !ubah.is_empty() && let Some(pj) = self.pit.as_mut() {
            let salin = pj.clone();
            for (i, k, v) in ubah {
                if let Some(r) = pj["ovr"].get_mut(i).and_then(Value::as_object_mut) {
                    if v.is_null() {
                        r.remove(k);
                    } else {
                        r.insert(k.into(), v);
                    }
                    if r.get("bench").and_then(Value::as_bool) == Some(true) {
                        rapikan(&salin, r);
                    }
                }
            }
        }
    }
}

pub(super) type Ketik = Vec<((usize, &'static str), String)>;
/// satu sel angka tabel rentang RL (kosong = kunci dihapus)
pub(super) fn gt_isian(ui: &mut egui::Ui, ketik: &mut Ketik, ubah: &mut Vec<(usize, &'static str, Value)>, k: (usize, &'static str), v: f64) {
    let slot = ketik.iter().position(|q| q.0 == k);
    let mut s = slot.map_or_else(|| if v.is_finite() { v.to_string() } else { String::new() }, |j| ketik[j].1.clone());
    let r = ui.push_id(k, |ui| ui.add(egui::TextEdit::singleline(&mut s).desired_width(52.0))).inner;
    if r.changed() {
        match slot {
            Some(j) => ketik[j].1 = s.clone(),
            None => ketik.push((k, s.clone())),
        }
    }
    if r.lost_focus() && slot.is_some() {
        ubah.push((k.0, k.1, s.trim().replace(',', ".").parse::<f64>().ok().filter(|x| x.is_finite()).map_or(Value::Null, |x| json!(x))));
        ketik.retain(|q| q.0 != k);
    }
}

#[cfg(test)]
mod uji {
    use super::*;

    /// gbFill pada demo K = daftar HTML (kunci data/geotek skenario isi_saja: 27 bench, 240–245 … 370–375 m)
    #[test]
    fn isi_daftar_sama_dengan_html() {
        let html: Vec<(f64, f64)> = (0..27).map(|i| (240.0 + 5.0 * i as f64, 245.0 + 5.0 * i as f64)).collect();
        let mut pj = json!({"prm": {"pH": "5", "pB": "4"}, "base": {"z": 240}, "ovr": [{"z0": 300, "z1": 305, "bench": true, "bt": "catch", "zn": ""}, {"z0": 200, "z1": 260, "A": 50}]});
        let (zb, zt, h) = rentang(&pj, 400.0, &[240.0, 360.0, 365.0]).unwrap();
        assert_eq!((zb, zt, h), (240.0, 370.0, 5.0));
        isi_daftar(&mut pj, zb, zt, h);
        let o = pj["ovr"].as_array().unwrap();
        let r: Vec<(f64, f64)> = o.iter().filter(|r| r["bench"] == json!(true)).map(|r| (num(r.get("z0")), num(r.get("z1")))).collect();
        assert_eq!(r, html);
        // baris rentang RL dipertahankan, isian bench lama (RL 300) tetap
        assert_eq!(o[0]["A"], json!(50));
        assert!(o.iter().any(|r| r["z0"] == json!(300.0) && r["bt"] == json!("catch")));
    }

    #[test]
    fn tipe_berm_mengisi_b_dan_n() {
        let pj = json!({"prm": {"pB": "3"}});
        let mut r = json!({"bt": "catch"}).as_object().unwrap().clone();
        rapikan(&pj, &mut r);
        assert_eq!((r["B"].as_f64(), r["N"].as_i64()), (Some(8.0), Some(1)));
        r.insert("bt".into(), json!(""));
        rapikan(&pj, &mut r);
        assert!(!r.contains_key("B") && !r.contains_key("N"));
    }
}
