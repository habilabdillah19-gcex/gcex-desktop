//! Ore Works (Rust + egui + wgpu) — tahap 2: tata letak & UI/UX mengikuti Ore Works HTML,
//! ortofoto, struktur, pemetaan, titik pick-up, arsip GIS, kampanye.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod tema;
mod ui_analisis;
mod ui_geokimia;
mod ui_interpretasi;
mod ui_potensi;
mod ui_peta_level;
mod ui_unsur;
mod ui_atas;
mod ui_bor;
mod ui_gabung;
mod ui_orto;
mod ui_wireframe;
mod ui_filter;
mod ui_komposit;
mod ui_log;
mod ui_impor;
mod ui_kanan;
mod ui_penampang;
mod ui_plan;
mod ui_pemodelan;
mod ui_implisit;
mod ui_strata;
mod ui_studio;
mod ui_struktur;
mod ui_pemetaan;
mod ui_fitur;
mod ui_gis;
mod ui_georef;
mod ui_pohon;
mod bahasa;
mod pref;
mod ui_layout;
mod ui_simpan;
mod ui_slicing;
mod ui_batal;
mod ui_hover;
mod ui_demo;
mod ui_orto_tile;
mod ui_folder;
mod ui_studio_peta;
mod ui_tampil;
mod ui_demo_peta;
mod ui_kursor;
mod ui_mulai;
mod ui_rekam;
mod naskah;
mod ui_tabel;
mod ui_tabel_bor;
mod ui_viewport;

use eframe::{egui, egui_wgpu};
use egui::{Rect, Stroke};
use oreworks::fmt_ribu;
use oreworks::kamera::Kamera;
use oreworks::medan::{Drape, Medan};
use oreworks::model::{JenisPermukaan, Project};
use oreworks::render3d::{GpuMesh, Renderer};
use oreworks::scene::{self, GayaBor, MeshCpu};
use oreworks::scene_lapangan::{self as sl, Gambar, Label};
use oreworks::tin::{tin, Tin};
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

pub const VERSI: &str = env!("CARGO_PKG_VERSION");

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kunci {
    Permukaan(usize),
    Wireframe(usize),
    Dataset(usize),
    Orto(usize),
    Struktur(usize),
    Fitur(usize),
    Titik(usize),
    Gis(usize),
    /// penampang geofisika tegak (`geov`)
    GeoV(usize),
    /// semua titik struktur lapangan (satu objek)
    Stp,
    /// lapisan Analisis: 0 = pertemuan ≥ 2 vein, 1 = zona belum teruji GC, 2 = envelope
    Analisis(u8),
}

pub enum Status {
    Belum,
    Proses,
    Siap,
    Gagal(String),
}

pub struct Item {
    status: Status,
    mesh: Vec<GpuMesh>,
    garis: Option<GpuMesh>,
    label: Vec<Label>,
    info: String,
    segitiga: usize,
    batas: Option<(glam::Vec3, glam::Vec3)>,
    lama: Duration,
    sig: u64,
}

impl Item {
    fn baru() -> Self {
        Item { status: Status::Belum, mesh: Vec::new(), garis: None, label: Vec::new(), info: String::new(), segitiga: 0, batas: None, lama: Duration::ZERO, sig: 0 }
    }
}

#[derive(Default)]
struct Hasil {
    mesh: Vec<MeshCpu>,
    garis: Option<MeshCpu>,
    label: Vec<Label>,
    info: String,
    gambar: Option<Gambar>,
}

