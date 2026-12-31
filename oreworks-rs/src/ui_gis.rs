//! Arsip GIS (MapInfo / Shapefile) di panel Pemetaan: impor, daftar tabel (tampil, warna, kelas, label, ukuran),
//! ekspor CSV / DXF / SHP, dan "Jadikan data pemetaan" (dialog `gpw`). Port blok HTML 0.14.0 + 0.25.0.

use crate::{App, Kunci};
use eframe::egui;
use egui::{Color32, RichText};
use oreworks::format::V;
use oreworks::gis;
use serde_json::{json, Value as J};
use std::path::PathBuf;

pub struct StateGis {
    /// "Gaya arsip (pudar)"
    pub pudar: bool,
    /// "Arahkan kursor = atribut titik · klik ganda = semua atribut"
    pub hover: bool,
    /// pesan impor (teks, 0 biasa / 1 peringatan / 2 galat)
    pub pesan: Vec<(String, u8)>,
    /// versi suntingan bagian `gis` (dibandingkan dengan yang tersimpan)
    pub versi: u64,
    pub dlg: Option<DlgFm>,
    /// jendela atribut (klik ganda): tabel, baris
    pub atribut: Option<(usize, usize)>,
}
impl Default for StateGis {
    fn default() -> Self {
        StateGis { pudar: true, hover: true, pesan: vec![], versi: 0, dlg: None, atribut: None }
    }
}

/// dialog "Jadikan data pemetaan"
pub struct DlgFm {
    pub i: usize,
    pub ck: String,
    pub lk: String,
    pub sem: bool,
    /// (jenis, nilai) → kategori ("" = abaikan)
    pub pilih: Vec<((&'static str, String), String)>,
    pub ck_lama: Option<String>,
}

enum AksiG {
    ImporTab,
    ImporShp(bool),
    Pudar,
    On(usize, bool),
    Setel(usize, &'static str, J),
    Zoom(usize),
    Hapus(usize),
    Csv(usize),
    Dxf(usize),
    Shp(usize),
    KeFm(usize),
    FmShp,
}

fn hex(c: [u8; 3]) -> String {
    format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2])
}

fn berkas_uji(var: &str) -> Option<Vec<PathBuf>> {
    std::env::var_os(var).map(|f| std::env::split_paths(&f).collect())
}

/// `UFMT`: maksimal 3 angka bermakna, format id-ID
fn ufmt(v: f64) -> String {
    if !v.is_finite() || v == 0.0 {
        return oreworks::bor::js_angka(v);
    }
    let e = v.abs().log10().floor() as i32;
    let d = (2 - e).max(0) as usize;
    let k = 10f64.powi(2 - e);
    let r = (v * k).round() / k;
    let s = format!("{:.*}", d, r);
    let s = if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_string() } else { s };
    let (ip, fp) = s.split_once('.').map(|(a, b)| (a.to_string(), Some(b.to_string()))).unwrap_or((s.clone(), None));
    let neg = ip.starts_with('-');
    let ip = ip.trim_start_matches('-');
    let mut g = String::new();
    for (i, c) in ip.chars().enumerate() {
        if i > 0 && (ip.len() - i) % 3 == 0 {
            g.push('.');
        }
        g.push(c);
    }
    format!("{}{}{}", if neg { "-" } else { "" }, g, fp.map(|f| format!(",{f}")).unwrap_or_default())
}

impl App {
    /// bagian `gis` dengan status tampil dari centang (`gisSave`)
    pub(crate) fn gis_json(&self) -> J {
        let Some(p) = self.proj.as_ref() else { return J::Null };
        let mut j = p.lap.gis_j.clone();
        if !j.is_object() {
            j = json!({"wor": [], "t": []});
        }
        if let Some(a) = j.get_mut("t").and_then(|v| v.as_array_mut()) {
            for (i, t) in a.iter_mut().enumerate() {
                if let (Some(on), Some(o)) = (self.on.get(&Kunci::Gis(i)), t.as_object_mut()) {
                    o.insert("on".into(), J::Bool(*on));
                }
            }
        }
        j
    }

    /// sunting bagian `gis`, lalu bangun ulang tabel, centang & objek 3D
    fn gis_ubah(&mut self, f: impl FnOnce(&mut J)) {
        if self.proj.is_none() {
            return;
        }
        let mut j = self.gis_json();
        if j["wor"].as_array().is_none() {
            j["wor"] = json!([]);
        }
        if j["t"].as_array().is_none() {
            j["t"] = json!([]);
        }
        f(&mut j);
        let p = self.proj.as_ref().unwrap();
        let baru = oreworks::lapangan::gis_dari(&V::dari_json(&j), p.origin[2]);
        let n0 = p.lap.gis.len();
        for i in 0..n0.max(baru.len()) {
            self.on.remove(&Kunci::Gis(i));
            self.item.remove(&Kunci::Gis(i));
        }
        for (i, t) in baru.iter().enumerate() {
            self.on.insert(Kunci::Gis(i), t.on);
        }
        let p = std::sync::Arc::make_mut(self.proj.as_mut().unwrap());
        p.lap.gis = baru;
        p.lap.gis_j = j;
        self.gis.versi += 1;
        self.kotor = true;
    }

