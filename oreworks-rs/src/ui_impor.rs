//! Project baru & impor permukaan (topografi / desain pit) dari `.str` / `.dxf` / `.txt`,
//! memakai pembaca yang diport dari versi HTML (`oreworks::impor`).

use crate::{App, Kunci, Pesan};
use eframe::egui;
use oreworks::format::Mentah;
use oreworks::impor::{baca_permukaan, origin_dari, Impor};
use oreworks::model::{JenisPermukaan, Permukaan, Project};
use std::path::PathBuf;
use std::sync::Arc;

impl App {
    /// Project kosong di memori (berkas dibuat saat pertama kali disimpan).
    pub(crate) fn project_baru(&mut self) {
        let mut p = Project::dari_mentah(Mentah { info: Default::default(), bagian: oreworks::simpan::templat_bagian() }).expect("project kosong");
        p.nama = "Project baru".into();
        p.dibuat = waktu_iso();
        self.angkatan += 1;
        self.path = None;
        self.bor.lepas();
        self.pasang_project(p);
        self.pesan = "Project baru · impor permukaan lewat menu Permukaan".into();
        self.status = "Siap".into();
    }

    pub(crate) fn dialog_impor_permukaan(&mut self, pit: bool, ctx: &egui::Context) {
        // OW_UJI_IMPOR: daftar berkas (dipisah ';') tanpa dialog (hanya untuk uji GUI otomatis)
        let uji = std::env::var("OW_UJI_IMPOR").ok().filter(|v| !v.is_empty()).map(|v| v.split(';').map(PathBuf::from).collect::<Vec<_>>()).or_else(|| crate::ui_kursor::berkas_demo().map(|p| vec![p]));
        let Some(fs) = uji.or_else(|| rfd::FileDialog::new()
            .set_title(if pit { "Impor desain pit" } else { "Impor topografi" })
            .add_filter("String / DXF", &["str", "dxf", "txt"])
            .pick_files())
        else {
            return;
        };
        if self.proj.is_none() {
            self.project_baru();
        }
        self.impor_permukaan(fs, pit, ctx);
    }

    pub(crate) fn impor_permukaan(&mut self, fs: Vec<PathBuf>, pit: bool, ctx: &egui::Context) {
        let (tx, ctx, angkatan) = (self.tx.clone(), ctx.clone(), self.angkatan);
        self.pesan = format!("Membaca {} berkas…", fs.len());
        let atur = self.atur_besar;
        // `sfBorBox`: batas lubang bor aktif (dataset yang tampil; Append tidak menimpa Hole_ID sama)
        let kotak = self.proj.as_ref().and_then(|p| {
            let mut m: std::collections::HashMap<&str, &oreworks::model::Lubang> = Default::default();
            for (i, d) in p.dataset.iter().enumerate() {
                if !self.on.get(&Kunci::Dataset(i)).copied().unwrap_or(d.on) {
                    continue;
                }
                let append = d.append;
                for h in &d.lubang {
                    if append && m.contains_key(h.id.as_str()) {
                        continue;
                    }
                    m.insert(&h.id, h);
                }
            }
            let mut b = [f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY];
            for q in m.values().flat_map(|h| h.p.iter()) {
                let (x, y) = (q[0] + p.origin[0], q[1] + p.origin[1]);
                b = [b[0].min(x), b[1].max(x), b[2].min(y), b[3].max(y)];
            }
            b[0].is_finite().then_some(b)
        });
        let jenis = if pit { JenisPermukaan::Pit } else { JenisPermukaan::Topo }.nama();
        // titik acuan seperti `OSETF`: project kosong memakai berkas pertama yang terbaca
        let origin0 = self.proj.as_ref().filter(|p| !(p.permukaan.is_empty() && p.dataset.is_empty() && p.origin == [0.0; 3])).map(|p| p.origin);
        std::thread::spawn(move || {
            let mut origin = origin0;
            let aliran = oreworks::impor::perlu_aliran(&fs, &atur);
            let hasil = fs
                .iter()
                .map(|f| {
                    let nm = f.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
                    let mut h = if aliran { oreworks::impor::baca_permukaan_besar(f, &atur, kotak, jenis) } else { baca_permukaan(f) };
                    if let Ok(im) = h.as_mut() {
                        let o = *origin.get_or_insert(oreworks::impor::origin_dari(im.pusat));
                        im.bawaan(pit, o);
                    }
                    (nm, h)
                })
                .collect();
            let _ = tx.send(Pesan::Impor { angkatan, pit, hasil });
            ctx.request_repaint();
        });
    }

