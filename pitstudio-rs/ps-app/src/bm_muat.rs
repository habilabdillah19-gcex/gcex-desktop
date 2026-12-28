//! Impor block model besar: perkiraan memori dari header, lalu pilihan jendela XY / RL sebelum memuat.
use super::*;
use ps_core::mdl::{self, OpsiMdl};
use std::path::PathBuf;

pub struct Pilihan {
    path: PathBuf,
    nama: String,
    n: usize,
    byte: u64,
    tersedia: Option<u64>,
    /// seluruh model menurut header: [x0, x1, y0, y1, z0, z1]
    model: [f64; 6],
    jendela: [f64; 6],
    batas_xy: bool,
    batas_z: bool,
}

impl Pilihan {
    fn opsi(&self) -> OpsiMdl {
        let j = self.jendela;
        OpsiMdl {
            kotak: self.batas_xy.then_some([j[0], j[1], j[2], j[3]]),
            z_min: self.batas_z.then_some(j[4]),
            z_maks: self.batas_z.then_some(j[5]),
        }
    }
    /// bagian model di dalam jendela (perkiraan: blok dianggap tersebar merata)
    fn bagian(&self) -> f64 {
        let irisan = |a: usize| {
            let (m0, m1) = (self.model[2 * a], self.model[2 * a + 1]);
            let l = self.jendela[2 * a + 1].min(m1) - self.jendela[2 * a].max(m0);
            if m1 > m0 { (l / (m1 - m0)).clamp(0.0, 1.0) } else { 1.0 }
        };
        let xy = if self.batas_xy { irisan(0) * irisan(1) } else { 1.0 };
        xy * if self.batas_z { irisan(2) } else { 1.0 }
    }
}

/// Baca header saja. `Ok(None)` = cukup kecil, muat langsung.
pub fn siapkan(path: PathBuf) -> Result<Option<Pilihan>, String> {
    let nama = path.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    let mut f = std::fs::File::open(&path).map_err(|e| format!("{nama}: {e}"))?;
    let ukuran = f.metadata().map(|m| m.len()).map_err(|e| format!("{nama}: {e}"))?;
    let k = mdl::baca_kepala(&mut f, &nama)?;
    let (n, byte) = mdl::perkiraan(&k, ukuran);
    let ambang = std::env::var("PITSTUDIO_BM_AMBANG_MB").ok().and_then(|v| v.parse().ok()).unwrap_or(1024u64);
    if byte <= ambang * 1024 * 1024 {
        return Ok(None);
    }
    let (o, e) = (k.origin, k.extent);
    let model = [o[0], o[0] + e[0], o[1], o[1] + e[1], o[2], o[2] + e[2]];
    Ok(Some(Pilihan { path, nama, n, byte, tersedia: memori_tersedia(), model, jendela: model, batas_xy: false, batas_z: false }))
}

#[cfg(windows)]
fn memori_tersedia() -> Option<u64> {
    #[repr(C)]
    struct Status {
        panjang: u32,
        muatan: u32,
        total_fisik: u64,
        bebas_fisik: u64,
        lain: [u64; 5],
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GlobalMemoryStatusEx(p: *mut Status) -> i32;
    }
    let mut s = Status { panjang: std::mem::size_of::<Status>() as u32, muatan: 0, total_fisik: 0, bebas_fisik: 0, lain: [0; 5] };
    // SAFETY: struktur MEMORYSTATUSEX berukuran benar dan `panjang` diisi sebelum dipanggil.
    (unsafe { GlobalMemoryStatusEx(&mut s) } != 0).then_some(s.bebas_fisik)
}

#[cfg(not(windows))]
fn memori_tersedia() -> Option<u64> {
    let s = std::fs::read_to_string("/proc/meminfo").ok()?;
    let kb: u64 = s.lines().find(|l| l.starts_with("MemAvailable:"))?.split_whitespace().nth(1)?.parse().ok()?;
    Some(kb * 1024)
}

fn gb(b: f64) -> String {
    angka(b / (1u64 << 30) as f64, 1)
}