    pub(crate) fn gis_tulis(&mut self, nama: &str, isi: &[u8], bom: bool) {
        let t = match std::env::var_os("OW_UJI_EKSPOR") {
            Some(d) => Some(PathBuf::from(d).join(nama)),
            None => {
                let ext = nama.rsplit('.').next().unwrap_or("zip");
                rfd::FileDialog::new().set_file_name(nama).add_filter(ext, &[ext]).save_file()
            }
        };
        let Some(t) = t else { return };
        let mut b = Vec::new();
        if bom {
            b.extend_from_slice("\u{feff}".as_bytes());
        }
        b.extend_from_slice(isi);
        let m = match std::fs::write(&t, b) {
            Ok(_) => (format!("Tersimpan: {}", t.display()), 0),
            Err(e) => (format!("Gagal menyimpan {}: {e}", t.display()), 2),
        };
        self.gis.pesan = vec![m];
    }

    /// RL objek GIS (`zOf`): kolom elevasi (bila baris diberikan) > topografi + 0,5 > z0
    fn gis_z(&self, i: usize) -> impl Fn(f64, f64, Option<usize>) -> f64 + use<> {
        let dr = self.drape_sekarang();
        let t = self.proj.as_ref().map(|p| p.lap.gis[i].clone());
        move |e, n, b| {
            let Some(t) = &t else { return 0.0 };
            if let Some(z) = b.and_then(|b| t.z_kolom(b)) {
                return z;
            }
            let z = dr.z_topo(e, n);
            if z.is_finite() { z + 0.5 } else { t.z0 }
        }
    }

    fn gis_impor_tab(&mut self) {
        let f = berkas_uji("OW_UJI_GIS").unwrap_or_else(|| rfd::FileDialog::new().add_filter("MapInfo", &["tab", "dat", "map", "id", "ind", "wor", "TAB", "DAT", "MAP", "ID", "IND", "WOR"]).pick_files().unwrap_or_default());
        if f.is_empty() || self.proj.is_none() {
            return;
        }
        #[derive(Default)]
        struct S {
            nm: String,
            tab: Option<Vec<u8>>,
            dat: Option<Vec<u8>>,
            map: Option<Vec<u8>>,
            id: Option<Vec<u8>>,
        }
        let mut by: Vec<S> = Vec::new();
        let mut wor_baru: Vec<gis::Wor> = Vec::new();
        let mut n_wor = 0;
        for p in &f {
            let nm = p.file_name().map(|x| x.to_string_lossy().to_string()).unwrap_or_default();
            let Some(i) = nm.rfind('.') else { continue };
            let (stem, ext) = (&nm[..i], nm[i + 1..].to_lowercase());
            let Ok(d) = std::fs::read(p) else { continue };
            if ext == "wor" {
                n_wor += 1;
                wor_baru.extend(gis::baca_wor(&gis::dek_1252(&d)));
                continue;
            }
            let e = match by.iter().position(|s| s.nm.to_lowercase() == stem.to_lowercase()) {
                Some(k) => &mut by[k],
                None => {
                    by.push(S { nm: stem.into(), ..Default::default() });
                    by.last_mut().unwrap()
                }
            };
            match ext.as_str() {
                "tab" => e.tab = Some(d),
                "dat" => e.dat = Some(d),
                "map" => e.map = Some(d),
                "id" => e.id = Some(d),
                _ => {}
            }
        }
        let mut wor: Vec<gis::Wor> = self.proj.as_ref().unwrap().lap.gis_j["wor"].as_array().map(|a| a.iter().filter_map(gis::Wor::dari).collect()).unwrap_or_default();
        wor.extend(wor_baru);
        let mut msg = Vec::new();
        let mut baru: Vec<J> = Vec::new();
        let n0 = self.proj.as_ref().unwrap().lap.gis.len();
        for s in &by {
            if s.tab.is_none() && s.dat.is_none() && s.map.is_none() {
                continue;
            }
            let bt = gis::BerkasTab { tab: s.tab.as_ref().map(|t| gis::dek_1252(t)), dat: s.dat.as_deref(), map: s.map.as_deref(), id: s.id.as_deref() };
            let kurang: Vec<&str> = [("TAB", s.tab.is_some()), ("DAT", s.dat.is_some()), ("MAP", s.map.is_some()), ("ID", s.id.is_some())].iter().filter(|x| !x.1).map(|x| x.0).collect();
            let kr = if kurang.is_empty() { String::new() } else { format!(".{}", kurang.join(", .")) };
            match gis::baca_tabel(&s.nm, &bt) {
                Ok(r) => {
                    let ng = r.geom.iter().filter(|g| g.is_some()).count();
                    if ng == 0 {
                        msg.push((format!("{}: {} baris tanpa geometri{}", s.nm, r.baris.len(), if kr.is_empty() { String::new() } else { format!(" (kurang {kr})") }), 2));
                        continue;
                    }
                    let ntx = r.cat.get(&16).copied().unwrap_or(0) + r.cat.get(&17).copied().unwrap_or(0);
                    let mut m = format!("{}: {} baris, {} objek", s.nm, r.baris.len(), ng);
                    if let Some(u) = r.proj["utm"].as_str() {
                        m += &format!(", UTM {u}");
                    }
                    if !kr.is_empty() {
                        m += &format!(" (tanpa {kr} — geometri dari {})", r.sumber);
                    }
                    if r.tebak {
                        m += " · jenis kolom ditebak (tanpa .TAB)";
                    }
                    if r.tanpa_dat {
                        m += " · tanpa atribut (.DAT tidak ada)";
                    }
                    if ntx > 0 {
                        m += &format!(" · {ntx} objek teks");
                    }
                    msg.push((m, if kr.is_empty() { 0 } else { 1 }));
                    baru.push(gis::json_tabel(&r, n0 + baru.len(), &wor));
                }
                Err(e) => msg.push((format!("{}: {e}", s.nm), 2)),
            }
        }
        if n_wor > 0 {
            msg.push((format!("{n_wor} workspace .WOR: {} tema kelas warna", wor.len()), 0));
        }
        let nb = baru.len();
        let wj: Vec<J> = wor.iter().map(|w| w.json()).collect();
        if nb > 0 || n_wor > 0 {
            self.gis_ubah(|j| {
                j["wor"] = J::Array(wj);
                j["t"].as_array_mut().unwrap().extend(baru);
            });
        }
        self.gis.pesan = msg;
        if nb > 0 {
            let mut pts = Vec::new();
            for i in n0..n0 + nb {
                let z = self.gis_z(i);
                let t = &self.proj.as_ref().unwrap().lap.gis[i];
                for g in t.geom.iter().flatten() {
                    for r in &g.c {
                        for q in r.iter().take(50) {
                            if pts.len() < 3000 {
                                pts.push([q[0], q[1], z(q[0], q[1], None)]);
                            }
                        }
                    }
                }
            }
            self.fm_zoom(&pts);
        }
    }

