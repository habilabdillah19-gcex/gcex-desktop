//! Project Tree ala Leapfrog (HTML 0.35.0): folder bersarang per kelompok, klik folder = folder aktif (tujuan objek
//! baru, saringan domain Analisis), klik kanan kelompok → Folder baru…, klik kanan folder → Subfolder / Ganti nama /
//! Pindahkan / Hapus, klik kanan objek → Ganti nama… / Pindahkan ke ▸ / Properti… / Hapus…

use crate::tema::{self, Ikon};
use crate::{App, Kunci, Pilihan};
use eframe::egui::{self, Color32, RichText};
use oreworks::pohon::label;
use std::sync::Arc;

/// objek pohon yang bisa masuk folder
#[derive(Clone)]
pub struct ObjPohon {
    /// kunci folder (`wi:nama`, `ms:id`, …)
    pub kunci: String,
    pub k: Option<Kunci>,
    pub ms: Option<(i64, bool)>,
    pub nm: String,
    pub ket: String,
    pub ik: Ikon,
}

#[derive(Clone)]
pub enum Dlg {
    FolderBaru { g: String, par: Option<String> },
    NamaFolder { id: String },
    NamaObj { o: ObjPohon },
}

#[derive(Clone)]
pub enum AksiPf {
    Dialog(Dlg, String),
    HapusFolder(String),
    Aktif(String, Option<String>),
    PindahObj(String, Option<String>),
    PindahFolder(String, Option<String>),
    HapusObj(ObjPohon),
    Properti(Kunci),
    /// ekspor wireframe / solid Studio: "dxf", "obj", "str" (STR + DTM)
    Ekspor(ObjPohon, &'static str),
}

#[derive(Default)]
pub struct StatePf {
    pub dlg: Option<(Dlg, String, String)>,
    pub aksi: Vec<AksiPf>,
    kenal: Option<std::collections::HashSet<String>>,
}

impl StatePf {
    pub fn reset(&mut self) {
        *self = StatePf::default();
    }
}

impl App {
    /// semua kunci objek berfolder + kelompoknya (`semuaKunci`)
    pub(crate) fn pf_semua(&self) -> Vec<(String, &'static str)> {
        let mut v = Vec::new();
        let Some(p) = &self.proj else { return v };
        v.extend(p.dataset.iter().filter(|d| !d.pemetaan).map(|d| (format!("ds:{}", d.nm), "bor")));
        v.extend(p.permukaan.iter().map(|s| (format!("sf:{}", s.nm), "sf")));
        v.extend(p.lap.orto.iter().filter(|o| !o.dihapus).map(|o| (format!("or:{}", o.nm), "or")));
        v.extend(p.wireframe.iter().filter(|w| !w.dihapus && w.ms.is_none()).map(|w| (format!("wi:{}", w.nm), "wi")));
        v.extend(self.ms.data.l.iter().filter(|m| m.par.is_none_or(|pa| !self.ms.data.l.iter().any(|x| x.id == pa))).map(|m| (format!("ms:{}", m.id), "ms")));
        v.extend(p.lap.struktur.iter().filter(|s| !s.usulan).map(|s| (kunci_str(s), "st:b")));
        v.extend(p.lap.gis.iter().map(|t| (format!("gis:{}", t.nm), "gis")));
        v
    }

    /// tiap bingkai: objek baru masuk folder aktif, lalu jalankan aksi menu
    pub(crate) fn pf_tick(&mut self, ctx: &egui::Context) {
        let semua = self.pf_semua();
        match &mut self.pfs.kenal {
            None => self.pfs.kenal = Some(semua.iter().map(|x| x.0.clone()).collect()),
            Some(k) => {
                for (kk, g) in &semua {
                    if k.insert(kk.clone()) {
                        self.pf.masukkan_baru(kk, g);
                    }
                }
            }
        }
        for a in std::mem::take(&mut self.pfs.aksi) {
            self.pf_jalankan(a);
        }
        self.pf_dialog(ctx);
    }

