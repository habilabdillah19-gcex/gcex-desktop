//! Zona geoteknik (a9 `SECT`: poligon dengan sudut / berm / tiap N bench / rentang RL sendiri), profil geoteknik yang dipakai
//! ulang (a10 `gp*`), dan sorot kontur RL (a3 `topoHL`). Zona tersimpan di `sect` project; profil di `PitStudio_geotek.json`
//! di samping .exe.
use super::*;
use serde_json::{Map, Value, json};

#[derive(Default)]
pub struct ZonaUi {
    /// zona disembunyikan di 3D (lapisan "Zona geoteknik")
    pub sembunyi: bool,
    ketik: geotek_ui::Ketik,
    ketik_az: geotek_ui::Ketik,
    ketik_tr: geotek_ui::Ketik,
    /// kontur topografi yang disorot (RL) dan garisnya
    pub rl: Option<f64>,
    pub garis: Vec<Vec<[f64; 3]>>,
    pub teks: String,
    nama: String,
    pakai: String,
    profil: Option<Map<String, Value>>,
}

const UNGU: Color32 = Color32::from_rgb(0xae, 0x3e, 0xc9);
/// isian profil: kunci di `prm` project, dan yang berada di akar project
const GPK: [&str; 7] = ["pH", "pA", "pB", "pN", "pF", "pO", "pFA"];
const GPK_AKAR: [&str; 4] = ["psm", "psb", "ptf", "cor"];

fn berkas_profil() -> Option<std::path::PathBuf> {
    std::env::current_exe().ok().map(|p| p.with_file_name("PitStudio_geotek.json"))
}

pub(super) fn zona_baru(nm: &str, ring: &[[f64; 2]]) -> Value {
    // isian kosong = kunci tidak ditulis: HTML membaca `null` sebagai 0
    json!({"nm": nm, "ring": ring})
}

/// poligon tertutup (jarak ujung ≤ 1 m, ≥ 4 titik) dari berkas string → zona "<nama> n"
fn zona_impor(l: &[Vec<[f64; 3]>], nama: &str) -> Vec<Value> {
    l.iter()
        .filter(|q| q.len() >= 4 && (q[0][0] - q[q.len() - 1][0]).hypot(q[0][1] - q[q.len() - 1][1]) <= 1.0)
        .enumerate()
        .map(|(i, q)| zona_baru(&format!("{nama} {}", i + 1), &q[..q.len() - 1].iter().map(|p| [p[0], p[1]]).collect::<Vec<_>>()))
        .collect()
}

/// `gpCur`: parameter lereng, aturan RL, dan zona project menjadi profil
fn profil_dari(pj: &Value) -> Value {
    let ambil = |o: &Value, k: &[&str]| k.iter().filter(|k| !o[**k].is_null()).map(|k| (k.to_string(), o[*k].clone())).collect::<Map<_, _>>();
    json!({"p": ambil(&pj["prm"], &GPK), "akar": ambil(pj, &GPK_AKAR), "ovr": pj["ovr"].as_array().cloned().unwrap_or_default(), "gbh": pj["gbh"], "sec": pj["sect"].as_array().cloned().unwrap_or_default(), "saz": pj["saz"].as_array().cloned().unwrap_or_default(), "sazl": pj["sazl"]})
}

/// `gpApply`
fn profil_pasang(pj: &mut Value, g: &Value) {
    for (k, v) in g["p"].as_object().into_iter().flatten() {
        pj["prm"][k] = v.clone();
    }
    for (k, v) in g["akar"].as_object().into_iter().flatten() {
        pj[k] = v.clone();
    }
    (pj["ovr"], pj["sect"]) = (g["ovr"].clone(), g["sec"].clone());
    for (k, ada) in [("gbh", g["gbh"].is_array()), ("saz", g["saz"].as_array().is_some_and(|a| !a.is_empty())), ("sazl", g["sazl"].is_number())] {
        match ada {
            true => pj[k] = g[k].clone(),
            false => drop(pj.as_object_mut().map(|o| o.remove(k))),
        }
    }
}

/// string topografi datar (beda RL ≤ 5 cm) pada RL `z`, dibulatkan ke cm (`topoLevels`)
fn kontur_rl<'a>(l: impl Iterator<Item = &'a Vec<[f64; 3]>>, z: f64) -> Vec<Vec<[f64; 3]>> {
    l.filter(|q| {
        let (a, b) = q.iter().fold((1e9f64, -1e9f64), |(a, b), p| (a.min(p[2]), b.max(p[2])));
        q.len() > 1 && b - a <= 0.05 && ((a * 100.0).round() - (z * 100.0).round()).abs() < 0.5
    })
    .cloned()
    .collect()
}