    /// `imporSHP`; `ke_fm` = lanjut ke dialog "Jadikan data pemetaan"
    fn gis_impor_shp(&mut self, ke_fm: bool) {
        let f = berkas_uji("OW_UJI_SHP").unwrap_or_else(|| rfd::FileDialog::new().add_filter("Shapefile", &["zip", "shp", "dbf", "shx", "prj", "cpg"]).pick_files().unwrap_or_default());
        if f.is_empty() || self.proj.is_none() {
            return;
        }
        let files: Vec<(String, Vec<u8>)> = f.iter().filter_map(|p| Some((p.file_name()?.to_string_lossy().to_string(), std::fs::read(p).ok()?))).collect();
        let sets = gis::kelompok_shp(files);
        let mut msg = Vec::new();
        let mut baru = Vec::new();
        let n0 = self.proj.as_ref().unwrap().lap.gis.len();
        for s in &sets {
            if s.shp.is_none() {
                if s.dbf.is_some() {
                    msg.push((format!("{}: tanpa .shp, dilewati", s.nm), 1));
                }
                continue;
            }
            match gis::tabel_shp(s) {
                Ok((t, m)) => {
                    for (k, l) in m.lines().enumerate() {
                        msg.push((l.to_string(), if m.lines().count() > 1 && k == 0 { 1 } else { 0 }));
                    }
                    baru.push(gis::json_tabel(&t, n0 + baru.len(), &[]));
                }
                Err(e) => msg.push((format!("{}: gagal dibaca ({e})", s.nm), 2)),
            }
        }
        let nb = baru.len();
        if nb > 0 {
            self.gis_ubah(|j| j["t"].as_array_mut().unwrap().extend(baru));
        }
        msg.push((if nb > 0 { format!("{nb} tabel Shapefile masuk Arsip GIS.") } else { "Tidak ada Shapefile yang terbaca.".into() }, 0));
        self.gis.pesan = msg;
        if ke_fm && nb > 0 {
            self.gis_dialog(n0);
            if nb > 1 {
                self.gis.pesan.push((format!("{} tabel lain ada di Arsip GIS — pakai tombol ➜ Pemetaan di sana", nb - 1), 0));
            }
        }
    }

    fn gis_dialog(&mut self, i: usize) {
        let Some(p) = self.proj.as_ref() else { return };
        let Some(t) = p.lap.gis.get(i) else { return };
        let ck = if t.kolom.contains(&t.ck) { t.ck.clone() } else { String::new() };
        let lk = if t.kolom.contains(&t.lk) { t.lk.clone() } else { String::new() };
        self.gis.dlg = Some(DlgFm { i, ck, lk, sem: true, pilih: vec![], ck_lama: None });
    }