enum Pesan {
    /// `sementara` = `.owproj` hasil konversi `.gcv.json` (berkas asli bukan `.owproj`)
    Project { angkatan: u64, path: PathBuf, hasil: anyhow::Result<Project>, lama: Duration, sementara: Option<PathBuf> },
    Mesh { angkatan: u64, kunci: Kunci, sig: u64, hasil: anyhow::Result<Hasil>, lama: Duration },
    ImporBor { angkatan: u64, hasil: ui_bor::HasilBor },
    Impor { angkatan: u64, pit: bool, hasil: Vec<(String, anyhow::Result<oreworks::impor::Impor>)> },
    ImporOrto { angkatan: u64, hasil: ui_orto::HasilOrto },
    ImporWf { angkatan: u64, hasil: ui_wireframe::HasilWf },
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Pilihan {
    Project,
    Objek(Kunci),
    Kampanye(usize),
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TabVp {
    Tiga,
    Penampang,
    Level,
    Studio,
    /// Studio Pemetaan (F8)
    Peta,
    Tabel,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TabKanan {
    Properti,
    Data,
}

/// TIN & medan per permukaan, dihitung sekali (dibagi antar thread).
struct Cache {
    tin: Vec<OnceLock<Result<Arc<Tin>, String>>>,
    medan: Vec<OnceLock<Arc<Medan>>>,
}

impl Cache {
    fn baru(n: usize) -> Cache {
        Cache { tin: (0..n).map(|_| OnceLock::new()).collect(), medan: (0..n).map(|_| OnceLock::new()).collect() }
    }
    /// Salinan dengan tempat untuk permukaan baru (TIN yang sudah dibangun dipakai ulang).
    fn perluas(&self, n: usize) -> Cache {
        let mut c = Cache { tin: self.tin.clone(), medan: self.medan.clone() };
        c.tin.resize_with(n, OnceLock::new);
        c.medan.resize_with(n, OnceLock::new);
        c
    }
    pub(crate) fn tin(&self, p: &Project, i: usize) -> anyhow::Result<Arc<Tin>> {
        self.tin[i].get_or_init(|| tin(&p.permukaan[i], p.origin).map(Arc::new).map_err(|e| format!("{e:#}"))).clone().map_err(|e| anyhow::anyhow!(e))
    }
    fn medan(&self, p: &Project, i: usize) -> anyhow::Result<Arc<Medan>> {
        let t = self.tin(p, i)?;
        Ok(self.medan[i].get_or_init(|| Arc::new(Medan::baru(t))).clone())
    }
}

#[derive(Clone)]
struct Konteks {
    gaya: GayaBor,
    kp_on: Vec<bool>,
    gc: bool,
    pdh: bool,
    drape: Vec<usize>,
    maks_tex: u32,
    /// filter lubang bor (panel Filter)
    fl: oreworks::saring::FilterBor,
    /// filter geologi / pit / poligon (`F2`) dan dataset menyala (untuk `geoActive`)
    f2: oreworks::poligon::FilterPos,
    ds_on: Vec<bool>,
    /// set komposit aktif yang ditampilkan di 3D
    km: Option<Arc<oreworks::komposit::SetKomposit>>,
    /// tampilan titik struktur
    stp: oreworks::struktur::GayaStp,
    /// label nama bidang struktur (`stlab`)
    st_lab: bool,
    fm_gaya: oreworks::scene_lapangan::GayaFm,
    gis_pudar: bool,
    /// lapisan 3D Analisis (`AN`)
    an: Arc<oreworks::analisis::Lapis>,
    /// unsur aktif: (nama, nilai per segmen, lo, hi); None = Au
    ue: Option<(String, ui_unsur::PetaUnsur, f64, f64)>,
    /// garis sisi segitiga: wireframe (`wie`) / permukaan DTM
    wie: bool,
    sisi_dtm: bool,
    /// nilai unsur filter kadar per segmen (None = Au)
    fk: Option<ui_unsur::PetaUnsur>,
}

/// pesan status sebelum ada kejadian (tidak ditampilkan)
pub(crate) const BELUM_ADA_PESAN: &str = "Belum ada pesan";

pub struct App {
    proj: Option<Arc<Project>>,
    cache: Option<Arc<Cache>>,
    path: Option<PathBuf>,
    angkatan: u64,
    on: HashMap<Kunci, bool>,
    lapis: HashMap<&'static str, bool>,
    kp_on: Vec<bool>,
    kp_jumlah: Vec<usize>,
    item: HashMap<Kunci, Item>,
    tx: Sender<Pesan>,
    rx: Receiver<Pesan>,
    kam: Kamera,
    r: Option<Renderer>,
    tex: Option<egui::TextureId>,
    kotor: bool,
    pilih: Pilihan,
    tab: TabKanan,
    status: String,
    pesan: String,
    membuka: bool,
    gaya: GayaBor,
    garis_sumber: bool,
    wie: bool,
    sisi_dtm: bool,
    perlu_pas: bool,
    cari: String,
    lama_render: Duration,
    tentang: bool,
    label: bool,
    legenda: bool,
    panel_kiri: bool,
    panel_kanan: bool,
    buka: HashMap<String, bool>,
    rect_vp: Rect,
    minta_png: bool,
    tab_vp: TabVp,
    belah: bool,
    pn: ui_penampang::StatePenampang,
    tb: ui_tabel::StateTabel,
    /// koordinat di bawah kursor (E, N, RL) bila diketahui
    kursor: Option<[f64; 3]>,
    tersimpan: ui_simpan::Tersimpan,
    /// channel / trench hasil impor yang belum disimpan (fitur, `FM.els`)
    fm_tunda: Vec<(Vec<serde_json::Value>, Vec<String>)>,
    /// pilihan "File besar" impor topografi
    atur_besar: oreworks::impor::AturBesar,
    /// berkas yang dibuka ulang sesudah disimpan (channel mengubah urutan dataset)
    buka_ulang: Option<PathBuf>,
    tanya: Option<ui_simpan::Tunda>,
    boleh_tutup: bool,
    bor: ui_bor::DialogBor,
    /// editor "Validasi & edit tabel" (`vgOpen`)
    ted: Option<ui_tabel_bor::Editor>,
    /// `.owproj` sementara hasil konversi `.gcv.json` yang dibuka (sumber tambalan saat Simpan sebagai)
    asal_sementara: Option<PathBuf>,
    /// dataset tersimpan yang dibangun ulang dari editor tabel (diganti saat disimpan)
    ds_ganti: std::collections::BTreeSet<usize>,
    gabung: ui_gabung::DialogGabung,
    /// gambar ortofoto tanpa world file (batas manual)
    batas: ui_orto::DialogBatas,
    /// nilai slider / RL ortofoto yang sedang digeser (indeks, kunci, nilai) — diterapkan saat dilepas
    orto_tmp: Option<(usize, &'static str, f64)>,
    /// suntingan panel ortofoto yang menunggu diterapkan
    orto_ubah: Option<(usize, oreworks::lapangan::Ortofoto)>,
    /// opasitas wireframe yang sedang digeser (indeks, nilai)
    wf_tmp: Option<(usize, f64)>,
    /// teks domain wireframe yang sedang diketik
    wf_dom: Option<(usize, String)>,
    /// suntingan panel wireframe yang menunggu diterapkan
    wf_ubah: Option<(usize, ui_wireframe::UbahWf)>,
    /// ⟳ ganti berkas wireframe ke-i (dialog dibuka sesudah panel digambar)
    wf_ganti: Option<usize>,
    /// filter lubang bor yang berlaku
    fl: oreworks::saring::FilterBor,
    f2: oreworks::poligon::FilterPos,
    /// jendela Filter / Kampanye
    flt: ui_filter::StateFilter,
    pl: ui_plan::StatePlan,
    ms: ui_pemodelan::StateMs,
    im: ui_implisit::StateIm,
    st: ui_struktur::StateStruktur,
    fm: ui_pemetaan::StateFm,
    georef: ui_georef::StateGeoref,
    /// jendela Analisis (`#ogw`)
    an: ui_analisis::StateAnalisis,
    /// unsur aktif (warna lubang, penampang, peta level, long section, envelope)
    ue: ui_unsur::StateUnsur,
    gis: ui_gis::StateGis,
    /// komposit sampel (`KM`) dan panelnya
    km: oreworks::komposit::Komposit,
    kmt: ui_komposit::StateKomposit,
    /// jendela Layout peta (PNG / PDF)
    ly: ui_layout::StateLayout,
    /// jendela Slicing 2D / 3D
    sl: ui_slicing::StateSlicing,
    /// Batal / Ulangi penghapusan objek lapangan
    bt: oreworks::batal::Tumpukan,
    bt_waktu: Option<std::time::Instant>,
    /// hover & menu klik kanan 3D
    hv: ui_hover::StateHover,
    /// demo terpandu
    dm: ui_demo::StateDemo,
    /// tile ortofoto Tajam
    ot: ui_orto_tile::StateTile,
    /// folder Project Tree (bagian `pohon`)
    pf: oreworks::pohon::Pohon,
    pfs: ui_folder::StatePf,
    /// respons baris pohon terakhir (untuk menu klik kanan)
    pf_resp: Option<egui::Response>,
    /// Studio Pemetaan (F8)
    sp: ui_studio_peta::StateSp,
    /// skala tampilan, maksimalkan viewport, mode presentasi
    ux: ui_tampil::StateUx,
    /// preferensi per komputer (tema, aksen)
    pref: pref::Pref,
}

const LAPIS: [(&str, bool); 8] = [("bor", true), ("gc", true), ("pdh", true), ("orto", true), ("str2", true), ("stp", true), ("fm", true), ("fmp", true)];

impl App {
    fn new(cc: &eframe::CreationContext<'_>, awal: Option<PathBuf>) -> Self {
        let pref = pref::Pref::muat();
        bahasa::pasang(&pref.bahasa);
        tema::pasang(&cc.egui_ctx, tema::tema_dari(&pref.tema), tema::aksen_dari(&pref.aksen));
        // Ctrl + / − / 0 dikelola sendiri (langkah HTML, tersimpan di preferensi)
        cc.egui_ctx.options_mut(|o| o.zoom_with_keyboard = false);
        cc.egui_ctx.set_zoom_factor(pref.skala);
        let (tx, rx) = channel();
        let r = cc.wgpu_render_state.as_ref().map(|rs| {
            let mut r = Renderer::new(&rs.device);
            r.latar = [0.0, 0.0, 0.0, 0.0];
            r
        });
        let mut a = App {
            proj: None,
            cache: None,
            path: None,
            angkatan: 0,
            on: HashMap::new(),
            lapis: LAPIS.iter().copied().collect(),
            kp_on: Vec::new(),
            kp_jumlah: Vec::new(),
            item: HashMap::new(),
            tx,
            rx,
            kam: Kamera::default(),
            r,
            tex: None,
            kotor: true,
            pilih: Pilihan::Project,
            tab: TabKanan::Properti,
            status: "Siap".into(),
            pesan: BELUM_ADA_PESAN.into(),
            membuka: false,
            gaya: GayaBor::default(),
            garis_sumber: false,
            wie: false,
            sisi_dtm: false,
            perlu_pas: false,
            cari: String::new(),
            lama_render: Duration::ZERO,
            tentang: false,
            label: true,
            legenda: true,
            panel_kiri: true,
            panel_kanan: true,
            buka: HashMap::new(),
            rect_vp: Rect::NOTHING,
            minta_png: false,
            tab_vp: TabVp::Tiga,
            belah: false,
            pn: ui_penampang::StatePenampang::baru(Vec::new()),
            tb: ui_tabel::StateTabel::default(),
            kursor: None,
            tersimpan: Default::default(),
            fm_tunda: Vec::new(),
            atur_besar: Default::default(),
            buka_ulang: None,
            tanya: None,
            boleh_tutup: false,
            bor: Default::default(),
            ted: None,
            asal_sementara: None,
            ds_ganti: Default::default(),
            gabung: Default::default(),
            batas: Default::default(),
            orto_tmp: None,
            orto_ubah: None,
            wf_tmp: None,
            wf_dom: None,
            wf_ubah: None,
            wf_ganti: None,
            fl: Default::default(),
            f2: Default::default(),
            flt: Default::default(),
            pl: Default::default(),
            ms: Default::default(),
            im: Default::default(),
            st: Default::default(),
            fm: Default::default(),
            gis: Default::default(),
            georef: Default::default(),
            an: Default::default(),
            ue: ui_unsur::StateUnsur::baru(),
            km: Default::default(),
            kmt: Default::default(),
            ly: Default::default(),
            sl: Default::default(),
            bt: Default::default(),
            bt_waktu: None,
            hv: Default::default(),
            dm: Default::default(),
            ot: Default::default(),
            pf: oreworks::pohon::Pohon::dari(None),
            pfs: Default::default(),
            pf_resp: None,
            sp: Default::default(),
            ux: Default::default(),
            pref,
        };
        if let Some(p) = awal {
            if ui_impor::berkas_permukaan(&p) {
                a.project_baru();
                a.impor_permukaan(vec![p], false, &cc.egui_ctx);
            } else {
                a.buka(p, &cc.egui_ctx);
            }
        }
        a
    }

    fn buka(&mut self, path: PathBuf, ctx: &egui::Context) {
        self.angkatan += 1;
        let (angkatan, tx, ctx) = (self.angkatan, self.tx.clone(), ctx.clone());
        self.membuka = true;
        self.status = "Membuka…".into();
        self.pesan = format!("Membuka {}", path.file_name().map(|s| s.to_string_lossy()).unwrap_or_default());
        std::thread::spawn(move || {
            let t0 = Instant::now();
            // `.gcv.json` (format lama): diubah dulu menjadi .owproj sementara
            let (hasil, sementara) = if oreworks::gcv::adalah_gcv(&path) {
                let tmp = std::env::temp_dir().join(format!("oreworks_gcv_{}_{angkatan}.owproj", std::process::id()));
                let r = std::fs::read_to_string(&path)
                    .map_err(anyhow::Error::from)
                    .and_then(|t| oreworks::gcv::owproj_dari_gcv(&t, &tmp, &format!("Ore Works (Rust) {}", env!("CARGO_PKG_VERSION"))))
                    .and_then(|_| Project::buka(&tmp));
                (r, Some(tmp))
            } else {
                (Project::buka(&path), None)
            };
            let _ = tx.send(Pesan::Project { angkatan, path, hasil, lama: t0.elapsed(), sementara });
            ctx.request_repaint();
        });
    }

    fn dialog_buka(&mut self, ctx: &egui::Context) {
        self.minta(ui_simpan::Tunda::DialogBuka, ctx);
    }

    fn pasang_project(&mut self, p: Project) {
        self.asal_sementara = None;
        self.bt.kosongkan();
        self.ot.kosongkan();
        self.pf = oreworks::pohon::Pohon::dari(p.lap.pohon.as_ref());
        self.pfs.reset();
        self.sp.kosongkan();
        self.bt_waktu = None;
        self.on.clear();
        self.item.clear();
        let l = &p.lap;
        let pasang = |on: &mut HashMap<Kunci, bool>, f: fn(usize) -> Kunci, v: Vec<bool>| {
            for (i, b) in v.into_iter().enumerate() {
                on.insert(f(i), b);
            }
        };
        pasang(&mut self.on, Kunci::Permukaan, p.permukaan.iter().map(|s| s.on).collect());
        pasang(&mut self.on, Kunci::Wireframe, p.wireframe.iter().map(|s| s.on).collect());
        pasang(&mut self.on, Kunci::Dataset, p.dataset.iter().map(|s| s.on).collect());
        pasang(&mut self.on, Kunci::Orto, l.orto.iter().map(|s| s.on).collect());
        pasang(&mut self.on, Kunci::Struktur, l.struktur.iter().map(|s| s.on).collect());
        pasang(&mut self.on, Kunci::Fitur, l.pemetaan.fitur.iter().map(|s| s.on).collect());
        pasang(&mut self.on, Kunci::Titik, l.pemetaan.titik.iter().map(|s| s.on).collect());
        pasang(&mut self.on, Kunci::Gis, l.gis.iter().map(|s| s.on).collect());
        pasang(&mut self.on, Kunci::GeoV, l.geov.iter().map(|s| s.on).collect());
        self.on.insert(Kunci::Stp, true);
        // status panel pemetaan baru per project (pengaturan tampilan tetap, seperti isian HTML)
        self.georef.versi = 0;
        self.georef.pick = None;
        self.an.paksa = true;
        self.an.pv_s = None;
        self.an.pt.c = None;
        self.an.op.res = None;
        self.gis = ui_gis::StateGis { pudar: self.gis.pudar, hover: self.gis.hover, versi: self.gis.versi, ..Default::default() };
        self.fm = ui_pemetaan::StateFm { buka: self.fm.buka, gaya: self.fm.gaya.clone(), gcl_teks: self.fm.gcl_teks.clone(), ..Default::default() };
        self.st_pasang(l);
        self.ly_muat(l.ui.fl.as_ref());
        for (k, b) in LAPIS {
            self.lapis.insert(k, l.ui.lapis(k, b));
        }
        self.label = l.ui.lapis("lab", true);
        self.gaya = GayaBor {
            r_lubang: l.ui.angka("hrad", 0.5).max(0.05) as f32,
            r_collar: l.ui.angka("crad", 1.5).max(0.1) as f32,
            garis: l.ui.v.get("hshp").is_some_and(|v| v == "line"),
            collar_titik: l.ui.v.get("cshp").is_some_and(|v| v == "pt"),
            trj: l.ui.centang("htrj", true),
            col: l.ui.centang("hcol", true),
            label: l.ui.centang("hclb", false),
            ..GayaBor::default()
        };
        self.kam.ve = l.ui.angka("vx", 1.0).clamp(1.0, 3.0) as f32;
        self.kp_on = l.kampanye.list.iter().map(|c| c.on).collect();
        self.fl = l.filter.clone();
        self.f2 = l.filter2.clone();
        self.km = l.komposit.clone();
        self.pl.list = l.plan.clone();
        self.pl.akt = self.pl.list.len().checked_sub(1);
        self.pl.ed = None;
        self.pl.alat = None;
        self.pl.pesan.clear();
        let pmd = l.pemodelan.clone();
        self.kmt = Default::default();
        self.flt = ui_filter::StateFilter { edit: l.filter.clone(), buka: self.flt.buka, buka_kp: self.flt.buka_kp, ..Default::default() };
        self.kp_jumlah = l
            .kampanye
            .list
            .iter()
            .map(|c| p.dataset.iter().filter(|d| !d.pemetaan).flat_map(|d| d.lubang.iter()).filter(|h| l.kampanye.anggota(c, h, 0)).count())
            .collect();
        self.cache = Some(Arc::new(Cache::baru(p.permukaan.len())));
        self.pn = ui_penampang::StatePenampang::baru(l.penampang.clone());
        self.tb = ui_tabel::StateTabel::default();
        self.ted = None;
        self.ds_ganti.clear();
        self.proj = Some(Arc::new(p));
        self.ms_muat(pmd);
        self.im_muat();
        self.bor.kp_tak.clear();
        self.hitung_kp();
        self.pilih = Pilihan::Project;
        self.perlu_pas = true;
        self.kotor = true;
        self.catat_tersimpan();
    }

    fn lp(&self, k: &str) -> bool {
        *self.lapis.get(k).unwrap_or(&true)
    }

    fn on_(&self, k: Kunci) -> bool {
        *self.on.get(&k).unwrap_or(&false)
    }

    /// apakah objek tampil (centang objek × lapisan induknya)
    fn tampil(&self, k: Kunci) -> bool {
        self.on_(k)
            && match k {
                Kunci::Dataset(_) => self.lp("bor"),
                Kunci::Orto(i) => self.lp("orto") && !self.proj.as_ref().is_some_and(|p| p.lap.orto.get(i).is_none_or(|o| o.dihapus)),
                Kunci::Wireframe(i) => !self.proj.as_ref().is_some_and(|p| p.wireframe.get(i).is_none_or(|w| w.dihapus)),
                Kunci::Struktur(i) => {
                    self.lp("str2")
                        && self.proj.as_ref().and_then(|p| p.lap.struktur.get(i)).is_some_and(|s| if s.kat_ef() == "vein" { self.st.gaya.kv } else { self.st.gaya.kg })
                }
                Kunci::Fitur(_) => self.lp("fm"),
                Kunci::Titik(_) => self.lp("fmp"),
                Kunci::Stp => self.lp("stp"),
                _ => true,
            }
    }

    fn konteks(&self) -> Konteks {
        let drape = match &self.proj {
            Some(p) => (0..p.permukaan.len()).filter(|&i| self.on_(Kunci::Permukaan(i))).collect(),
            None => Vec::new(),
        };
        Konteks { gaya: self.gaya, kp_on: self.kp_on.clone(), gc: self.lp("gc"), pdh: self.lp("pdh"), drape, maks_tex: self.r.as_ref().map(|r| r.maks_tekstur).unwrap_or(8192), fl: self.fl.clone(), f2: self.f2.clone(), ds_on: self.proj.as_ref().map(|p| (0..p.dataset.len()).map(|i| self.on_(Kunci::Dataset(i))).collect()).unwrap_or_default(), km: self.km.aktif().filter(|_| self.km.show).map(|s| Arc::new(s.clone())), stp: self.st.gaya.clone(), st_lab: self.st.lab, fm_gaya: self.fm.gaya.clone(), gis_pudar: self.gis.pudar, an: self.an.lapis.clone(), ue: self.ue_tersimpan(), wie: self.wie, sisi_dtm: self.sisi_dtm, fk: self.fk_tersimpan() }
    }

    /// tanda tangan masukan bangunan: bila berubah, objek dibangun ulang
    fn sig(k: Kunci, kx: &Konteks, p: &Project) -> u64 {
        let mut h = std::collections::hash_map::DefaultHasher::new();
        match k {
            Kunci::Dataset(_) => {
                kx.kp_on.hash(&mut h);
                (kx.gc, kx.pdh, kx.gaya.r_lubang.to_bits(), kx.gaya.r_collar.to_bits()).hash(&mut h);
                (kx.gaya.garis, kx.gaya.collar_titik, kx.gaya.trj, kx.gaya.col, kx.gaya.label).hash(&mut h);
                kx.fl.hash(&mut h);
                kx.fk.as_ref().map(|m| Arc::as_ptr(m) as usize).hash(&mut h);
                kx.ue.as_ref().map(|u| (&u.0, Arc::as_ptr(&u.1) as usize, u.2.to_bits(), u.3.to_bits())).hash(&mut h);
                // kampanye (tambah / hapus / gabung / beku) dan warna collar mengubah keanggotaan & warna
                let kp = &p.lap.kampanye;
                for c in &kp.list {
                    (&c.id, &c.jenis, c.col, c.par.len(), c.ids.as_ref().map(|s| s.len())).hash(&mut h);
                }
                p.dataset.iter().map(|d| d.versi).sum::<u64>().hash(&mut h);
                kp.cw_json.to_string().hash(&mut h);
                if kx.fl.topo || kx.f2.pit {
                    kx.drape.hash(&mut h);
                }
                if let Some(s) = &kx.km {
                    (&s.id, s.rows.len(), s.rows.iter().map(|r| r.1.len()).sum::<usize>(), s.par.len()).hash(&mut h);
                    format!("{:?}", s.par).hash(&mut h);
                }
                if kx.f2.aktif(true) {
                    kx.f2.json().to_string().hash(&mut h);
                    kx.ds_on.hash(&mut h);
                }
            }
            Kunci::Fitur(_) => {
                kx.drape.hash(&mut h);
                kx.fm_gaya.hash(&mut h);
            }
            Kunci::Gis(i) => {
                kx.drape.hash(&mut h);
                kx.gis_pudar.hash(&mut h);
                p.lap.gis.get(i).map(|t| t.tanda()).hash(&mut h);
            }
            Kunci::GeoV(i) => {
                if let Some(v) = p.lap.geov.get(i) {
                    v.json().to_string().len().hash(&mut h);
                    (v.op.to_bits(), v.line.map(f64::to_bits), v.aff.map(f64::to_bits), v.src.len()).hash(&mut h);
                }
            }
            Kunci::Struktur(i) => {
                kx.st_lab.hash(&mut h);
                p.lap.struktur.get(i).map(|s| s.json().to_string()).hash(&mut h);
            }
            Kunci::Analisis(2) => (kx.an.sig_env, kx.an.op_env.to_bits()).hash(&mut h),
            Kunci::Analisis(3) | Kunci::Analisis(4) => kx.an.sig_ox.hash(&mut h),
            Kunci::Analisis(5) => kx.an.sig_op.hash(&mut h),
            Kunci::Analisis(_) => kx.an.sig.hash(&mut h),
            Kunci::Stp => {
                kx.stp.tanda().hash(&mut h);
                oreworks::struktur::daftar_json(&p.lap.titik_struktur).to_string().hash(&mut h);
            }
            // ortofoto: sasaran drape, RL, opasitas, relief (disunting di panel / dipindah saat topografi digabung)
            Kunci::Orto(i) => {
                if let Some(o) = p.lap.orto.get(i) {
                    (&o.target, o.rl.to_bits(), o.op.to_bits(), o.shade, o.src.len()).hash(&mut h);
                    if let Some(j) = p.permukaan.iter().position(|s| s.nm == o.target) {
                        j.hash(&mut h);
                    }
                }
            }
            Kunci::Permukaan(_) => kx.sisi_dtm.hash(&mut h),
            // wireframe: warna, opasitas, geometri (⟳ ganti berkas)
            Kunci::Wireframe(i) => {
                if let Some(w) = p.wireframe.get(i) {
                    (w.warna, w.opasitas.to_bits(), w.ganti, w.v.len(), w.t.len()).hash(&mut h);
                }
                kx.wie.hash(&mut h);
            }
            _ => {}
        }
        h.finish() | 1
    }

    /// Bangun objek yang tampil tetapi belum (atau perlu ulang) dibangun — di thread latar.
    fn jadwalkan(&mut self, ctx: &egui::Context) {
        let _ = self.ue_peta();
        self.fk_siapkan();
        let (Some(p), Some(cache)) = (self.proj.clone(), self.cache.clone()) else { return };
        let kx = self.konteks();
        let kunci: Vec<Kunci> = self.on.keys().copied().filter(|k| self.tampil(*k)).collect();
        for k in kunci {
            let sig = Self::sig(k, &kx, &p);
            let it = self.item.entry(k).or_insert_with(Item::baru);
            let perlu = match it.status {
                Status::Belum => true,
                Status::Proses => false,
                _ => it.sig != sig,
            };
            if !perlu {
                continue;
            }
            it.status = Status::Proses;
            it.sig = sig;
            let (angkatan, tx, ctx, p, cache, kx) = (self.angkatan, self.tx.clone(), ctx.clone(), p.clone(), cache.clone(), kx.clone());
            std::thread::spawn(move || {
                let t0 = Instant::now();
                let hasil = bangun(&p, &cache, k, &kx);
                let _ = tx.send(Pesan::Mesh { angkatan, kunci: k, sig, hasil, lama: t0.elapsed() });
                ctx.request_repaint();
            });
        }
    }

    fn terima(&mut self, frame: &eframe::Frame) {
        while let Ok(m) = self.rx.try_recv() {
            match m {
                Pesan::Project { angkatan, path, hasil, lama, sementara } => {
                    if angkatan != self.angkatan {
                        continue;
                    }
                    self.membuka = false;
                    match hasil {
                        Ok(p) => {
                            self.status = "Siap".into();
                            self.pesan = format!("Project dibuka ({:.2} s)", lama.as_secs_f32());
                            self.pasang_project(p);
                            match sementara {
                                // .gcv.json: belum ada .owproj; Simpan = Simpan sebagai (isi diambil dari konversi)
                                Some(t) => {
                                    self.path = None;
                                    self.asal_sementara = Some(t);
                                    self.pesan = format!("Dibuka: {} (format lama .gcv.json) — simpan sebagai .owproj", path.file_name().map(|s| s.to_string_lossy()).unwrap_or_default());
                                }
                                None => self.path = Some(path),
                            }
                        }
                        Err(e) => {
                            self.status = "Gagal".into();
                            self.pesan = format!("Gagal membuka project: {e:#}");
                        }
                    }
                }
                Pesan::ImporBor { angkatan, hasil } => {
                    if angkatan == self.angkatan {
                        self.terima_bor(hasil);
                    }
                }
                Pesan::ImporOrto { angkatan, hasil } => {
                    if angkatan == self.angkatan {
                        self.terima_orto(hasil);
                    }
                }
                Pesan::ImporWf { angkatan, hasil } => {
                    if angkatan == self.angkatan {
                        self.terima_wf(hasil);
                    }
                }
                Pesan::Impor { angkatan, pit, hasil } => {
                    if angkatan == self.angkatan {
                        self.terima_impor(pit, hasil);
                    }
                }
                Pesan::Mesh { angkatan, kunci, sig, hasil, lama } => {
                    if angkatan != self.angkatan {
                        continue;
                    }
                    let (Some(rs), Some(r)) = (frame.wgpu_render_state(), self.r.as_ref()) else { continue };
                    let it = self.item.entry(kunci).or_insert_with(Item::baru);
                    if it.sig != sig {
                        continue; // ada bangunan yang lebih baru
                    }
                    it.lama = lama;
                    match hasil {
                        Ok(h) => {
                            let bind = h.gambar.as_ref().map(|g| r.unggah_tekstur(&rs.device, &rs.queue, g));
                            it.segitiga = h.mesh.iter().map(|m| m.segitiga()).sum();
                            it.batas = h.mesh.iter().filter(|m| !m.kosong()).fold(None, |b, m| {
                                let (a, c) = (glam::Vec3::from(m.min), glam::Vec3::from(m.max));
                                Some(match b {
                                    None => (a, c),
                                    Some((x, y)) => (x.min(a), y.max(c)),
                                })
                            });
                            it.mesh = h.mesh.iter().filter(|m| !m.kosong()).map(|m| r.unggah(&rs.device, m, bind.as_ref())).collect();
                            it.garis = h.garis.filter(|g| !g.kosong()).map(|g| r.unggah(&rs.device, &g, None));
                            it.label = h.label;
                            it.info = h.info;
                            it.status = Status::Siap;
                        }
                        Err(e) => {
                            it.mesh.clear();
                            it.label.clear();
                            it.status = Status::Gagal(format!("{e:#}"));
                        }
                    }
                    self.kotor = true;
                }
            }
        }
    }

    fn batas_tampil(&self) -> Option<(glam::Vec3, glam::Vec3)> {
        let mut b: Option<(glam::Vec3, glam::Vec3)> = None;
        for (k, it) in &self.item {
            if matches!(k, Kunci::Gis(_)) || !self.tampil(*k) {
                continue;
            }
            if let Some((a, c)) = it.batas {
                b = Some(match b {
                    None => (a, c),
                    Some((x, y)) => (x.min(a), y.max(c)),
                });
            }
        }
        b
    }

    fn pas(&mut self) {
        if let Some((a, b)) = self.batas_tampil() {
            self.kam.pas(a, b);
            self.kotor = true;
        }
    }

    pub(crate) fn set_on(&mut self, k: Kunci, v: bool) {
        self.on.insert(k, v);
        // menyalakan objek juga menyalakan lapisan induknya (seperti versi HTML)
        if v {
            let l = match k {
                Kunci::Dataset(_) => Some("bor"),
                Kunci::Orto(_) => Some("orto"),
                Kunci::Struktur(_) => Some("str2"),
                Kunci::Fitur(_) => Some("fm"),
                Kunci::Titik(_) => Some("fmp"),
                _ => None,
            };
            if let Some(l) = l {
                self.lapis.insert(l, true);
            }
        }
        self.kotor = true;
    }

    fn set_lapis(&mut self, k: &'static str, v: bool) {
        self.lapis.insert(k, v);
        self.kotor = true;
    }

    fn sibuk(&self) -> usize {
        self.item.values().filter(|i| matches!(i.status, Status::Proses)).count() + self.membuka as usize
    }

    pub(crate) fn pandang(&mut self, k: &str) {
        self.kam.preset(k);
        self.kotor = true;
    }
}

pub fn bulat_skala(n: f32) -> f32 {
    if n < 100.0 {
        return n.round().max(1.0);
    }
    let k = 10f32.powi(n.log10().floor() as i32 - 1);
    (n / k).round() * k
}

/// angka gaya Indonesia: ribuan "." desimal ","
/// `String(x)` JS
pub fn oreworks_js(x: f64) -> String {
    oreworks::bor::js_angka(x)
}

pub fn fmt_angka(v: f64, d: usize) -> String {
    if !v.is_finite() {
        return "—".into();
    }
    let s = format!("{:.*}", d, v.abs());
    let (bulat, pecahan) = match s.split_once('.') {
        Some((a, b)) => (a.to_string(), Some(b.to_string())),
        None => (s.clone(), None),
    };
    let b: usize = bulat.parse().unwrap_or(0);
    let mut o = if v < 0.0 && v.abs() >= 0.5 * 10f64.powi(-(d as i32)) { "-".to_string() } else { String::new() };
    o += &fmt_ribu(b);
    if let Some(p) = pecahan {
        o.push(',');
        o += &p;
    }
    o
}

/// Topografi / pit menyala sebagai `Drape`.
fn drape_dari(p: &Project, cache: &Cache, idx: &[usize]) -> anyhow::Result<Drape> {
    let mut d = Drape::default();
    for &i in idx {
        let m = cache.medan(p, i)?;
        if p.permukaan[i].jenis == JenisPermukaan::Topo {
            d.topo.push(m)
        } else {
            d.pit.push(m)
        }
    }
    Ok(d)
}

impl App {
    /// `Drape` permukaan menyala saat ini (dipakai di thread UI, mis. ekspor terfilter).
    pub(crate) fn drape_sekarang(&self) -> Drape {
        match (&self.proj, &self.cache) {
            (Some(p), Some(c)) => drape_dari(p, c, &self.konteks().drape).unwrap_or_default(),
            _ => Drape::default(),
        }
    }
}

/// Bangun mesh CPU satu objek (thread latar).
fn bangun(p: &Project, cache: &Cache, k: Kunci, kx: &Konteks) -> anyhow::Result<Hasil> {
    let o = p.origin;
    let drape = || drape_dari(p, cache, &kx.drape);
    let dari = |h: sl::HasilLap| Hasil { mesh: h.mesh, garis: None, label: h.label, info: h.info, gambar: h.gambar };
    Ok(match k {
        Kunci::Permukaan(i) => {
            let s = &p.permukaan[i];
            let t = cache.tin(p, i)?;
            let kt = oreworks::kontur::kontur_permukaan(s, &t);
            Hasil {
                info: format!(
                    "{} segitiga · RL {:.0}–{:.0}{}{}",
                    fmt_ribu(t.t.len() / 3),
                    t.z0,
                    t.z1,
                    if t.dimask { " · disaring poligon kontur" } else { "" },
                    kt.as_ref().map(|r| format!(" · kontur {} m ({} poligon)", oreworks::bor::js_angka(r.d), r.k.len())).unwrap_or_default()
                ),
                garis: Some(match &kt {
                    Some(r) => scene::mesh_kontur_permukaan(s, &t, r, o),
                    None => scene::mesh_garis_permukaan(s, o),
                }),
                mesh: {
                    let m = scene::mesh_permukaan(s, &t, o);
                    let g = kx.sisi_dtm.then(|| scene::mesh_sisi(&m, [0.13, 0.13, 0.13, 0.35], 0.03));
                    std::iter::once(m).chain(g).collect()
                },
                ..Default::default()
            }
        }
        Kunci::Wireframe(i) => {
            let m = scene::mesh_wireframe(&p.wireframe[i], o);
            let g = kx.wie.then(|| scene::mesh_sisi(&m, [0.13, 0.13, 0.13, 0.2], 0.0));
            Hasil { info: format!("{} segitiga", fmt_ribu(m.segitiga())), mesh: std::iter::once(m).chain(g).collect(), ..Default::default() }
        }
        Kunci::Dataset(i) => {
            let d = &p.dataset[i];
            if d.pemetaan {
                return Ok(Hasil { info: "data pemetaan (channel) — tampil lewat Pemetaan".into(), ..Default::default() });
            }
            let (gc, pdh) = (kx.gc, kx.pdh);
            let kp = &p.lap.kampanye;
            let saring = |h: &oreworks::model::Lubang| (if h.src == "EKS" { pdh } else { gc }) && kx.fl.lolos(h, kp, &kx.kp_on);
            let dr = if kx.fl.topo || kx.f2.pit { drape()? } else { Drape::default() };
            let atas = |q: [f64; 3]| q[2] + o[2] - dr.z_topo_min(q[0] + o[0], q[1] + o[1]);
            let sg = scene::SaringSegmen {
                di_atas: (!dr.topo.is_empty()).then_some(&atas as &dyn Fn([f64; 3]) -> f64),
                kadar: kx.fl.rentang_kadar().map(|(a, b)| (a, b, kx.fl.abu)),
                kadar_nilai: kx.fk.as_deref(),
                pos: None,
                ue: kx.ue.as_ref().map(|u| (&*u.1, u.2, u.3)),
            };
            // filter posisi (geologi / pit / poligon) di titik tengah tiap segmen
            let ga: std::collections::HashMap<&str, &Vec<oreworks::model::Iv>> = if kx.f2.gc.is_empty() {
                Default::default()
            } else {
                oreworks::ekspor::interval_aktif(p, &|j| kx.ds_on.get(j).copied().unwrap_or(false), |d| &d.geo).into_iter().collect()
            };
            let pit_z = |e: f64, n: f64| dr.z_pit_min(e, n);
            let topo_z = |e: f64, n: f64| dr.z_topo_min(e, n);
            let ada_pit = !dr.pit.is_empty();
            let uji = oreworks::poligon::penguji(&kx.f2, &ga, ada_pit.then_some(&pit_z as &dyn Fn(f64, f64) -> f64), (!dr.topo.is_empty()).then_some(&topo_z as &dyn Fn(f64, f64) -> f64), o);
            let seg = |h: &oreworks::model::Lubang, i: usize| {
                let (a, b) = (h.p[i], h.p[i + 1]);
                let dm = oreworks::ekspor::cum_p(&h.p[..=i]).last().copied().unwrap_or(0.0) + ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2) + (b[2] - a[2]).powi(2)).sqrt() / 2.0;
                uji(h, [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0, (a[2] + b[2]) / 2.0], dm)
            };
            let sg = scene::SaringSegmen { pos: kx.f2.aktif(ada_pit).then_some((&seg as &dyn Fn(&oreworks::model::Lubang, usize) -> bool, kx.fl.abu)), ..sg };
            let mb = scene::mesh_dataset(d, kx.gaya, kp, &kx.kp_on, &saring, &sg);
            let n = mb.n;
            // label collar (Hole ID), maks 2000 seperti HTML
            let label: Vec<Label> = if kx.gaya.label && mb.collar.len() <= 2000 {
                mb.collar.iter().map(|(p, id)| Label { pos: *p, teks: id.clone(), warna: [0x22, 0x22, 0x22] }).collect()
            } else {
                Vec::new()
            };
            let mut mb = mb;
            let m = &mut mb.tabung;
            // komposit: interval ore = silinder lebih tebal di atas jejak lubang (`bangun3`)
            if let Some(s) = &kx.km {
                let rows: std::collections::HashMap<&str, &Vec<oreworks::komposit::Baris>> = s.rows.iter().map(|r| (r.0.as_str(), &r.1)).collect();
                let r = kx.gaya.r_lubang.max(0.05) * 1.9;
                for h in d.lubang.iter().filter(|h| h.p.len() >= 2 && saring(h) && kp.tampil(h, &kx.kp_on)) {
                    let Some(rr) = rows.get(h.id.as_str()) else { continue };
                    let cum = oreworks::ekspor::cum_p(&h.p);
                    let mx = cum[cum.len() - 1];
                    for b in rr.iter().filter(|b| b[2] != 0.0 && b[0] < mx) {
                        let mut dd = vec![b[0]];
                        dd.extend(cum.iter().copied().filter(|c| *c > b[0] + 1e-6 && *c < b[1] - 1e-6));
                        dd.push(b[1].min(mx));
                        for w in dd.windows(2) {
                            let (a, c) = (oreworks::komposit::titik(&h.p, &cum, w[0]), oreworks::komposit::titik(&h.p, &cum, w[1]));
                            let f = |q: [f64; 3]| [q[0] as f32, q[1] as f32, q[2] as f32];
                            scene::tabung(m, f(a), f(c), r, kx.gaya.sisi.max(8), [0xe8 as f32 / 255.0, 0x59 as f32 / 255.0, 0x3c as f32 / 255.0, 1.0]);
                        }
                    }
                }
                m.hitung_batas();
            }
            let mut info = format!("{} dari {} lubang tampil", fmt_ribu(n), fmt_ribu(d.lubang.len()));
            if kx.gaya.label {
                if mb.collar.len() > 2000 {
                    info += &format!(" · label tidak ditampilkan: {} lubang tampil (maks 2000), persempit dengan Data bor → Filter", fmt_ribu(mb.collar.len()));
                } else {
                    info += &format!(" · {} label", fmt_ribu(label.len()));
                }
            }
            Hasil { info, mesh: mb.semua(), label, ..Default::default() }
        }
        Kunci::Orto(i) => {
            let or = &p.lap.orto[i];
            let tg = p.permukaan.iter().position(|s| s.nm == or.target);
            let tin_tg = match tg {
                Some(j) => Some(cache.tin(p, j)?),
                None => None,
            };
            let g = sl::dekode_orto(or, kx.maks_tex)?;
            let target = match (tg, tin_tg.as_deref()) {
                (Some(j), Some(t)) => Some((p.permukaan[j].nm.as_str(), t)),
                _ => None,
            };
            let (m, info) = sl::mesh_orto(or, target, o)?;
            Hasil { mesh: vec![m], info: format!("{info} · tekstur {}×{}", g.mips[0].0, g.mips[0].1), gambar: Some(g), ..Default::default() }
        }
        Kunci::Struktur(i) => dari(sl::mesh_struktur(p.lap.struktur.get(i).ok_or_else(|| anyhow::anyhow!("struktur dihapus"))?, o, kx.st_lab)),
        Kunci::Fitur(i) => dari(sl::mesh_fitur(&p.lap.pemetaan, &p.lap.pemetaan.fitur[i], &drape()?, o, &kx.fm_gaya)),
        Kunci::Titik(i) => dari(sl::mesh_titik(&p.lap.pemetaan.titik[i], &p.lap.pemetaan.kode_titik(), o)),
        Kunci::Gis(i) => dari(sl::mesh_gis(&p.lap.gis[i], &drape()?, o, kx.gis_pudar)),
        Kunci::GeoV(i) => {
            let v = p.lap.geov.get(i).ok_or_else(|| anyhow::anyhow!("penampang dihapus"))?;
            let g = sl::dekode_data(&v.src, kx.maks_tex)?;
            let m = sl::mesh_geov(v, o);
            Hasil { mesh: vec![m], info: format!("penampang tegak · tekstur {}×{}", g.mips[0].0, g.mips[0].1), gambar: Some(g), ..Default::default() }
        }
        Kunci::Stp => dari(sl::mesh_stp(&p.lap.titik_struktur, &kx.stp, o)),
        Kunci::Analisis(0) => Hasil { mesh: vec![oreworks::analisis::mesh_jun(&kx.an)], info: format!("{} zona pertemuan", kx.an.jun.len()), ..Default::default() },
        Kunci::Analisis(2) => Hasil { mesh: oreworks::analisis::mesh_env(&kx.an), info: format!("{} domain", kx.an.env.len()), ..Default::default() },
        Kunci::Analisis(3) => Hasil { mesh: oreworks::analisis::mesh_ox(&kx.an.oxb, 0xe67700, o), info: format!("{} lubang", kx.an.oxb.len()), ..Default::default() },
        Kunci::Analisis(5) => {
            let Some(r) = &kx.an.op else { return Ok(Hasil::default()) };
            let top = if kx.an.op_p.top > 0 { kx.an.op_p.top } else { 15 };
            let sz = kx.an.op_p.sz.max(0.3);
            let label = r
                .zones
                .iter()
                .take(top)
                .enumerate()
                .map(|(i, z)| Label { pos: [(z.e - o[0] + 6.0 * sz) as f32, (z.n - o[1]) as f32, (z.z - o[2] + 6.0 * sz) as f32], teks: z.lab.clone(), warna: if kx.an.op_plan.get(i).copied().unwrap_or(false) { [0x2e, 0x7d, 0x32] } else { [0xff, 0x17, 0x44] } })
                .collect();
            Hasil { mesh: oreworks::potensi::mesh(r, &kx.an.op_p, o), label, info: format!("{} zona · {} bukti", r.zones.len(), r.f.len()), ..Default::default() }
        }
        Kunci::Analisis(4) => Hasil { mesh: oreworks::analisis::mesh_ox(&kx.an.oxs, 0x1c7ed6, o), info: format!("{} lubang", kx.an.oxs.len()), ..Default::default() },
        Kunci::Analisis(_) => Hasil { mesh: vec![oreworks::analisis::mesh_ut(&kx.an, o)], info: format!("{} segitiga", kx.an.ut.1.len() / 3), ..Default::default() },
    })
}

impl eframe::App for App {
    fn raw_input_hook(&mut self, _ctx: &egui::Context, raw: &mut egui::RawInput) {
        self.dm.rekam.masukan(raw);
        let jeda = self.dm.jeda;
        if let Some(n) = self.dm.naskah.as_mut() {
            if n.suntik(raw, jeda) {
                self.dm.jeda = true;
                self.pesan = "Demo dijeda — klik ▶ di kartu (atau Spasi) untuk melanjutkan.".into();
            }
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.ux_pintasan(&ctx);
        self.bt_pintasan(&ctx);
        self.demo_tick(&ctx);
        self.pf_tick(&ctx);
        self.terima(frame);
        self.ue_segarkan_utama();
        self.jadwalkan(&ctx);
        if self.perlu_pas && self.batas_tampil().is_some() && self.sibuk() == 0 {
            self.perlu_pas = false;
            self.pas();
        }
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::O)) {
            self.dialog_buka(&ctx);
        }
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::N)) {
            self.minta(ui_simpan::Tunda::ProjectBaru, &ctx);
        }
        let jatuh: Vec<PathBuf> = ctx.input(|i| i.raw.dropped_files.iter().map(|f| f.path().to_path_buf()).filter(|p| !p.as_os_str().is_empty()).collect());
        let (permukaan, lain): (Vec<PathBuf>, Vec<PathBuf>) = jatuh.into_iter().partition(|p| ui_impor::berkas_permukaan(p));
        if !permukaan.is_empty() {
            // berkas string dijatuhkan = impor topografi (seperti zona jatuh di versi HTML)
            if self.proj.is_none() {
                self.project_baru();
            }
            self.impor_permukaan(permukaan, false, &ctx);
        } else if let Some(p) = lain.into_iter().next() {
            self.minta(ui_simpan::Tunda::Buka(p), &ctx);
        }
        self.kendali_simpan(&ctx);
        if let Some(p) = self.buka_ulang.take() {
            self.buka(p, &ctx);
        }
        self.jendela_bor(&ctx);
        self.jendela_tabel_bor(&ctx);
        self.dialog_kolom(&ctx);
        self.jendela_gabung(&ctx);
        self.jendela_batas_orto(&ctx);
        self.filter_tick(&ctx);
        self.jendela_filter(&ctx);
        self.jendela_plan(&ctx);
        self.jendela_ms(&ctx);
        self.jendela_im(&ctx);
        self.jendela_struktur(&ctx);
        self.jendela_pemetaan(&ctx);
        self.jendela_layout(&ctx);
        self.jendela_slicing(&ctx);
        self.demo_kartu(&ctx);
        self.jendela_georef(&ctx);
        self.jendela_analisis(&ctx);
        self.jendela_kampanye(&ctx);
        self.dialog_kp(&ctx);
        self.dialog_nama_poligon(&ctx);
        self.jendela_komposit(&ctx);
        let judul = format!(
            "{}Ore Works — {}",
            if self.belum_disimpan() { "* " } else { "" },
            self.proj.as_ref().map(|p| p.nama.as_str()).unwrap_or("Project baru")
        );
        ctx.send_viewport_cmd(egui::ViewportCommand::Title(judul));