/// sektor / zona pertama: transisi bawaan 20 m (project lama tanpa keduanya tetap berbatas tegas)
fn transisi_bawaan(pj: &mut Value) {
    let kosong = |k: &str| pj[k].as_array().is_none_or(|a| a.is_empty());
    if kosong("saz") && kosong("sect") && !pj["sazl"].as_f64().is_some_and(|v| v > 0.0) {
        pj["sazl"] = json!(20);
    }
}

/// sektor azimut baru: 90° setelah sektor terakhir
fn sektor_baru(pj: &mut Value) {
    transisi_bawaan(pj);
    if !pj["saz"].is_array() {
        pj["saz"] = json!([]);
    }
    let a = pj["saz"].as_array_mut().unwrap();
    let m = a.last().and_then(|s| s["az1"].as_f64()).unwrap_or(0.0);
    a.push(json!({"nm": format!("{} {}", t("Sektor"), a.len() + 1), "az0": m, "az1": (m + 90.0) % 360.0}));
}

impl App {
    /// lereng menurut azimut (`azRender` a115)
    fn az_panel(&mut self, ui: &mut egui::Ui) {
        let Some(pj) = self.pit.clone() else { return };
        let saz: Vec<Value> = pj["saz"].as_array().cloned().unwrap_or_default();
        let (mut ubah, mut ubah_tr, mut hapus, mut tambah, mut csv) = (Vec::new(), Vec::new(), None, false, false);
        egui::CollapsingHeader::new(tr!("Lereng menurut azimut ({})", saz.len())).id_salt("gt_az").default_open(!saz.is_empty()).show(ui, |ui| {
            ui.small(RichText::new(t("Azimut = arah hadap dinding, searah jarum jam dari utara: 0° = menghadap utara (dinding sisi selatan pit), 90° = menghadap timur (dinding sisi barat). 315 sampai 45 = melewati utara. Kolom kosong ikut nilai umum.")).color(redup()));
            if !saz.is_empty() {
                let ira = self.az_konteks().map(|k| ps_core::desain::azimut::antar_ramp_sektor(&k)).unwrap_or_default();
                egui::Grid::new("gt_az_g").num_columns(9).spacing([8.0, 3.0]).show(ui, |ui| {
                    for h in [t("Nama"), t("Azimut dari"), t("sampai"), t("Muka °"), t("Berm m"), t("RL dari"), t("sampai"), t("Antar-ramp °"), ""] {
                        ui.label(RichText::new(h).strong().small());
                    }
                    ui.end_row();
                    for (i, z) in saz.iter().enumerate() {
                        let mut nm = z["nm"].as_str().unwrap_or("").to_string();
                        if ui.add_sized([110.0, 20.0], egui::TextEdit::singleline(&mut nm).id_salt(("az_nm", i))).changed() {
                            ubah.push((i, "nm", json!(nm)));
                        }
                        for k in ["az0", "az1", "A", "B", "z0", "z1"] {
                            geotek_ui::gt_isian(ui, &mut self.zn.ketik_az, &mut ubah, (i, k), geotek_ui::num(z.get(k)));
                        }
                        ui.label(ira.get(i).map_or(String::new(), |v| angka(*v, 1))).on_hover_text(t("Sudut antar-ramp rencana: tinggi / (muka + berm), tanpa jalan"));
                        if ui.small_button("✕").on_hover_text(t("Hapus")).clicked() {
                            hapus = Some(i);
                        }
                        ui.end_row();
                    }
                });
            }
            ui.horizontal(|ui| {
                tambah = ui.button(t("+ sektor azimut")).clicked();
                csv = ui.button(format!("⇩ {}", t("Tabel lereng per sektor (.csv)"))).on_hover_text(t("Nilai rencana tiap aturan dan overall slope terukur dari pit yang tampil")).clicked();
            });
        });
        ui.horizontal(|ui| {
            ui.label(t("Transisi antarsektor / antarzona")).on_hover_text(t("Peralihan sudut dan berm di antara dua sektor / zona, diukur sepanjang dinding. Seluruhnya di sisi yang lebih curam. 0 = batas tegas."));
            geotek_ui::gt_isian(ui, &mut self.zn.ketik_tr, &mut ubah_tr, (0, "sazl"), pj["sazl"].as_f64().unwrap_or(0.0));
            ui.label("m");
        });
        ui.small(RichText::new(t("Urutan nilai: umum → rentang RL → azimut → zona geoteknik → per bench. Yang lebih kanan menang; dalam satu daftar, baris paling bawah menang.")).color(redup()));
        if csv {
            self.az_ekspor(None);
        }
        if tambah {
            sektor_baru(self.zn_project());
        }
        let Some(pj) = self.pit.as_mut() else { return };
        for (_, k, v) in ubah_tr {
            pj[k] = json!(v.as_f64().unwrap_or(0.0).max(0.0));
        }
        let Some(a) = pj["saz"].as_array_mut() else { return };
        for (i, k, v) in ubah {
            let v = if matches!(k, "A" | "B") && v.as_f64().is_some_and(|x| x < 0.0) { Value::Null } else { v };
            if let Some(o) = a[i].as_object_mut() {
                if v.is_null() { drop(o.remove(k)) } else { drop(o.insert(k.into(), v)) }
            }
        }
        if let Some(i) = hapus {
            a.remove(i);
            self.zn.ketik_az.clear();
        }
    }