    fn gis_aksi(&mut self, a: Vec<AksiG>) {
        let tanya = |t: String| std::env::var_os("OW_UJI_EKSPOR").is_some() || rfd::MessageDialog::new().set_title("Arsip GIS").set_description(t).set_buttons(rfd::MessageButtons::YesNo).show() == rfd::MessageDialogResult::Yes;
        for a in a {
            match a {
                AksiG::ImporTab => self.gis_impor_tab(),
                AksiG::ImporShp(k) => self.gis_impor_shp(k),
                AksiG::Pudar => {
                    self.item.retain(|k, _| !matches!(k, Kunci::Gis(_)));
                    self.kotor = true;
                }
                AksiG::On(i, o) => {
                    self.on.insert(Kunci::Gis(i), o);
                    self.kotor = true;
                }
                AksiG::Setel(i, k, v) => self.gis_ubah(|j| j["t"][i][k] = v),
                AksiG::Zoom(i) => {
                    let z = self.gis_z(i);
                    let t = &self.proj.as_ref().unwrap().lap.gis[i];
                    let semua: Vec<[f64; 2]> = t.geom.iter().flatten().flat_map(|g| g.c.iter().flatten().copied()).collect();
                    let st = (semua.len() / 500).max(1);
                    let pts: Vec<[f64; 3]> = semua.iter().step_by(st).map(|q| [q[0], q[1], z(q[0], q[1], None)]).collect();
                    self.fm_zoom(&pts);
                }
                AksiG::Hapus(i) => {
                    let nm = self.proj.as_ref().unwrap().lap.gis[i].nm.clone();
                    if tanya(format!("Hapus tabel \"{nm}\" dari project?")) {
                        self.gis_ubah(|j| {
                            j["t"].as_array_mut().unwrap().remove(i);
                        });
                    }
                }
                AksiG::Csv(i) => {
                    let t = self.gis_json()["t"][i].clone();
                    let s = gis::gis_csv(&t);
                    self.gis_tulis(&format!("{}.csv", t["nm"].as_str().unwrap_or("GIS")), s.as_bytes(), true);
                }
                AksiG::Dxf(i) => {
                    let t = self.gis_json()["t"][i].clone();
                    let s = gis::gis_dxf(&t, &self.gis_z(i));
                    self.gis_tulis(&format!("{}.dxf", t["nm"].as_str().unwrap_or("GIS")), s.as_bytes(), false);
                }
                AksiG::Shp(i) => {
                    let t = self.gis_json()["t"][i].clone();
                    let z0 = self.proj.as_ref().unwrap().lap.gis[i].z0;
                    let dr = self.drape_sekarang();
                    match gis::gis_shp(&t, z0, &|e, n| dr.z_topo(e, n), tgl_hari_ini()) {
                        Some((nm, z, m)) => {
                            self.gis_tulis(&nm, &z, false);
                            self.gis.pesan.push((m, 0));
                        }
                        None => self.gis.pesan = vec![("Tidak ada geometri untuk diekspor.".into(), 1)],
                    }
                }
                AksiG::KeFm(i) => self.gis_dialog(i),
                AksiG::FmShp => {
                    let fm = self.fm_json();
                    match gis::fm_shp(&fm, tgl_hari_ini()) {
                        Some((nm, z, m)) => {
                            self.gis_tulis(&nm, &z, false);
                            self.fm.dig_pesan = m;
                        }
                        None => self.fm.dig_pesan = "Belum ada fitur pemetaan.".into(),
                    }
                }
            }
        }
    }

    /// tombol ekspor SHP pemetaan & impor SHP → pemetaan (dipanggil dari panel Pemetaan)
    pub(crate) fn panel_shp_fm(&mut self, ui: &mut egui::Ui) {
        let mut a = Vec::new();
        ui.horizontal_wrapped(|ui| {
            if ui.button("⇧ Impor Shapefile → pemetaan").clicked() {
                a.push(AksiG::ImporShp(true));
            }
            if ui.button("Semua fitur .shp").on_hover_text("Ekspor fitur pemetaan ke Shapefile (.zip; titik / garis / poligon terpisah, atribut ikut)").clicked() {
                a.push(AksiG::FmShp);
            }
        });
        self.gis_aksi(a);
    }