    /// Hasil baca masuk: tambahkan ke project (origin project kosong ditetapkan seperti `OSETF`).
    pub(crate) fn terima_impor(&mut self, pit: bool, hasil: Vec<(String, anyhow::Result<Impor>)>) {
        let Some(arc) = self.proj.as_mut() else { return };
        let p = Arc::make_mut(arc);
        let (mut catatan, mut titik, mut satu) = (Vec::new(), 0usize, String::new());
        let n0 = p.permukaan.len();
        for (nm, h) in hasil {
            match h {
                Ok(im) => {
                    let kosong = p.permukaan.is_empty() && p.dataset.is_empty() && p.origin == [0.0; 3];
                    if kosong {
                        p.origin = origin_dari(im.pusat);
                    }
                    let jauh = ((im.pusat[0] - p.origin[0]).powi(2) + (im.pusat[1] - p.origin[1]).powi(2)).sqrt();
                    let jenis = if pit { JenisPermukaan::Pit } else { JenisPermukaan::Topo };
                    if jauh > 5000.0 {
                        catatan.push(format!("{} berjarak {:.0} km dari data, cek sistem koordinat", im.nm, jauh / 1000.0));
                    }
                    titik += im.n;
                    satu = format!("{} ({}): {} titik", im.nm, jenis.nama(), oreworks::fmt_ribu(im.n));
                    if !im.ket.is_empty() {
                        catatan.push(im.ket.clone());
                    }
                    p.permukaan.push(Permukaan {
                        nm: im.nm,
                        jenis,
                        on: true,
                        warna: jenis.warna(),
                        opasitas: if pit { 0.85 } else { 0.7 },
                        warna_elev: false,
                        max_e: im.max_e,
                        max_em: im.max_em,
                        kt: im.kt,
                        tri: None,
                        garis: im.garis,
                        baru: None,
                    });
                }
                Err(e) => catatan.push(format!("{nm}: {e:#}")),
            }
        }
        let n1 = p.permukaan.len();
        if n1 > n0 {
            if let Some(c) = &self.cache {
                self.cache = Some(Arc::new(c.perluas(n1)));
            }
            for i in n0..n1 {
                self.on.insert(Kunci::Permukaan(i), true);
            }
            self.pilih = crate::Pilihan::Objek(Kunci::Permukaan(n1 - 1));
            self.perlu_pas = true;
            self.kotor = true;
        }
        let ringkas = match n1 - n0 {
            0 => String::new(),
            1 => satu,
            k => format!("{k} permukaan diimpor: {} titik", oreworks::fmt_ribu(titik)),
        };
        self.pesan = std::iter::once(ringkas).chain(catatan).filter(|t| !t.is_empty()).collect::<Vec<_>>().join(" · ");
    }
}

/// Berkas yang dibaca sebagai permukaan (string / DXF), bukan project.
pub(crate) fn berkas_permukaan(p: &std::path::Path) -> bool {
    matches!(p.extension().and_then(|e| e.to_str()).map(|e| e.to_ascii_lowercase()).as_deref(), Some("str" | "dxf" | "txt"))
}

/// Waktu sekarang ISO-8601 UTC seperti `new Date().toISOString()`.
pub(crate) fn waktu_iso() -> String {
    let d = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default();
    let (s, ms) = (d.as_secs() as i64, d.subsec_millis());
    let (hari, det) = (s.div_euclid(86_400), s.rem_euclid(86_400));
    // tanggal sipil dari jumlah hari sejak 1970-01-01 (algoritme Howard Hinnant)
    let z = hari + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let dd = doy - (153 * mp + 2) / 5 + 1;
    let mm = if mp < 10 { mp + 3 } else { mp - 9 };
    let yy = yoe + era * 400 + (mm <= 2) as i64;
    format!("{yy:04}-{mm:02}-{dd:02}T{:02}:{:02}:{:02}.{ms:03}Z", det / 3600, det % 3600 / 60, det % 60)
}