    /// parameter geoteknik project tanpa bagian besar
    fn az_konteks(&self) -> Result<ps_core::desain::Konteks, String> {
        self.psh_konteks()
    }

    /// `azcsv`: tabel lereng per sektor; `dir` = tanpa dialog (kait uji)
    pub(super) fn az_ekspor(&mut self, dir: Option<&std::path::Path>) {
        let k = match self.az_konteks() {
            Ok(k) => k,
            Err(e) => return self.pesan = format!("⚠ {e}"),
        };
        let p = self.pf.hasil.clone();
        // hasil Edit / pit impor: arah dinding terhadap lantai pit itu sendiri
        let edit = p.as_ref().is_some_and(|p| p.rapi.is_none());
        let isi = ps_core::desain::azimut::teks_csv(&k, p.as_deref(), edit);
        let nm = format!("{}_lereng_sektor_{}.csv", p.map_or("pit".into(), |p| p.awalan()), pit_ui::tanggal().1);
        let Some(path) = (match dir {
            Some(d) => Some(d.join(&nm)),
            None => rfd::FileDialog::new().add_filter("CSV", &["csv"]).set_file_name(&nm).save_file(),
        }) else {
            return;
        };
        self.pesan = match std::fs::write(&path, format!("\u{feff}{isi}")) {
            Ok(()) => tr!("Diekspor: {}", path.display()),
            Err(e) => tr!("⚠ Gagal mengekspor: {}", e),
        };
    }

    fn zn_project(&mut self) -> &mut Value {
        let pj = self.pit.get_or_insert_with(|| ps_core::proyek_pit::susun(None, t("Pit baru"), &[], None));
        if !pj["sect"].is_array() {
            pj["sect"] = json!([]);
        }
        pj
    }

    /// poligon zona selesai digambar
    pub(super) fn zn_dig(&mut self, pts: &[[f64; 3]]) {
        if pts.len() < 3 {
            self.pesan = t("Poligon minimal 3 titik.").into();
            return;
        }
        let r: Vec<[f64; 2]> = pts.iter().map(|p| [p[0], p[1]]).collect();
        transisi_bawaan(self.zn_project());
        let a = self.zn_project()["sect"].as_array_mut().unwrap();
        let nm = format!("{} {}", t("Zona"), a.len() + 1);
        a.push(zona_baru(&nm, &r));
        self.dig = Default::default();
        self.gt.buka = true;
        self.pesan = tr!("{} ditambahkan. Isi sudut / berm-nya, lalu Buat pit.", nm);
    }

    pub(super) fn zn_impor(&mut self, p: &std::path::Path) {
        let nama = p.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        match std::fs::read(p).map_err(|e| e.to_string()).and_then(|b| ps_core::berkas::baca_garis(&b, &nama)) {
            Err(e) => self.pesan = format!("⚠ {nama}: {e}"),
            Ok((l, _)) => {
                let mut z = zona_impor(&l, &p.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default());
                self.pesan = if z.is_empty() { format!("⚠ {nama}: {}", t("Tidak ada poligon tertutup di file ini.")) } else { tr!("{} zona geoteknik diimpor.", z.len()) };
                self.zn_project()["sect"].as_array_mut().unwrap().append(&mut z);
            }
        }
    }