impl App {
    pub(super) fn jendela_bm(&mut self, ctx: &egui::Context) {
        let Some(mut p) = self.bm_pilih.take() else { return };
        let (mut muat, mut batal) = (false, false);
        // batas data yang sudah dimuat: desain lebih dulu, kalau tidak ada baru topografi
        let data = [impor::Jenis::Desain, impor::Jenis::Topo].into_iter().find_map(|j| {
            self.lapisan.iter().filter(|l| l.jenis == j).filter_map(|l| l.kotak()).reduce(|a, b| {
                [a[0].min(b[0]), a[1].max(b[1]), a[2].min(b[2]), a[3].max(b[3]), a[4].min(b[4]), a[5].max(b[5])]
            })
        });
        egui::Window::new(t("Muat block model besar")).id(egui::Id::unique("bm_muat")).collapsible(false).resizable(false).anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO).show(ctx, |ui| {
            ui.strong(&p.nama);
            ui.label(tr!("Perkiraan seluruh model: {} blok · {} GB memori", angka(p.n as f64, 0), gb(p.byte as f64)));
            if let Some(b) = p.tersedia {
                ui.label(tr!("Memori bebas komputer ini: {} GB", gb(b as f64)));
            }
            ui.separator();
            let mut ubah = [false; 2];
            ui.checkbox(&mut p.batas_xy, t("Batasi area XY"));
            ui.add_enabled_ui(p.batas_xy, |ui| {
                egui::Grid::new("bm_muat_xy").show(ui, |ui| {
                    for (i, nm) in ["X min", "X maks", "Y min", "Y maks"].into_iter().enumerate() {
                        ui.label(t(nm));
                        ubah[0] |= ui.add(egui::DragValue::new(&mut p.jendela[i]).speed(5.0).max_decimals(1)).changed();
                        if i % 2 == 1 {
                            ui.end_row();
                        }
                    }
                });
            });
            ui.checkbox(&mut p.batas_z, t("Batasi rentang RL"));
            ui.add_enabled_ui(p.batas_z, |ui| {
                ui.horizontal(|ui| {
                    for (i, nm) in [(4, "RL min"), (5, "RL maks")] {
                        ui.label(t(nm));
                        ubah[1] |= ui.add(egui::DragValue::new(&mut p.jendela[i]).speed(1.0).max_decimals(1)).changed();
                    }
                });
            });
            if let Some(d) = data {
                if ui.button(t("Pakai batas desain / topografi")).clicked() {
                    p.jendela[..4].copy_from_slice(&d[..4]);
                    p.batas_xy = true;
                }
            }
            ui.separator();
            let perlu = p.byte as f64 * p.bagian();
            ui.label(tr!("Yang akan dimuat: ± {} blok · ± {} GB (perkiraan, blok dianggap merata)", angka(p.n as f64 * p.bagian(), 0), gb(perlu)));
            if p.tersedia.is_some_and(|b| perlu > b as f64 * 0.8) {
                ui.colored_label(egui::Color32::from_rgb(0xe0, 0x31, 0x31), t("Kemungkinan tidak muat di memori komputer ini. Persempit area atau rentang RL."));
            }
            ui.horizontal(|ui| {
                muat = ui.button(t("Muat")).clicked();
                batal = ui.button(t("Batal")).clicked();
            });
        });
        if muat {
            let m = impor::mulai_opsi(impor::Jenis::Bm, p.path.clone(), p.opsi());
            self.pesan = tr!("Membaca {} …", m.nama);
            self.muat = Some(m);
        } else if !batal {
            self.bm_pilih = Some(p);
        }
    }

    /// `true` bila berkas ditangani di sini (jendela pilihan terbuka atau header tidak terbaca).
    pub(super) fn tahan_bm_besar(&mut self, path: &std::path::Path) -> bool {
        match siapkan(path.to_path_buf()) {
            Ok(None) => false,
            Ok(p) => {
                self.bm_pilih = p;
                true
            }
            Err(e) => {
                self.pesan = tr!("Gagal membaca: {}", e);
                laporkan_galat(t("Impor berkas gagal"), &e);
                true
            }
        }
    }
}