    fn pf_jalankan(&mut self, a: AksiPf) {
        match a {
            AksiPf::Dialog(d, teks) => {
                let judul = match &d {
                    Dlg::FolderBaru { g, .. } => format!("Nama folder baru di {}", label(g)),
                    Dlg::NamaFolder { .. } => "Nama folder".into(),
                    Dlg::NamaObj { o } => format!("Nama baru untuk \"{}\"", o.nm),
                };
                self.pfs.dlg = Some((d, judul, teks));
            }
            AksiPf::HapusFolder(id) => {
                let Some(f) = self.pf.folder(&id).cloned() else { return };
                let isi = self.pf.f.iter().filter(|x| x.par.as_deref() == Some(id.as_str())).count();
                let ya = std::env::var_os("OW_UJI_EKSPOR").is_some()
                    || rfd::MessageDialog::new()
                        .set_title("Hapus folder")
                        .set_description(format!(
                            "Hapus folder \"{}\"? Isinya{} dipindah ke {}; objeknya tidak dihapus.",
                            f.nm,
                            if isi > 0 { format!(" (termasuk {isi} subfolder)") } else { String::new() },
                            if f.par.is_some() { "folder induknya" } else { "luar folder" }
                        ))
                        .set_buttons(rfd::MessageButtons::YesNo)
                        .show()
                        == rfd::MessageDialogResult::Yes;
                if ya {
                    self.pf.hapus(&id);
                    self.pf_ubah();
                }
            }
            AksiPf::Aktif(g, f) => {
                match f {
                    Some(f) => self.pf.act.insert(g, f),
                    None => self.pf.act.remove(&g),
                };
                self.kotor = true;
            }
            AksiPf::PindahObj(k, f) => {
                self.pf.pindah_objek(&k, f.as_deref());
                self.pf_ubah();
            }
            AksiPf::PindahFolder(id, ke) => {
                if !self.pf.pindah_folder(&id, ke.as_deref()) {
                    self.pesan = "Folder tidak bisa dipindah ke dirinya sendiri / subfoldernya.".into();
                }
                self.pf_ubah();
            }
            AksiPf::Properti(k) => self.pilih = Pilihan::Objek(k),
            AksiPf::HapusObj(o) => self.pf_hapus_obj(o),
            AksiPf::Ekspor(o, fx) => self.pf_ekspor(&o, fx),
        }
    }

    /// klik kanan → Ekspor (HTML: Ekspor DXF / OBJ / STR+DTM)
    fn pf_ekspor(&mut self, o: &ObjPohon, fx: &'static str) {
        if let Some((id, _)) = o.ms {
            self.ms.data.cur = Some(id);
            self.ms_ekspor(fx);
            self.pesan = self.ms.pesan.clone();
            return;
        }
        let Some(Kunci::Wireframe(i)) = o.k else { return };
        let Some(w) = self.proj.as_ref().and_then(|p| p.wireframe.get(i)).cloned() else { return };
        self.im_ekspor_pub(vec![(w.nm.clone(), w.v, w.t)], fx, &w.nm);
    }

    fn pf_ubah(&mut self) {
        self.kotor = true;
    }