    pub(super) fn zn_ada(&self) -> bool {
        self.pit.as_ref().and_then(|p| p["sect"].as_array()).is_some_and(|a| !a.is_empty())
    }

    /// daftar zona di jendela Geoteknik (`secRender`)
    pub(super) fn zn_panel(&mut self, ui: &mut egui::Ui) {
        self.az_panel(ui);
        let zona: Vec<Value> = self.pit.as_ref().and_then(|p| p["sect"].as_array()).cloned().unwrap_or_default();
        let (mut ubah, mut hapus, mut gambar, mut impor) = (Vec::new(), None, false, false);
        egui::CollapsingHeader::new(tr!("Zona geoteknik (poligon) ({})", zona.len())).id_salt("gt_zona").default_open(!zona.is_empty()).show(ui, |ui| {
            ui.small(RichText::new(t("Dinding di dalam poligon memakai sudut / berm sendiri, bisa dibatasi RL. Bila bertumpuk, zona paling bawah di daftar yang dipakai.")).color(redup()));
            egui::Grid::new("gt_zona_g").num_columns(7).spacing([8.0, 3.0]).show(ui, |ui| {
                if !zona.is_empty() {
                    for h in [t("Nama"), t("Muka °"), t("Berm m"), t("tiap N bench"), t("RL dari"), t("sampai"), ""] {
                        ui.label(RichText::new(h).strong().small());
                    }
                    ui.end_row();
                }
                for (i, z) in zona.iter().enumerate() {
                    let mut nm = z["nm"].as_str().unwrap_or("").to_string();
                    if ui.add_sized([130.0, 20.0], egui::TextEdit::singleline(&mut nm).id_salt(("zn_nm", i))).changed() {
                        ubah.push((i, "nm", json!(nm)));
                    }
                    for k in ["A", "B", "N", "z0", "z1"] {
                        geotek_ui::gt_isian(ui, &mut self.zn.ketik, &mut ubah, (i, k), geotek_ui::num(z.get(k)));
                    }
                    if ui.small_button("✕").on_hover_text(t("Hapus")).clicked() {
                        hapus = Some(i);
                    }
                    ui.end_row();
                }
            });
            ui.horizontal(|ui| {
                gambar = ui.selectable_label(self.dig.aktif == Some("gtz"), t("✎ Gambar zona")).clicked();
                impor = ui.button(format!("⇧ {}", t("Impor zona (.str / .dxf)…"))).on_hover_text(t("Tiap string tertutup menjadi satu zona")).clicked();
            });
        });
        if gambar {
            if self.dig.aktif == Some("gtz") { self.dig_selesai() } else { self.dig_mulai("gtz") }
        }
        if impor && let Some(p) = rfd::FileDialog::new().add_filter("Surpac / DXF", &["str", "dxf", "txt"]).pick_file() {
            self.zn_impor(&p);
        }
        if let Some(a) = self.pit.as_mut().and_then(|p| p["sect"].as_array_mut()) {
            for (i, k, v) in ubah {
                // sudut, berm, dan jarak berm tidak boleh negatif
                let v = if matches!(k, "A" | "B" | "N") && v.as_f64().is_some_and(|x| x < 0.0) { Value::Null } else { v };
                if let Some(o) = a[i].as_object_mut() {
                    if v.is_null() { drop(o.remove(k)) } else { drop(o.insert(k.into(), v)) }
                }
            }
            if let Some(i) = hapus {
                a.remove(i);
                self.zn.ketik.clear();
            }
        }
        self.zn_profil(ui);
    }