        let pres = self.ux.pres;
        self.pres_label(&ctx);
        if !pres {
        egui::Panel::top("judul").frame(egui::Frame::new().fill(tema::gelap()).inner_margin(egui::Margin::symmetric(8, 6))).exact_size(40.0).show_separator_line(false).show(ui, |ui| self.bilah_judul(ui));
        tema::garis_aksen(ui, egui::Panel::top("garis_judul"));
        egui::Panel::top("toolbar")
            .frame(egui::Frame::new().fill(tema::toolbar()).inner_margin(egui::Margin::symmetric(6, 3)).stroke(Stroke::new(1.0, tema::garis())))
            .exact_size(36.0)
            .show(ui, |ui| self.toolbar(ui));
        egui::Panel::bottom("status").frame(egui::Frame::new().fill(tema::gelap())).exact_size(24.0).show_separator_line(false).show(ui, |ui| self.bilah_status(ui));
        tema::garis_aksen(ui, egui::Panel::bottom("garis_status"));
        if self.panel_kiri {
            egui::Panel::left("pohon")
                .frame(egui::Frame::new().fill(tema::panel()).stroke(Stroke::new(1.0, tema::garis())))
                .resizable(true)
                .default_size(262.0)
                .size_range(200.0..=480.0)
                .show(ui, |ui| self.pohon(ui));
        }
        if self.panel_kanan {
            egui::Panel::right("properti")
                .frame(egui::Frame::new().fill(tema::panel()).stroke(Stroke::new(1.0, tema::garis())))
                .resizable(true)
                .default_size(292.0)
                .size_range(240.0..=560.0)
                .show(ui, |ui| self.properti(ui));
            self.terapkan_orto();
            self.terapkan_wf(&ctx);
        }
        }
        egui::CentralPanel::no_frame().show(ui, |ui| self.viewport(ui, frame));
        self.panel_legenda(&ctx);