    /// bagian "Arsip GIS (MapInfo)" di panel Pemetaan
    pub(crate) fn panel_gis(&mut self, ui: &mut egui::Ui) {
        let mut a: Vec<AksiG> = Vec::new();
        ui.add_space(8.0);
        ui.label(RichText::new("Arsip GIS (MapInfo)").strong());
        ui.label(RichText::new("Data GIS lama dari MapInfo: pilih semua berkas satu tabel sekaligus (.TAB, .DAT, .MAP, .ID; .WOR opsional untuk kelas warna). Bisa beberapa tabel sekaligus. Koordinat dibaca apa adanya (mis. UTM).").small().color(Color32::GRAY));
        ui.horizontal_wrapped(|ui| {
            if ui.button("⇧ Impor tabel MapInfo").clicked() {
                a.push(AksiG::ImporTab);
            }
            if ui.button("⇧ Impor Shapefile (.zip / .shp .dbf .shx .prj)").clicked() {
                a.push(AksiG::ImporShp(false));
            }
        });
        for (m, lv) in &self.gis.pesan {
            ui.label(RichText::new(m).small().color([Color32::GRAY, Color32::from_rgb(0xb2, 0x6a, 0x00), Color32::from_rgb(0xc6, 0x28, 0x28)][*lv as usize]));
        }
        if ui.checkbox(&mut self.gis.pudar, "Gaya arsip (pudar)").changed() {
            a.push(AksiG::Pudar);
        }
        ui.checkbox(&mut self.gis.hover, "Arahkan kursor = atribut titik · klik ganda = semua atribut");
        let Some(p) = self.proj.clone() else { return };
        for (i, t) in p.lap.gis.iter().enumerate() {
            let c = t.tipe();
            egui::Frame::group(ui.style()).inner_margin(5.0).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    let mut o = self.on_(Kunci::Gis(i));
                    if ui.checkbox(&mut o, "").changed() {
                        a.push(AksiG::On(i, o));
                    }
                    let mut col = t.col;
                    ui.spacing_mut().interact_size = egui::vec2(22.0, 16.0);
                    if ui.color_edit_button_srgb(&mut col).changed() {
                        a.push(AksiG::Setel(i, "col", J::from(hex(col))));
                    }
                    ui.label(RichText::new(&t.nm).strong()).on_hover_text(&t.nm);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.add(egui::Button::new(RichText::new("✕").color(crate::tema::jelas(Color32::from_rgb(0xc6, 0x28, 0x28)))).small()).on_hover_text("Hapus dari project").clicked() {
                            a.push(AksiG::Hapus(i));
                        }
                        if ui.small_button("Lihat").on_hover_text("Arahkan kamera").clicked() {
                            a.push(AksiG::Zoom(i));
                        }
                    });
                });
                let mut bag = Vec::new();
                for (n, s) in c.iter().zip(["titik", "garis", "poligon", "teks"]) {
                    if *n > 0 {
                        bag.push(format!("{n} {s}"));
                    }
                }
                ui.label(
                    RichText::new(format!(
                        "{} baris · {} · geometri {}{}{}",
                        t.baris.len(),
                        bag.join(" "),
                        t.sumber,
                        if t.utm.is_empty() { String::new() } else { format!(" · UTM {}", t.utm) },
                        match t.kz {
                            Some(k) => format!(" · RL dari {}", t.kolom[k]),
                            None => " · RL dari topografi".into(),
                        }
                    ))
                    .small()
                    .color(Color32::GRAY),
                );
                let kombo = |ui: &mut egui::Ui, id: &str, label: &str, kosong: &str, nilai: &str| -> Option<String> {
                    let mut v = nilai.to_string();
                    ui.horizontal(|ui| {
                        ui.label(label);
                        egui::ComboBox::from_id_salt((id, i)).width(ui.available_width() - 8.0).selected_text(if v.is_empty() { kosong.to_string() } else { v.clone() }).show_ui(ui, |ui| {
                            ui.selectable_value(&mut v, String::new(), kosong);
                            for k in &t.kolom {
                                ui.selectable_value(&mut v, k.clone(), k);
                            }
                        });
                    });
                    (v != nilai).then_some(v)
                };
                if let Some(v) = kombo(ui, "gisck", "Warna menurut", "(satu warna)", &t.ck) {
                    a.push(AksiG::Setel(i, "ck", J::from(v)));
                }
                if c[0] > 0 {
                    ui.horizontal(|ui| {
                        ui.label("Ukuran titik");
                        let mut sz = t.sz;
                        if ui.add(egui::Slider::new(&mut sz, 2.0..=16.0).step_by(1.0)).changed() {
                            a.push(AksiG::Setel(i, "sz", J::from(sz as i64)));
                        }
                    });
                }
                if c[2] > 0 {
                    let mut isi = t.isi;
                    if ui.checkbox(&mut isi, "Isi poligon (transparan)").changed() {
                        a.push(AksiG::Setel(i, "isi", J::Bool(isi)));
                    }
                }
                if let Some(v) = kombo(ui, "gislk", "Label", "(tanpa label)", &t.lk) {
                    a.push(AksiG::Setel(i, "lk", J::from(v)));
                }
                if c[3] > 0 {
                    let mut tk = t.tk;
                    if ui.checkbox(&mut tk, format!("Teks MapInfo ({} objek teks)", c[3])).changed() {
                        a.push(AksiG::Setel(i, "tk", J::Bool(tk)));
                    }
                }
                ui.horizontal_wrapped(|ui| {
                    if ui.small_button("⇩ CSV").clicked() {
                        a.push(AksiG::Csv(i));
                    }
                    if ui.small_button("⇩ DXF").clicked() {
                        a.push(AksiG::Dxf(i));
                    }
                    if ui.small_button("⇩ SHP").on_hover_text("Ekspor Shapefile (.zip: shp, shx, dbf, cpg)").clicked() {
                        a.push(AksiG::Shp(i));
                    }
                    if ui.small_button("➜ Pemetaan").on_hover_text("Jadikan data pemetaan (atribut ikut)").clicked() {
                        a.push(AksiG::KeFm(i));
                    }
                });
                if let Some(k) = &t.kelas {
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        let chip = |ui: &mut egui::Ui, c: [u8; 3], s: String| {
                            ui.label(RichText::new("●").color(Color32::from_rgb(c[0], c[1], c[2])));
                            ui.label(RichText::new(s).small());
                        };
                        match k {
                            oreworks::lapangan::Kelas::Angka(v) => {
                                for q in v {
                                    let s = if q.0 <= -1e299 { format!("< {}", ufmt(q.1)) } else if q.1 >= 1e299 { format!("≥ {}", ufmt(q.0)) } else { format!("{}–{}", ufmt(q.0), ufmt(q.1)) };
                                    chip(ui, q.2, s);
                                }
                            }
                            oreworks::lapangan::Kelas::Kategori(m, ks) => {
                                for s in ks.iter().take(14) {
                                    chip(ui, m[s], if s.is_empty() { "(kosong)".into() } else { s.clone() });
                                }
                                if ks.len() > 14 {
                                    ui.label(RichText::new(format!("+{} lain", ks.len() - 14)).small());
                                }
                            }
                        }
                    });
                }
            });
        }
        self.gis_aksi(a);
    }

    /// dialog "Jadikan data pemetaan" + jendela atribut objek GIS
    pub(crate) fn jendela_gis(&mut self, ctx: &egui::Context) {
        self.jendela_atribut_gis(ctx);
        let Some(mut d) = self.gis.dlg.take() else { return };
        let Some(p) = self.proj.clone() else { return };
        let Some(tb) = p.lap.gis.get(d.i) else { return };
        let tj = p.lap.gis_j["t"][d.i].clone();
        let kl = gis::kelas_jadikan(&tj, &d.ck);
        if d.ck_lama.as_deref() != Some(d.ck.as_str()) {
            d.pilih = kl.iter().map(|c| ((c.0, c.1.clone()), gis::tebak(&c.1, c.0, &tb.kolom).to_string())).collect();
            d.ck_lama = Some(d.ck.clone());
        }
        let mut buka = true;
        let mut ok = false;
        let mut batal = false;
        egui::Window::new("Jadikan data pemetaan").open(&mut buka).collapsible(false).resizable(true).default_width(640.0).show(ctx, |ui| {
            egui::Grid::new("gpw_g").num_columns(2).show(ui, |ui| {
                ui.label("Tabel");
                ui.label(RichText::new(&tb.nm).strong());
                ui.end_row();
                ui.label("Kelas dari kolom");
                egui::ComboBox::from_id_salt("gpck").width(260.0).selected_text(if d.ck.is_empty() { "(semua satu kelas)".to_string() } else { d.ck.clone() }).show_ui(ui, |ui| {
                    ui.selectable_value(&mut d.ck, String::new(), "(semua satu kelas)");
                    for k in &tb.kolom {
                        ui.selectable_value(&mut d.ck, k.clone(), k);
                    }
                });
                ui.end_row();
                ui.label("Nama fitur dari");
                egui::ComboBox::from_id_salt("gplk").width(260.0).selected_text(if d.lk.is_empty() { "(otomatis, mis. VN-001)".to_string() } else { d.lk.clone() }).show_ui(ui, |ui| {
                    ui.selectable_value(&mut d.lk, String::new(), "(otomatis, mis. VN-001)");
                    for k in &tb.kolom {
                        ui.selectable_value(&mut d.lk, k.clone(), k);
                    }
                });
                ui.end_row();
            });
            let nm_g = |g: &str| match g {
                "line" => "garis",
                "poly" => "poligon",
                _ => "titik",
            };
            egui::ScrollArea::vertical().max_height(360.0).show(ui, |ui| {
                egui::Grid::new("gpw_t").striped(true).num_columns(4).show(ui, |ui| {
                    ui.label(RichText::new("Kelas (jadi layer)").strong());
                    ui.label(RichText::new("Jenis").strong());
                    ui.label(RichText::new("Objek").strong());
                    ui.label(RichText::new("Jadikan").strong());
                    ui.end_row();
                    for (r, c) in kl.iter().take(300).enumerate() {
                        ui.label(&c.1);
                        ui.label(RichText::new(nm_g(c.0)).color(Color32::GRAY));
                        ui.label(gis::ribu(c.2));
                        if let Some(sel) = d.pilih.iter_mut().find(|x| x.0 .0 == c.0 && x.0 .1 == c.1) {
                            let teks = gis::kat(c.0).iter().find(|k| k.0 == sel.1).map(|k| k.1).unwrap_or("— abaikan —");
                            egui::ComboBox::from_id_salt(("gpk", r)).width(230.0).selected_text(teks).show_ui(ui, |ui| {
                                for k in gis::kat(c.0) {
                                    ui.selectable_value(&mut sel.1, k.0.to_string(), k.1);
                                }
                                ui.selectable_value(&mut sel.1, String::new(), "— abaikan —");
                            });
                        }
                        ui.end_row();
                    }
                });
            });
            ui.checkbox(&mut d.sem, "Sembunyikan tabel GIS ini setelah dijadikan pemetaan");
            let lebih = if kl.len() > 300 { " Hanya 300 kelas terbanyak yang ditampilkan; sisanya diabaikan — pilih kolom kelas lain." } else { "" };
            ui.label(RichText::new(format!("Semua kolom atribut ikut ke fitur Pemetaan. Nilai kelas menjadi layer (poligon: kode, dengan tipe = nama kolom kelas). Garis & poligon tanpa Z ditempel ke topografi dan diperhalus ±5 m; titik memakai kolom elevasi / Z bila ada.{lebih}")).small().color(Color32::GRAY));
            ui.separator();
            ui.horizontal(|ui| {
                let tot: usize = kl.iter().map(|c| c.2).sum();
                ui.label(format!("{} kelas · {} objek", gis::ribu(kl.len()), gis::ribu(tot)));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button(RichText::new("Jadikan pemetaan").strong()).clicked() {
                        ok = true;
                    }
                    if ui.button("Batal").clicked() {
                        batal = true;
                    }
                });
            });
        });
        if ok {
            let peta: Vec<((&str, String), String)> = kl.iter().take(300).filter_map(|c| d.pilih.iter().find(|x| x.0 .0 == c.0 && x.0 .1 == c.1).filter(|x| !x.1.is_empty()).map(|x| ((c.0, c.1.clone()), x.1.clone()))).collect();
            let dr = self.drape_sekarang();
            let z0 = if tb.z0.is_finite() { tb.z0 } else { p.origin[2] };
            let mut n = 0;
            let (ck, lk) = (d.ck.clone(), d.lk.clone());
            self.fm_ubah(|fm| n = gis::jadikan(&tj, z0, &ck, &lk, &peta, fm, &|e, nn| dr.z_topo(e, nn)));
            if d.sem && n > 0 {
                self.on.insert(Kunci::Gis(d.i), false);
            }
            self.lapis.insert("fm", true);
            self.fm.dig_pesan = if n > 0 { format!("\"{}\" → {} fitur pemetaan", tb.nm, gis::ribu(n)) } else { "Tidak ada objek yang dijadikan pemetaan".into() };
            self.gis.pesan = vec![(self.fm.dig_pesan.clone(), 0)];
            self.kotor = true;
            return;
        }
        if buka && !batal {
            self.gis.dlg = Some(d);
        }
    }

    fn jendela_atribut_gis(&mut self, ctx: &egui::Context) {
        let Some((ti, bi)) = self.gis.atribut else { return };
        let Some(t) = self.proj.as_ref().and_then(|p| p.lap.gis.get(ti)).cloned() else {
            self.gis.atribut = None;
            return;
        };
        let mut buka = true;
        egui::Window::new(format!("{} · baris {}", t.nm, bi + 1)).id(egui::Id::unique("gisat")).open(&mut buka).default_width(360.0).resizable(true).show(ctx, |ui| {
            egui::ScrollArea::vertical().max_height(420.0).show(ui, |ui| {
                egui::Grid::new("gisat_g").striped(true).num_columns(2).show(ui, |ui| {
                    for (j, k) in t.kolom.iter().enumerate() {
                        let v = t.baris.get(bi).and_then(|r| r.get(j)).map(oreworks::lapangan::teks_nilai).unwrap_or_default();
                        if v.trim().is_empty() {
                            continue;
                        }
                        ui.label(RichText::new(k).color(Color32::GRAY));
                        ui.label(v);
                        ui.end_row();
                    }
                });
            });
        });
        if !buka {
            self.gis.atribut = None;
        }
    }
}