    fn zn_profil(&mut self, ui: &mut egui::Ui) {
        let mut l = self.zn.profil.take().unwrap_or_else(|| berkas_profil().and_then(|f| std::fs::read_to_string(f).ok()).and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default());
        let (mut pakai, mut hapus, mut simpan) = (None, None, false);
        egui::CollapsingHeader::new(tr!("Profil geoteknik ({})", l.len())).id_salt("gt_profil").show(ui, |ui| {
            ui.small(RichText::new(t("Simpan parameter lereng, aturan per RL, dan zona sebagai profil agar bisa dipakai ulang di project lain.")).color(redup()));
            for (k, g) in &l {
                ui.horizontal(|ui| {
                    let p = |k: &str| g["p"][k].as_str().map(String::from).unwrap_or_else(|| g["p"][k].to_string());
                    ui.label(if *k == self.zn.pakai { tebal(k.as_str()).color(pri()) } else { tebal(k.as_str()) });
                    ui.small(format!("{} m · {}° · berm {}/{} · {} RL · {} {}", p("pH"), p("pA"), p("pB"), p("pN"), g["ovr"].as_array().map_or(0, Vec::len), g["sec"].as_array().map_or(0, Vec::len), t("zona")));
                    if ui.small_button(t("Pakai")).clicked() {
                        pakai = Some(k.clone());
                    }
                    if ui.small_button("✕").on_hover_text(t("Hapus")).clicked() {
                        hapus = Some(k.clone());
                    }
                });
            }
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.zn.nama).desired_width(170.0).hint_text(t("Nama profil")));
                simpan = ui.add_enabled(!self.zn.nama.trim().is_empty() && self.pit.is_some(), egui::Button::new(t("Simpan"))).clicked();
            });
        });
        if simpan && let Some(pj) = &self.pit {
            self.zn.pakai = self.zn.nama.trim().to_string();
            l.insert(self.zn.pakai.clone(), profil_dari(pj));
        }
        if let Some(k) = &hapus {
            l.remove(k);
        }
        if (simpan || hapus.is_some())
            && let Some(f) = berkas_profil()
            && let Err(e) = std::fs::write(f, serde_json::to_string_pretty(&l).unwrap_or_default())
        {
            self.pesan = format!("⚠ {e}");
        }
        if let Some(k) = pakai {
            profil_pasang(self.zn_project(), &l[&k]);
            self.zn.ketik.clear();
            self.zn.ketik_az.clear();
            self.pesan = tr!("Profil {} dipakai. Tekan Buat pit untuk menerapkan.", k);
            self.zn.pakai = k;
        }
        self.zn.profil = Some(l);
    }

    /// `topoHL`: sorot kontur topografi pada satu RL (None = hapus)
    pub(super) fn zn_sorot(&mut self, z: Option<f64>) {
        self.zn.garis = z.map_or(Vec::new(), |z| kontur_rl(self.lapisan.iter().filter(|l| l.jenis == impor::Jenis::Topo && l.tampil).flat_map(|l| &l.garis), z));
        self.zn.rl = z.filter(|_| !self.zn.garis.is_empty());
        if let (Some(z), None) = (z, self.zn.rl) {
            self.pesan = tr!("Tidak ada string topografi datar pada RL {}.", angka(z, 2));
        }
    }

    pub(super) fn zn_menu(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label(t("Sorot kontur RL"));
            let r = ui.add(egui::TextEdit::singleline(&mut self.zn.teks).desired_width(60.0));
            if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) || ui.small_button("✓").clicked() {
                let z = self.zn.teks.trim().replace(',', ".").parse().ok();
                self.zn_sorot(z);
            }
            if ui.add_enabled(self.zn.rl.is_some(), egui::Button::new("✕").small()).clicked() {
                self.zn.teks.clear();
                self.zn_sorot(None);
            }
        });
    }

    /// batas zona, namanya, dan kontur yang disorot di atas 3D
    pub(super) fn zn_overlay(&self, p: &egui::Painter, ke: &dyn Fn(f64, f64, f64) -> Option<egui::Pos2>) {
        for l in &self.zn.garis {
            p.add(egui::Shape::line(l.iter().filter_map(|q| ke(q[0], q[1], q[2] + 0.25)).collect(), Stroke::new(3.0, Color32::from_rgb(0xff, 0x00, 0xb4))));
        }
        let Some(pj) = self.pit.as_ref().filter(|_| !self.zn.sembunyi) else { return };
        let z = Some(geotek_ui::num(pj["base"].get("z"))).filter(|z| z.is_finite()).unwrap_or(self.proyek.pusat()[2]) + 0.6;
        for s in pj["sect"].as_array().into_iter().flatten() {
            let r: Vec<[f64; 2]> = s["ring"].as_array().into_iter().flatten().filter_map(|q| Some([q[0].as_f64()?, q[1].as_f64()?])).collect();
            if r.len() < 3 {
                continue;
            }
            p.add(egui::Shape::closed_line(r.iter().filter_map(|q| ke(q[0], q[1], z)).collect(), Stroke::new(1.8, UNGU)));
            let n = r.len() as f64;
            let c = r.iter().fold([0.0; 2], |a, q| [a[0] + q[0] / n, a[1] + q[1] / n]);
            let v = |k: &str| Some(geotek_ui::num(s.get(k))).filter(|x| x.is_finite());
            let mut nm = format!("{} · {}", s["nm"].as_str().unwrap_or(""), v("A").map_or("-".into(), |a| format!("{}°", angka(a, 0))));
            if let Some(b) = v("B") {
                nm += &format!(" · berm {}", angka(b, 1));
            }
            if let Some(c) = ke(c[0], c[1], z) {
                let g = p.layout_no_wrap(nm, egui::FontId::proportional(11.5), Color32::from_rgb(0x7b, 0x2a, 0x8c));
                let k = egui::Rect::from_center_size(c, g.size() + Vec2::new(8.0, 3.0));
                p.rect_filled(k, 3.0, Color32::from_rgba_unmultiplied(255, 255, 255, 225));
                p.galley(k.min + Vec2::new(4.0, 1.5), g, UNGU);
            }
        }
    }
}