        if self.tentang {
            egui::Window::new("Tentang Ore Works (Rust)").collapsible(false).resizable(false).open(&mut self.tentang).show(&ctx, |ui| {
                ui.label(format!("Versi {VERSI} — migrasi lengkap dari Ore Works HTML 0.40.2."));
                ui.label("Rust + egui (eframe) + wgpu. Membaca berkas .owproj versi HTML apa adanya.");
                if let Some(rs) = frame.wgpu_render_state() {
                    let i = rs.adapter.get_info();
                    ui.label(format!("GPU: {} ({:?})", i.name, i.backend));
                }
            });
        }
        if self.sibuk() > 0 {
            ctx.request_repaint_after(Duration::from_millis(100));
        }
    }
}

fn main() -> eframe::Result {
    let awal = std::env::args().nth(1).map(PathBuf::from);
    let opsi = eframe::NativeOptions {
        // OW_UKURAN=LxT: ukuran jendela awal (rekaman video demo, mis. 1920x1080)
        viewport: egui::ViewportBuilder::default().with_inner_size(std::env::var("OW_UKURAN").ok().and_then(|s| s.split_once('x').and_then(|(a, b)| Some([a.parse::<f32>().ok()?, b.parse::<f32>().ok()?]))).unwrap_or([1600.0, 920.0])).with_min_inner_size([1000.0, 600.0]).with_drag_and_drop(true).with_title("Ore Works"),
        renderer: eframe::Renderer::Wgpu,
        wgpu_options: egui_wgpu::WgpuConfiguration::default(),
        ..Default::default()
    };
    eframe::run_native("Ore Works (Rust)", opsi, Box::new(move |cc| Ok(Box::new(App::new(cc, awal)))))
}