/// tanggal header DBF (lokal)
fn tgl_hari_ini() -> (i32, u32, u32) {
    let iso = crate::ui_impor::waktu_iso();
    let y: i32 = iso.get(0..4).and_then(|s| s.parse().ok()).unwrap_or(2026);
    let m: u32 = iso.get(5..7).and_then(|s| s.parse().ok()).unwrap_or(1);
    let d: u32 = iso.get(8..10).and_then(|s| s.parse().ok()).unwrap_or(1);
    (y, m, d)
}

impl App {
    /// titik & garis layar objek GIS yang tampil: (tabel, baris, titik layar, adalah garis)
    fn gis_layar(&self, rect: egui::Rect, jangkau: f32, garis: bool) -> Vec<(usize, usize, Vec<egui::Pos2>)> {
        let Some(p) = self.proj.as_ref() else { return vec![] };
        let o = p.origin;
        let vp = self.kam.view_proj(rect.width() / rect.height(), jangkau);
        let ke = |q: [f64; 3]| -> Option<egui::Pos2> {
            let c = vp * glam::Vec4::new((q[0] - o[0]) as f32, (q[1] - o[1]) as f32, (q[2] - o[2]) as f32, 1.0);
            if c.w <= 0.0 || c.z / c.w > 1.0 {
                return None;
            }
            Some(egui::pos2(rect.left() + (c.x / c.w * 0.5 + 0.5) * rect.width(), rect.top() + (0.5 - c.y / c.w * 0.5) * rect.height()))
        };
        let mut out = Vec::new();
        let dr = self.drape_sekarang();
        for (ti, t) in p.lap.gis.iter().enumerate() {
            if !self.tampil(Kunci::Gis(ti)) {
                continue;
            }
            let z = |e: f64, n: f64, b: Option<usize>| {
                if let Some(z) = b.and_then(|b| t.z_kolom(b)) {
                    return z;
                }
                let z = dr.z_topo(e, n);
                if z.is_finite() { z + 0.5 } else { t.z0 }
            };
            for (i, g) in t.geom.iter().enumerate() {
                let Some(g) = g else { continue };
                let pt = g.t == "pt" || g.t == "tx";
                if pt == garis {
                    continue;
                }
                for r in &g.c {
                    let st = if garis { (r.len() / 400).max(1) } else { 1 };
                    let s: Vec<egui::Pos2> = r.iter().step_by(st).filter_map(|q| ke([q[0], q[1], z(q[0], q[1], if pt { Some(i) } else { None })])).collect();
                    if !s.is_empty() {
                        out.push((ti, i, s));
                    }
                }
            }
        }
        out
    }

