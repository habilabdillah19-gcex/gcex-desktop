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
        self.pasang_project(p);
        self.pesan = "Project baru · impor permukaan lewat menu Permukaan".into();
    }

    pub(crate) fn dialog_impor_permukaan(&mut self, pit: bool, ctx: &egui::Context) {
        // OW_UJI_IMPOR: daftar berkas (dipisah ';') tanpa dialog (hanya untuk uji GUI otomatis)
        let uji = std::env::var("OW_UJI_IMPOR").ok().map(|v| v.split(';').map(PathBuf::from).collect::<Vec<_>>());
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
        std::thread::spawn(move || {
            let hasil = fs.iter().map(|f| (f.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default(), baca_permukaan(f))).collect();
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
                    p.permukaan.push(Permukaan {
                        nm: im.nm,
                        jenis,
                        on: true,
                        warna: jenis.warna(),
                        opasitas: if pit { 0.85 } else { 0.7 },
                        warna_elev: false,
                        max_e: 0.0,
                        max_em: None,
                        kt_auto: None,
                        tri: None,
                        garis: im.garis,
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
fn waktu_iso() -> String {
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