    fn pf_dialog(&mut self, ctx: &egui::Context) {
        let Some((d, judul, mut teks)) = self.pfs.dlg.take() else { return };
        let mut ok = false;
        let mut batal = false;
        egui::Modal::new(egui::Id::unique("pf-dlg")).show(ctx, |ui| {
            ui.set_width(320.0);
            ui.label(RichText::new(&judul).strong());
            ui.add_space(6.0);
            let r = ui.add(egui::TextEdit::singleline(&mut teks).desired_width(300.0));
            r.request_focus();
            if ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                ok = true;
            }
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if ui.button("OK").clicked() {
                    ok = true;
                }
                if ui.button("Batal").clicked() || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                    batal = true;
                }
            });
        });
        let v = teks.trim().to_string();
        if batal {
            return;
        }
        if !ok {
            self.pfs.dlg = Some((d, judul, teks));
            return;
        }
        if v.is_empty() {
            return;
        }
        match d {
            Dlg::FolderBaru { g, par } => {
                self.pf.baru(&g, &v, par.as_deref());
                if let Some(pa) = par {
                    self.buka.insert(format!("pf:{pa}"), true);
                }
                self.buka.insert(pohon_id(&g).into(), true);
            }
            Dlg::NamaFolder { id } => self.pf.ganti_nama(&id, &v),
            Dlg::NamaObj { o } => self.pf_ganti_nama(o, v),
        }
        self.pf_ubah();
    }

    fn pf_ganti_nama(&mut self, o: ObjPohon, v: String) {
        if v == o.nm {
            return;
        }
        let lama = o.kunci.clone();
        let mut baru = None;
        if let Some((id, _)) = o.ms {
            if let Some(m) = self.ms.data.l.iter_mut().find(|m| m.id == id) {
                m.nm = v.clone();
            }
        } else if let (Some(k), Some(p)) = (o.k, self.proj.as_mut()) {
            match k {
                Kunci::Wireframe(i) => {
                    Arc::make_mut(p).wireframe[i].nm = v.clone();
                    baru = Some(format!("wi:{v}"));
                }
                Kunci::Orto(i) => {
                    let pp = Arc::make_mut(p);
                    if let Some(g) = self.ot.gt.remove(&pp.lap.orto[i].nm) {
                        self.ot.gt.insert(v.clone(), g);
                    }
                    pp.lap.orto[i].nm = v.clone();
                    baru = Some(format!("or:{v}"));
                }
                Kunci::Gis(i) => {
                    Arc::make_mut(p).lap.gis[i].nm = v.clone();
                    self.gis.versi += 1;
                    baru = Some(format!("gis:{v}"));
                }
                Kunci::Struktur(i) => {
                    let mut l = self.str_list_on();
                    if let Some(s) = l.get_mut(i) {
                        s.nm = v.clone();
                        self.str_ganti(l);
                    }
                }
                _ => {
                    self.pesan = "Ganti nama belum didukung untuk objek ini.".into();
                    return;
                }
            }
        }
        if let Some(b) = baru {
            self.pf.ganti_kunci(&lama, &b);
            if let Some(k) = &mut self.pfs.kenal {
                k.insert(b);
            }
        }
        self.item.retain(|kk, _| Some(*kk) != o.k);
        self.kotor = true;
    }

    fn pf_hapus_obj(&mut self, o: ObjPohon) {
        let tanya = |t: String| std::env::var_os("OW_UJI_EKSPOR").is_some() || rfd::MessageDialog::new().set_title("Hapus").set_description(t).set_buttons(rfd::MessageButtons::YesNo).show() == rfd::MessageDialogResult::Yes;
        if let Some((id, _)) = o.ms {
            if tanya(format!("Hapus solid \"{}\"?", o.nm)) {
                self.ms_hapus(id);
            }
            return;
        }
        let Some(p) = self.proj.clone() else { return };
        match o.k {
            Some(Kunci::Wireframe(i)) => {
                if tanya(format!("Hapus wireframe \"{}\"?", o.nm)) {
                    let mut b = crate::ui_wireframe::UbahWf::dari(&p.wireframe[i]);
                    b.dihapus = true;
                    self.wf_ubah = Some((i, b));
                }
            }
            Some(Kunci::Orto(i)) => {
                if tanya(format!("Hapus ortofoto \"{}\"?", o.nm)) {
                    let mut b = p.lap.orto[i].clone();
                    b.dihapus = true;
                    self.orto_ubah = Some((i, b));
                    self.terapkan_orto();
                }
            }
            Some(Kunci::Struktur(i)) => {
                if tanya(format!("Hapus bidang struktur \"{}\"?", o.nm)) {
                    let mut l = self.str_list_on();
                    if i < l.len() {
                        self.bt_catat(vec![(i, oreworks::batal::Isi::Str(l[i].clone()))]);
                        l.remove(i);
                        self.str_ganti(l);
                    }
                }
            }
            _ => self.pesan = "Hapus objek ini lewat panel Properti / menunya.".into(),
        }
    }

    /// keterangan kepala kelompok: folder aktif
    pub(crate) fn pf_ket(&self, g: &str) -> String {
        self.pf.act.get(g).map(|a| format!("folder: {}", self.pf.jalur(a))).unwrap_or_default()
    }

    /// kepala kelompok (centang semua objek) + isi berfolder; `grup_daftar` versi folder
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn grup_berfolder(&mut self, ui: &mut egui::Ui, g: &str, id: &str, judul: &str, ik: Ikon, objs: &[ObjPohon], cocok: &dyn Fn(&str) -> bool) -> bool {
        let kunci: Vec<Kunci> = objs.iter().filter_map(|o| o.k).collect();
        let ck = crate::ui_pohon::Cek::dari(kunci.iter().map(|&k| self.tampil(k)));
        // kelompok tanpa isi cukup satu baris; Wireframe tetap terbuka karena memuat Solid Studio
        let ks = objs.is_empty() && self.pf.di_grup(g).is_empty();
        let ket = if ks { "kosong".into() } else { self.pf_ket(g) };
        let (b, c) = self.baris(ui, id, 0, !ks || g == "wi", Some(ck), ik, judul, &ket, None, ks);
        if let Some(v) = c {
            for &k in &kunci {
                self.set_on(k, v);
            }
        }
        if let Some(r) = self.pf_resp.take() {
            self.menu_grup(&r, g);
        }
        if b {
            self.grup_folder(ui, g, 1, objs, cocok);
        }
        b
    }

    /// baris kelompok berfolder + isinya (folder bersarang dulu, lalu objek di luar folder)
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn grup_folder(&mut self, ui: &mut egui::Ui, g: &str, dalam: usize, objs: &[ObjPohon], cocok: &dyn Fn(&str) -> bool) {
        self.folder_isi(ui, g, None, dalam, objs, cocok);
    }

    fn folder_isi(&mut self, ui: &mut egui::Ui, g: &str, par: Option<&str>, dalam: usize, objs: &[ObjPohon], cocok: &dyn Fn(&str) -> bool) {
        let anak: Vec<(String, String)> = self.pf.anak(g, par).iter().map(|f| (f.id.clone(), f.nm.clone())).collect();
        for (fid, nm) in anak {
            let di: Vec<&ObjPohon> = objs.iter().filter(|o| self.pf.m.get(&o.kunci).is_some_and(|m| self.pf.di_dalam(Some(m), &fid))).collect();
            let ks: Vec<Kunci> = di.iter().filter_map(|o| o.k).collect();
            let aktif = self.pf.act.get(g) == Some(&fid);
            let n = di.len();
            let ket = format!("{}{}", if n > 0 { format!("{n} objek") } else { "kosong".into() }, if aktif { " · aktif" } else { "" });
            let ck = (!ks.is_empty()).then(|| crate::ui_pohon::Cek::dari(ks.iter().map(|&k| self.tampil(k))));
            let (b, c) = self.baris(ui, &format!("pf:{fid}"), dalam, true, ck, Ikon::Folder, &nm, &ket, None, false);
            if let Some(v) = c {
                for k in ks {
                    self.set_on(k, v);
                }
            }
            if let Some(r) = self.pf_resp.take() {
                if r.clicked() {
                    self.pfs.aksi.push(AksiPf::Aktif(g.into(), (!aktif).then(|| fid.clone())));
                }
                self.menu_folder(&r, g, &fid, &nm, aktif);
            }
            if b {
                self.folder_isi(ui, g, Some(&fid), dalam + 1, objs, cocok);
            }
        }
        for o in objs {
            let fid = self.pf.m.get(&o.kunci).filter(|f| self.pf.folder(f).is_some_and(|x| x.g == g)).cloned();
            if fid.as_deref() != par || !cocok(&o.nm) {
                continue;
            }
            match (o.k, o.ms) {
                (Some(k), _) => self.daun(ui, k, dalam, o.ik, &o.nm, &o.ket),
                (None, Some((id, on))) => {
                    let (_, c) = self.baris(ui, &format!("ms:{id}"), dalam, false, Some(crate::ui_pohon::Cek::b(on)), o.ik, &o.nm, &o.ket, None, false);
                    if let Some(v) = c {
                        self.ms_tampil(id, v);
                    }
                }
                _ => continue,
            }
            if let Some(r) = self.pf_resp.take() {
                self.menu_obj(&r, g, o);
            }
        }
    }

    /// menu klik kanan kepala kelompok
    pub(crate) fn menu_grup(&mut self, r: &egui::Response, g: &str) {
        let aktif = self.pf.act.contains_key(g);
        let mut a = Vec::new();
        r.context_menu(|ui| {
            if ui.button("Folder baru…").clicked() {
                a.push(AksiPf::Dialog(Dlg::FolderBaru { g: g.into(), par: None }, format!("Folder {}", self.pf.di_grup(g).len() + 1)));
                ui.close();
            }
            if aktif && ui.button("Lepas folder aktif").clicked() {
                a.push(AksiPf::Aktif(g.into(), None));
                ui.close();
            }
        });
        if r.clicked() && aktif {
            a.push(AksiPf::Aktif(g.into(), None));
        }
        self.pfs.aksi.extend(a);
    }

    fn menu_folder(&mut self, r: &egui::Response, g: &str, fid: &str, nm: &str, aktif: bool) {
        let mut a = Vec::new();
        let tujuan: Vec<(String, String)> = self.pf.di_grup(g).iter().filter(|f| f.id != fid && !self.pf.di_dalam(Some(&f.id), fid)).map(|f| (f.id.clone(), self.pf.jalur(&f.id))).collect();
        r.context_menu(|ui| {
            ui.label(RichText::new(format!("Folder {nm}")).small().color(tema::redup()));
            if ui.button(if aktif { "Lepas folder aktif" } else { "Jadikan folder aktif" }).clicked() {
                a.push(AksiPf::Aktif(g.into(), (!aktif).then(|| fid.to_string())));
                ui.close();
            }
            if ui.button("Subfolder baru…").clicked() {
                a.push(AksiPf::Dialog(Dlg::FolderBaru { g: g.into(), par: Some(fid.into()) }, "Subfolder".into()));
                ui.close();
            }
            if ui.button("Ganti nama…").clicked() {
                a.push(AksiPf::Dialog(Dlg::NamaFolder { id: fid.into() }, nm.into()));
                ui.close();
            }
            ui.menu_button("Pindahkan ke", |ui| {
                if ui.button("(luar folder)").clicked() {
                    a.push(AksiPf::PindahFolder(fid.into(), None));
                    ui.close();
                }
                for (id, j) in &tujuan {
                    if ui.button(j).clicked() {
                        a.push(AksiPf::PindahFolder(fid.into(), Some(id.clone())));
                        ui.close();
                    }
                }
            });
            ui.separator();
            if ui.button(RichText::new("Hapus folder…").color(crate::tema::jelas(Color32::from_rgb(0xc6, 0x28, 0x28)))).clicked() {
                a.push(AksiPf::HapusFolder(fid.into()));
                ui.close();
            }
        });
        self.pfs.aksi.extend(a);
    }

    fn menu_obj(&mut self, r: &egui::Response, g: &str, o: &ObjPohon) {
        let mut a = Vec::new();
        let tujuan: Vec<(String, String)> = self.pf.di_grup(g).iter().map(|f| (f.id.clone(), self.pf.jalur(&f.id))).collect();
        let bisa_nama = o.ms.is_some() || matches!(o.k, Some(Kunci::Wireframe(_) | Kunci::Orto(_) | Kunci::Gis(_) | Kunci::Struktur(_)));
        let bisa_hapus = o.ms.is_some() || matches!(o.k, Some(Kunci::Wireframe(_) | Kunci::Orto(_) | Kunci::Struktur(_)));
        let di = self.pf.m.get(&o.kunci).cloned();
        r.context_menu(|ui| {
            ui.label(RichText::new(&o.nm).small().color(tema::redup()));
            if ui.add_enabled(bisa_nama, egui::Button::new("Ganti nama…")).clicked() {
                a.push(AksiPf::Dialog(Dlg::NamaObj { o: o.clone() }, o.nm.clone()));
                ui.close();
            }
            if let Some(k) = o.k {
                if ui.button("Properti…").clicked() {
                    a.push(AksiPf::Properti(k));
                    ui.close();
                }
            }
            ui.menu_button("Pindahkan ke", |ui| {
                if ui.add_enabled(di.is_some(), egui::Button::new("(luar folder)")).clicked() {
                    a.push(AksiPf::PindahObj(o.kunci.clone(), None));
                    ui.close();
                }
                if tujuan.is_empty() {
                    ui.label(RichText::new("belum ada folder — klik kanan kelompok → Folder baru…").small().color(tema::redup()));
                }
                for (id, j) in &tujuan {
                    if ui.add_enabled(di.as_deref() != Some(id.as_str()), egui::Button::new(j)).clicked() {
                        a.push(AksiPf::PindahObj(o.kunci.clone(), Some(id.clone())));
                        ui.close();
                    }
                }
            });
            if o.ms.is_some() || matches!(o.k, Some(Kunci::Wireframe(_))) {
                ui.menu_button("Ekspor", |ui| {
                    for (fx, l) in [("dxf", "DXF (3DFACE)"), ("obj", "OBJ"), ("str", "STR + DTM (Surpac)")] {
                        if ui.button(l).clicked() {
                            a.push(AksiPf::Ekspor(o.clone(), fx));
                            ui.close();
                        }
                    }
                });
            }
            if bisa_hapus {
                ui.separator();
                if ui.button(RichText::new("Hapus…").color(crate::tema::jelas(Color32::from_rgb(0xc6, 0x28, 0x28)))).clicked() {
                    a.push(AksiPf::HapusObj(o.clone()));
                    ui.close();
                }
            }
        });
        self.pfs.aksi.extend(a);
    }
}

/// kunci folder bidang struktur (`stb:id`, atau nama bila tanpa id)
pub fn kunci_str(s: &oreworks::lapangan::Struktur) -> String {
    format!("stb:{}", s.id)
}

/// id baris pohon kepala kelompok
pub fn pohon_id(g: &str) -> &'static str {
    match g {
        "bor" => "bor",
        "sf" => "sf",
        "or" => "orto",
        "wi" => "wf",
        "ms" => "solid",
        "st:b" => "str2",
        "gis" => "gis",
        _ => "",
    }
}