    fn gis_dekat(&self, pos: egui::Pos2, rect: egui::Rect, jangkau: f32, maks: f32, garis: bool) -> Option<(usize, usize)> {
        let mut best = None;
        let mut bd = maks;
        for (ti, i, s) in self.gis_layar(rect, jangkau, false) {
            let d = s[0].distance(pos);
            if d < bd {
                bd = d;
                best = Some((ti, i));
            }
        }
        if best.is_none() && garis {
            for (ti, i, s) in self.gis_layar(rect, jangkau, true) {
                for w in s.windows(2) {
                    let (a, b) = (w[0], w[1]);
                    let v = b - a;
                    let l2 = v.length_sq().max(1.0);
                    let t = ((pos - a).dot(v) / l2).clamp(0.0, 1.0);
                    let d = (a + v * t).distance(pos);
                    if d < bd {
                        bd = d;
                        best = Some((ti, i));
                    }
                }
            }
        }
        best
    }

    /// klik ganda dekat objek GIS = semua atribut; mengembalikan true bila kena
    pub(crate) fn gis_klik_ganda(&mut self, pos: egui::Pos2, rect: egui::Rect, jangkau: f32) -> bool {
        if !self.gis.hover {
            return false;
        }
        match self.gis_dekat(pos, rect, jangkau, 10.0, true) {
            Some(h) => {
                self.gis.atribut = Some(h);
                true
            }
            None => false,
        }
    }