#[cfg(test)]
mod uji {
    use super::*;

    #[test]
    fn profil_bolak_balik() {
        let a = json!({"prm": {"pH": "10", "pA": "60", "rW": "12"}, "psm": "round", "ptf": "3", "ovr": [{"z0": 1, "z1": 2, "A": 50}], "sect": [zona_baru("Z", &[[0.0, 0.0], [9.0, 0.0], [9.0, 9.0]])]});
        let g = profil_dari(&a);
        let mut b = json!({"prm": {"pH": "5", "rW": "20"}, "gbh": [1, 2], "sect": []});
        profil_pasang(&mut b, &g);
        // jalan (rW) bukan bagian profil; sisanya ikut
        assert_eq!(b, json!({"prm": {"pH": "10", "pA": "60", "rW": "20"}, "psm": "round", "ptf": "3", "ovr": a["ovr"], "sect": a["sect"]}));
        // zona yang dibuat di sini dibaca mesin
        let k = ps_core::desain::Konteks::dari_pit(&{
            let mut p = ps_core::proyek_pit::susun(None, "x", &[], None);
            p["base"] = json!({"kind": "poly", "src": [[0, 0], [50, 0], [50, 50]], "z": 10, "mode": "bot"});
            p["sect"] = a["sect"].clone();
            p
        });
        if let Ok(k) = k {
            assert_eq!(k.sect[0].ring.len(), 3);
            assert!(k.sect[0].a.is_nan());
        }
    }

    #[test]
    fn impor_dan_kontur() {
        let tutup = vec![[0.0, 0.0, 5.0], [9.0, 0.0, 5.0], [9.0, 9.0, 5.0], [0.0, 0.5, 5.0]];
        let buka = vec![[0.0, 0.0, 5.0], [9.0, 0.0, 5.0], [9.0, 9.0, 7.0], [0.0, 5.0, 5.0]];
        let l = vec![buka, tutup];
        let z = zona_impor(&l, "sesar");
        assert_eq!((z.len(), z[0]["nm"].as_str(), z[0]["ring"].as_array().unwrap().len()), (1, Some("sesar 1"), 3));
        assert_eq!(kontur_rl(l.iter(), 5.004).len(), 1);
        assert!(kontur_rl(l.iter(), 5.02).is_empty());
    }

    /// sektor azimut baru menyambung sektor terakhir, transisi bawaan 20 m hanya untuk sektor / zona pertama, dan ikut tersimpan di profil
    #[test]
    fn sektor_azimut_dan_profil() {
        let mut pj = json!({"prm": {}, "sect": []});
        sektor_baru(&mut pj);
        pj["sazl"] = json!(0);
        sektor_baru(&mut pj);
        let a = pj["saz"].as_array().unwrap();
        assert_eq!((a[0]["az0"].as_f64(), a[0]["az1"].as_f64(), a[1]["az0"].as_f64(), a[1]["az1"].as_f64()), (Some(0.0), Some(90.0), Some(90.0), Some(180.0)));
        assert_eq!(pj["sazl"], json!(0));
        let g = profil_dari(&pj);
        let mut b = json!({"prm": {}});
        profil_pasang(&mut b, &g);
        assert_eq!((&b["saz"], &b["sazl"]), (&pj["saz"], &pj["sazl"]));
        let mut c = json!({"sect": [1]});
        transisi_bawaan(&mut c);
        assert!(c["sazl"].is_null());
    }
}