    /// arahkan kursor ke titik GIS = atribut ringkas (`ringkas`)
    pub(crate) fn gis_hover(&self, ui: &egui::Ui, resp: &egui::Response, rect: egui::Rect, jangkau: f32, painter: &egui::Painter) {
        if !self.gis.hover {
            return;
        }
        let Some(pos) = resp.hover_pos() else { return };
        let Some((ti, i)) = self.gis_dekat(pos, rect, jangkau, 9.0, false) else { return };
        let t = &self.proj.as_ref().unwrap().lap.gis[ti];
        static PRI: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| regex::Regex::new(r"(?i)sample|_id$|^id$|nama|name|lith|alt|type|tipe").unwrap());
        let mut ks: Vec<&String> = t.kolom.iter().filter(|k| PRI.is_match(k)).take(4).collect();
        if !t.ck.is_empty() && !ks.contains(&&t.ck) {
            ks.push(&t.ck);
        }
        let mut s = t.nm.clone();
        for k in ks {
            if let Some(v) = t.nilai(i, k) {
                let v = oreworks::lapangan::teks_nilai(v);
                if !v.trim().is_empty() {
                    s += &format!("\n{k}: {v}");
                }
            }
        }
        s += "\nklik ganda = semua atribut";
        let g = painter.layout(s, egui::FontId::proportional(11.5), Color32::WHITE, 320.0);
        let mut a = pos + egui::vec2(14.0, 14.0);
        a.x = a.x.min(rect.right() - g.size().x - 12.0);
        let r = egui::Rect::from_min_size(a, g.size() + egui::vec2(16.0, 10.0));
        painter.rect_filled(r, 5.0, Color32::from_rgba_unmultiplied(0x1b, 0x2a, 0x4e, 0xf0));
        painter.galley(a + egui::vec2(8.0, 5.0), g, Color32::WHITE);
        ui.ctx().request_repaint();
    }
}
