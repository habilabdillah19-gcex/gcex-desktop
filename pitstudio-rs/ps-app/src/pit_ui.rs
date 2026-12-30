//! Desain → Pit final (tahap 8c) dan jendela Ekspor (tahap 11): "Buat pit" dari bentuk awal project (`base`, mode dari
//! dasar, tanpa jalan) di thread latar memakai `ps_core::pit_final` (paritas HTML 0.1.39), tampil di 3D (permukaan pit,
//! topografi terpotong, string bench), KPI & volume per bench, lalu ekspor .str / .dxf / .dxf permukaan / .csv.

use super::*;
use ps_core::pit_final::PitFinal;
use std::sync::Mutex;

pub(super) type Kerja = Arc<Mutex<Option<Result<PitFinal, String>>>>;

pub struct PitUi {
    pub hasil: Option<Arc<PitFinal>>,
    pub jalan: Option<Kerja>,
    /// galian baru ditampilkan sampai RL ini (naskah video); None = pit utuh
    pub sampai: Option<f64>,
    pub galat: String,
    /// opsi ekspor `#xcut` / `#xclose` (bawaan menyala)
    pub potong: bool,
    pub tutup: bool,
    /// kait uji `PITSTUDIO_EKSPOR=folder`: setelah pit jadi, keempat berkas ekspor ditulis ke folder itu
    pub ekspor_tunda: Option<std::path::PathBuf>,
    /// Edit pit → Perdalam: RL lantai baru, hasil sebelumnya (Batalkan), pekerjaan yang berjalan adalah Perdalam
    pub zt: Option<f64>,
    pub sebelum: Option<Arc<PitFinal>>,
    pub edit_jalan: bool,
    /// Push Back / Shrinkage: jarak (m) dan catatan tali mulut jalan sesi (a92 KTM)
    pub rsz_d: f64,
    pub ktm: Arc<Mutex<Vec<ps_core::desain::kt::KtM>>>,
    /// poligon zona / sump (Edit pit): Push Back per zona dan Perdalam sump; jalan ke sump & lantai minimum sump (m)
    pub zona: Option<Vec<[f64; 3]>>,
    pub sump_jalan: bool,
    pub sump_lantai: f64,
    /// Bentuk ulang bench (a6 runEdit): string terpilih (indeks `oldS`), jarak geser (m), bench di atas ikut
    pub be_sel: Option<usize>,
    pub be_d: f64,
    pub be_up: bool,
    /// a52: jendela "Pilih pit untuk diedit", bagian Properti yang dibuka sekali ("awal" / "edit"), parameter pit impor terbaca
    pub pilih_edit: bool,
    pub buka_bagian: Option<&'static str>,
    pub terbaca: Option<super::edit_ui::Terbaca>,
    pub terbaca_tunda: Option<Arc<Mutex<Option<super::edit_ui::Terbaca>>>>,
}

impl Default for PitUi {
    fn default() -> Self {
        PitUi {
            hasil: None,
            jalan: None,
            sampai: None,
            galat: String::new(),
            potong: true,
            tutup: true,
            ekspor_tunda: std::env::var("PITSTUDIO_EKSPOR").ok().map(Into::into),
            zt: None,
            sebelum: None,
            edit_jalan: false,
            rsz_d: 10.0,
            ktm: Arc::new(Mutex::new(Vec::new())),
            zona: None,
            sump_jalan: false,
            sump_lantai: 5.0,
            be_sel: None,
            be_d: 5.0,
            be_up: false,
            pilih_edit: false,
            // kait uji PITSTUDIO_BAGIAN=awal: bagian parameter terbuka sejak awal
            buka_bagian: std::env::var_os("PITSTUDIO_BAGIAN").map(|_| "awal"),
            terbaca: None,
            terbaca_tunda: None,
        }
    }
}

/// tanggal hari ini: `toLocaleDateString('en-GB')` (dd/mm/yyyy) dan `today()` (yyyymmdd), waktu lokal
pub(super) fn tanggal() -> (String, String) {
    let d = chrono_lokal();
    (format!("{:02}/{:02}/{}", d.2, d.1, d.0), format!("{}{:02}{:02}", d.0, d.1, d.2))
}

/// tanggal kepala STR shell: "dd-Mon-yy" (pshEkspor)
pub(super) fn tanggal_str() -> String {
    let d = chrono_lokal();
    const B: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
    format!("{:02}-{}-{:02}", d.2, B[(d.1 as usize).clamp(1, 12) - 1], d.0 % 100)
}

/// (tahun, bulan, hari) menurut jam lokal komputer (seperti `new Date()` di HTML), tanpa crate tambahan.
#[cfg(windows)]
fn chrono_lokal() -> (i64, u32, u32) {
    #[repr(C)]
    struct SystemTime([u16; 8]);
    unsafe extern "system" {
        fn GetLocalTime(st: *mut SystemTime);
    }
    let mut st = SystemTime([0; 8]);
    // SAFETY: GetLocalTime hanya menulis struktur SYSTEMTIME (8 × WORD) yang kita sediakan.
    unsafe { GetLocalTime(&mut st) };
    (i64::from(st.0[0]), u32::from(st.0[1]), u32::from(st.0[3]))
}

#[cfg(unix)]
fn chrono_lokal() -> (i64, u32, u32) {
    unsafe extern "C" {
        fn time(t: *mut i64) -> i64;
        fn localtime_r(t: *const i64, tm: *mut i32) -> *mut i32;
    }
    // struct tm: 9 × int lalu (glibc) long + pointer → 16 × i64 cukup lapang
    let mut buf = [0i64; 16];
    // SAFETY: localtime_r menulis struct tm ke penyangga 128 byte yang disejajarkan 8 byte.
    let ok = unsafe {
        let now = time(std::ptr::null_mut());
        !localtime_r(&now, buf.as_mut_ptr().cast()).is_null()
    };
    if !ok {
        return (1970, 1, 1);
    }
    let tm: &[i32] = bytemuck::cast_slice(&buf);
    (i64::from(tm[5]) + 1900, (tm[4] + 1) as u32, tm[3] as u32)
}

impl App {
    /// Mulai "Buat pit" di thread latar.
    pub(super) fn buat_pit(&mut self) {
        let Some(pj) = self.pit_kini() else { return };
        if self.pf.jalan.is_some() || !self.sg_boleh_buat() {
            return;
        }
        self.pd_lepas();
        let ter = self.ter_aktif();
        let lnk = self.lnk_aktif();
        let k: Kerja = Arc::new(Mutex::new(None));
        let k2 = k.clone();
        std::thread::spawn(move || {
            let r = std::panic::catch_unwind(|| ps_core::pit_final::buat_dgn(&pj, ter, lnk)).unwrap_or_else(|_| Err(t("galat internal saat membuat pit").into()));
            if let Ok(mut g) = k2.lock() {
                *g = Some(r);
            }
        });
        self.pf.jalan = Some(k);
        self.pf.galat.clear();
        self.pf.edit_jalan = false;
        self.pf.sebelum = None;
        self.pesan = if self.staging() { t("Membuat staging…") } else { t("Membuat pit…") }.into();
    }

    /// Poligon zona (x,y) untuk mesin edit.
    fn zona_2d(&self) -> Option<Vec<Vec<[f64; 2]>>> {
        self.pf.zona.as_ref().map(|z| vec![z.iter().map(|p| [p[0], p[1]]).collect()])
    }

    /// Edit pit → Push Back (`push`) / Shrinkage (a6 runResize) seluruh pit sejauh `d` m.
    pub(super) fn ubah_ukuran_pit(&mut self, push: bool, d: f64) {
        let (Some(pj), Some(cur)) = (self.pit_edit(), self.pf.hasil.clone()) else { return };
        if self.pf.jalan.is_some() {
            return;
        }
        let l: Vec<Vec<[f64; 3]>> = cur.hasil.s.iter().map(|q| q.pts.clone()).collect();
        let vol0 = cur.vol.tot;
        let ktm = self.pf.ktm.clone();
        let zona = self.zona_2d();
        let k: Kerja = Arc::new(Mutex::new(None));
        let k2 = k.clone();
        std::thread::spawn(move || {
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let mut km = ktm.lock().map(|g| g.clone()).unwrap_or_default();
                let r = ps_core::pit_final::ubah_ukuran(&pj, &l, push, d, zona.as_deref(), &mut km);
                if let Ok(mut g) = ktm.lock() {
                    *g = km;
                }
                r.map(|(mut p, e)| {
                    let dv = p.vol.tot - vol0;
                    let mut info = vec![tr!(
                        "{} {} m {} · {}{} m³ · lantai {} m² (dulu {})",
                        if push { t("Push Back") } else { t("Shrinkage") },
                        angka(d, 1),
                        if zona.is_some() { t("di dalam zona") } else { t("seluruh pit") },
                        if dv >= 0.0 { "+" } else { "" },
                        angka(dv, 0),
                        angka(e.a_f, 0),
                        angka(e.a_f0, 0)
                    )];
                    info.push(t("Semua string digeser horizontal — bentuk bench & pola jalan lama dipertahankan (lebar & kemiringan tetap).").into());
                    if e.up > 0 {
                        info.push(tr!("Crest teratas kini di bawah topografi → {} bench ditambah ke atas.", e.up));
                    }
                    p.hasil.info = info;
                    p
                })
            }))
            .unwrap_or_else(|_| Err(t("galat internal saat mengubah ukuran pit").into()));
            if let Ok(mut g) = k2.lock() {
                *g = Some(r);
            }
        });
        self.pf.jalan = Some(k);
        self.pf.edit_jalan = true;
        self.pf.galat.clear();
        self.pesan = if push { t("Push back pit…") } else { t("Shrinkage pit…") }.into();
    }

    /// Edit pit → bentuk ulang bench di bawah string terpilih yang digeser (a6 runEdit, tanpa jalan).
    pub(super) fn bentuk_ulang_pit(&mut self) {
        let Some(sel) = self.pf.be_sel else { return };
        self.bentuk_ulang_dari(sel, None);
    }

    /// `titik` = bentuk baru string `sel` dari Edit titik; None = digeser seragam `be_d` m.
    pub(super) fn bentuk_ulang_dari(&mut self, sel: usize, titik: Option<Vec<[f64; 3]>>) {
        let (Some(pj), Some(cur)) = (self.pit_edit(), self.pf.hasil.clone()) else { return };
        if self.pf.jalan.is_some() {
            return;
        }
        let l: Vec<Vec<[f64; 3]>> = cur.hasil.s.iter().map(|q| q.pts.clone()).collect();
        let toe = ps_core::desain::edit::daftar_bench(&l).iter().find(|x| x.0 == sel).is_some_and(|x| x.3);
        let (d, up, vol0) = (self.pf.be_d, self.pf.be_up, cur.vol.tot);
        let k: Kerja = Arc::new(Mutex::new(None));
        let k2 = k.clone();
        std::thread::spawn(move || {
            let r = std::panic::catch_unwind(|| {
                match &titik {
                    Some(q) => ps_core::pit_final::bentuk_ulang_titik(&pj, &l, sel, q, toe, up),
                    None => ps_core::pit_final::bentuk_ulang(&pj, &l, sel, d, toe, up),
                }
                .map(|(mut p, b)| {
                    let z = l[sel].first().map_or(0.0, |q| q[2]);
                    let dv = p.vol.tot - vol0;
                    p.hasil.info = vec![
                        if titik.is_some() { tr!("Bentuk ulang dari {} RL {} (titik diseret) · {} bench baru · {}{} m³", if toe { "toe" } else { "crest" }, angka(z, 1), b.n, if dv >= 0.0 { "+" } else { "" }, angka(dv, 0)) } else { tr!("Bentuk ulang dari {} RL {} (geser {} m) · {} bench baru · {}{} m³", if toe { "toe" } else { "crest" }, angka(z, 1), angka(d, 1), b.n, if dv >= 0.0 { "+" } else { "" }, angka(dv, 0)) },
                        if up { tr!("Bench di atas RL {} ikut dibangun ulang ({} bench).", angka(z, 1), b.up) } else { tr!("Bench di atas RL {} tidak diubah.", angka(z, 1)) },
                    ];
                    p.hasil.warn.extend(b.warn.iter().map(|w| format!("⚠ {w}")));
                    p
                })
            })
            .unwrap_or_else(|_| Err(t("galat internal saat membentuk ulang bench").into()));
            if let Ok(mut g) = k2.lock() {
                *g = Some(r);
            }
        });
        self.pf.jalan = Some(k);
        self.pf.edit_jalan = true;
        self.pf.galat.clear();
        self.pesan = t("Membentuk ulang bench…").into();
    }

    /// Edit pit → Perdalam (a6 runDeepen): pit sekarang = pit lama, bench baru sampai RL `zt`.
    pub(super) fn perdalam_pit(&mut self, zt: f64) {
        let (Some(pj), Some(cur)) = (self.pit_edit(), self.pf.hasil.clone()) else { return };
        if self.pf.jalan.is_some() {
            return;
        }
        let l: Vec<Vec<[f64; 3]>> = cur.hasil.s.iter().map(|q| q.pts.clone()).collect();
        let vol0 = cur.vol.tot;
        let zona = self.zona_2d();
        let (sj, sl) = (self.pf.sump_jalan, self.pf.sump_lantai);
        let k: Kerja = Arc::new(Mutex::new(None));
        let k2 = k.clone();
        std::thread::spawn(move || {
            let r = std::panic::catch_unwind(|| {
                let r = match &zona {
                    Some(z) => ps_core::pit_final::perdalam_sump(&pj, &l, zt, z, sj, sl),
                    None => ps_core::pit_final::perdalam(&pj, &l, zt),
                }
                .map_err(|e| e.replace(" atau sudah di luar batas pit final", "") + t(" Saran: perlebar poligon sump, kecilkan \"Lantai sump min\", atau pilih RL lantai baru yang lebih dangkal."));
                r.map(|(mut p, e)| {
                    let mut info = vec![tr!(
                        "Lantai RL {} → {} · {} bench baru di bawah · +{} m³",
                        angka(e.zstop.min(l.iter().flatten().map(|q| q[2]).fold(f64::MAX, f64::min)), 1),
                        angka(e.zmin, 1),
                        e.n_baru,
                        angka(p.vol.tot - vol0, 0)
                    )];
                    if let Some(h) = e.h2 {
                        info.push(tr!("Tinggi bench di bawah lantai lama disesuaikan {} m agar tepat sampai RL {}.", angka(h, 1), angka(zt, 1)));
                    }
                    if e.up > 0 {
                        info.push(tr!("Pushback: lantai lama dilebarkan {} m agar muat; {} bench dinding lama disesuaikan sampai RL {}.", angka(e.delta, 1), e.up, angka(e.zstop, 1)));
                    }
                    if zona.is_some() {
                        info.push(t("Sump di dalam zona.").into());
                    }
                    if e.ms.is_some() {
                        info.push(tr!("Jalan diteruskan {} m meniru jalan lama ({}, {} m, {}%).", angka(e.rl, 0), e.mode, angka(e.rp.0, 1), angka(e.rp.1 * 100.0, 1)));
                    } else {
                        info.push(t("Tidak ada jalan lama — bench tanpa jalan.").into());
                    }
                    if e.zmin > zt + 0.5 {
                        info.push(tr!("⚠ Berhenti di RL {} sebelum target {}.", angka(e.zmin, 1), angka(zt, 1)));
                    }
                    p.hasil.info = info;
                    p
                })
            })
            .unwrap_or_else(|_| Err(t("galat internal saat memperdalam pit").into()));
            if let Ok(mut g) = k2.lock() {
                *g = Some(r);
            }
        });
        self.pf.jalan = Some(k);
        self.pf.edit_jalan = true;
        self.pf.galat.clear();
        self.pesan = t("Memperdalam pit…").into();
    }

    /// Ambil hasil "Buat pit" bila sudah selesai.
    pub(super) fn cek_pit(&mut self, ctx: &egui::Context) {
        let Some(k) = &self.pf.jalan else { return };
        let r = k.lock().ok().and_then(|mut g| g.take());
        let Some(r) = r else {
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
            return;
        };
        self.pf.jalan = None;
        match r {
            Ok(p) if self.pf.edit_jalan => {
                self.pesan = tr!("Pit diedit: lantai RL {} · {} ms", angka(p.hasil.zmin, 1), p.ms);
                self.pf.sebelum = self.pf.hasil.take();
                self.pf.hasil = Some(Arc::new(p));
                self.pilih = Pilih::PitFinal;
                self.kotor = true;
                self.hr_pit_baru();
            }
            Ok(p) => {
                // kait uji: PITSTUDIO_PERDALAM=<RL> → perdalam otomatis setelah pit dibuat
                let zt_uji = std::env::var("PITSTUDIO_PERDALAM").ok().and_then(|v| v.parse::<f64>().ok());
                self.pesan = tr!("Pit dibuat: {} bench · {} m³ galian · {} ms", p.hasil.bench.len(), angka(p.vol.tot, 0), p.ms);
                if self.topo_mati() {
                    self.pesan = t("⚠ Pit dibuat TANPA topografi karena lapisan Topografi dimatikan (galian 0 m³). Nyalakan lapisan Topografi, lalu Buat pit lagi.").into();
                }
                self.ra_pit_baru(&p);
                self.pf.terbaca = None;
                self.pf.hasil = Some(Arc::new(p));
                self.pilih = Pilih::PitFinal;
                self.kotor = true;
                self.hr_pit_baru();
                // kait uji: PITSTUDIO_RAINBOW=3 → Rainbow topografi − pit setelah pit dibuat
                if std::env::var("PITSTUDIO_RAINBOW").is_ok_and(|v| v == "3") {
                    self.buka_rainbow();
                    self.rb.drape = std::env::var("PITSTUDIO_RB_DATAR").is_err();
                    self.rb_hitung();
                }
                // kait uji: PITSTUDIO_HAULING="lurus;e,n" → Hauling Road dari ujung jalan pit (lihat hr_kait)
                if let Ok(v) = std::env::var("PITSTUDIO_HAULING") {
                    self.hr_kait(&v);
                }
                // kait uji: PITSTUDIO_STAGING → pindah ke Staging, pakai hasil ini sebagai batas, buat staging (lihat sg_kait)
                if let Ok(v) = std::env::var("PITSTUDIO_STAGING")
                    && !self.staging()
                    && self.sg.lain.is_none()
                {
                    self.sg_kait(&v);
                    return;
                }
                // kait uji: PITSTUDIO_RANCANG=1 bandingkan pola jalan, =2 lalu pakai yang terbaik
                if std::env::var_os("PITSTUDIO_RANCANG").is_some() && !self.rc.buka {
                    self.rc.buka = true;
                    self.rc_mulai();
                }
                // kait uji: PITSTUDIO_BLOK → blok tambang & jadwal dari pit ini (lihat bt_kait)
                if let Ok(v) = std::env::var("PITSTUDIO_BLOK") {
                    self.bt_kait(&v);
                }
                // kait uji: PITSTUDIO_FRONT → satu bulan front galian (lihat fr_kait)
                if let Ok(v) = std::env::var("PITSTUDIO_FRONT") {
                    self.fr_kait(&v);
                }
                // kait uji: PITSTUDIO_PANDU → desain terpandu / bench demi bench (lihat pd_kait)
                if let Ok(v) = std::env::var("PITSTUDIO_PANDU") {
                    self.pd_kait(&v, ctx);
                }
                // kait uji: PITSTUDIO_RAMPLUAR=1 banding, =2 banding lalu pakai
                if let Ok(v) = std::env::var("PITSTUDIO_RAMPLUAR")
                    && self.ro.awal()
                {
                    self.ro_buka();
                    self.ro.pakai_nanti = v == "2";
                }
                if let Some(dir) = self.pf.ekspor_tunda.take() {
                    self.ekspor_semua(&dir);
                }
                // kait uji: PITSTUDIO_SHELL=2/3 → hitung pit shell setelah pit pertama jadi
                if std::env::var("PITSTUDIO_SHELL").is_ok_and(|v| v == "2" || v == "3" || v == "4") && self.psh.hasil.is_none() && self.psh.jalan.is_none() {
                    self.psh.buka = true;
                    self.mulai_pitshell();
                }
                // kait uji: PITSTUDIO_ETITIK="string,titik,dE,dN" → Edit titik: geser satu titik, sisip & hapus, perbarui permukaan
                if let Ok(v) = std::env::var("PITSTUDIO_ETITIK") {
                    let a: Vec<f64> = v.split(',').filter_map(|x| x.trim().parse().ok()).collect();
                    if a.len() == 4 {
                        self.et_mulai();
                        let (si, vi) = (a[0] as usize, a[1] as usize);
                        if si < self.et.s.len() && vi < self.et.s[si].len() {
                            self.et.sel = Some((si, vi));
                            self.et_sisip();
                            self.et_hapus();
                            self.et.sel = Some((si, vi));
                            self.et.undo.push((self.et.s.clone(), self.et.t.clone()));
                            let n = self.et.s[si].len();
                            let p = &mut self.et.s[si][vi];
                            p[0] += a[2];
                            p[1] += a[3];
                            let q = *p;
                            if vi == 0 && n > 3 && self.et.s[si][n - 1][2] == q[2] {
                                self.et.s[si][n - 1] = q;
                            }
                            self.et.ubah = true;
                            self.et_perbarui();
                            return;
                        }
                    }
                }
                // kait uji: PITSTUDIO_MANUAL="pilih:3;offset:5,0,1;perbarui" → Edit Manual / Kuas Dinding (lihat man_kait)
                if let Ok(v) = std::env::var("PITSTUDIO_MANUAL") {
                    self.man_kait(&v);
                    return;
                }
                // kait uji: PITSTUDIO_BENTUK="urutan,jarak[,up]" → bentuk ulang string ke-urutan daftar bench
                if let Ok(v) = std::env::var("PITSTUDIO_BENTUK") {
                    let a: Vec<&str> = v.split(',').collect();
                    if let (Some(i), Some(d)) = (a.first().and_then(|x| x.parse::<usize>().ok()), a.get(1).and_then(|x| x.parse::<f64>().ok())) {
                        let l: Vec<Vec<[f64; 3]>> = self.pf.hasil.as_ref().map(|h| h.hasil.s.iter().map(|q| q.pts.clone()).collect()).unwrap_or_default();
                        if let Some(x) = ps_core::desain::edit::daftar_bench(&l).get(i) {
                            self.pf.be_sel = Some(x.0);
                            self.pf.be_d = d;
                            self.pf.be_up = a.get(2) == Some(&"up");
                            self.bentuk_ulang_pit();
                            return;
                        }
                    }
                }
                // kait uji: PITSTUDIO_EDIT_IMPOR=berkas | - → Pilih pit untuk diedit (lihat edit_kait)
                if let Ok(v) = std::env::var("PITSTUDIO_EDIT_IMPOR") {
                    self.edit_kait(&v);
                    return;
                }
                // kait uji: PITSTUDIO_SAYAT=RL → digit poligon dasar dengan tampilan disayat di RL itu
                if let Some(z) = std::env::var("PITSTUDIO_SAYAT").ok().and_then(|v| v.parse().ok()) {
                    self.prm_set("srl", Some(z));
                    self.dga.sayat = true;
                    self.dig_mulai("poly");
                }
                // kait uji: PITSTUDIO_ZONA="e,n;e,n;..." → zona / sump Edit pit
                let zb = self.pf.hasil.as_ref().map_or(0.0, |h| h.hasil.zmin);
                if self.pf.zona.is_none() {
                    if let Ok(v) = std::env::var("PITSTUDIO_ZONA") {
                        let z: Vec<[f64; 3]> = v.split(';').filter_map(|q| {
                            let mut it = q.split(',').map(|x| x.trim().parse::<f64>());
                            Some([it.next()?.ok()?, it.next()?.ok()?, zb])
                        }).collect();
                        if z.len() > 2 {
                            self.pf.zona = Some(z);
                        }
                    }
                }
                if let Some(zt) = zt_uji {
                    self.perdalam_pit(zt);
                } else if let Some(d) = std::env::var("PITSTUDIO_PUSHBACK").ok().and_then(|v| v.parse::<f64>().ok()) {
                    // kait uji: PITSTUDIO_PUSHBACK=<m> (negatif = shrinkage) setelah pit dibuat
                    self.ubah_ukuran_pit(d > 0.0, d.abs());
                }
            }
            Err(e) => {
                self.pesan = tr!("⚠ Pit tidak terbentuk: {}", e);
                self.pf.galat = e;
            }
        }
    }

    /// Hapus hasil pit (tombol "Hapus hasil").
    pub(super) fn hapus_pit(&mut self) {
        self.pd_lepas();
        self.pf.hasil = None;
        self.pf.galat.clear();
        self.hr_pit_baru();
    }

    /// Tambahkan pit (permukaan, topografi terpotong) ke mesh; `true` bila topografi sudah digambar dari hasil pit.
    pub(super) fn mesh_pit(&self, m: &mut Mesh, o: &[f64; 3]) -> bool {
        let Some(p) = &self.pf.hasil else { return false };
        let s = &p.surf.tin;
        let (pit, topo) = p.mesh_tampil(self.pf.sampai.unwrap_or(f64::NEG_INFINITY));
        ps_core::tambah_segitiga(m, &pit.x, &pit.y, &pit.z, &pit.t, o, &|z| ps_core::warna_pit(z, s.z0, s.z1));
        for q in &topo {
            ps_core::tambah_topo(m, &q.x, &q.y, &q.z, &q.t, o);
        }
        !p.mesh_topo.is_empty()
    }

    /// titik topografi yang sudah tergali pit yang tampil
    pub(super) fn pit_tergali(&self, p: [f64; 3]) -> bool {
        self.pf.hasil.as_ref().filter(|h| !h.mesh_topo.is_empty()).is_some_and(|h| {
            // di luar grid pit = NaN: tidak tergali
            ps_core::tin_pit::grid_z(&h.surf.g, p[0], p[1]) < p[2] - 0.3 && self.pf.sampai.is_none_or(|rl| rl < p[2] - 0.3)
        })
    }

    /// Garis string pit (crest / toe / lantai / garis potong topo) berwarna, format `impor::vertex_garis`.
    pub(super) fn garis_pit(&self, v: &mut Vec<f32>, o: [f64; 3]) {
        let Some(p) = &self.pf.hasil else { return };
        let bulan = self.fr_string();
        // string bench dipotong di topografi seperti HTML; garis potong topografi (`day`) dan jalan luar utuh
        let potong = p.hasil.s.iter().chain(&bulan).flat_map(|s| p.potongan_tampil(s).into_iter().map(move |q| (s, q)));
        for (s, pts) in potong.chain(p.day.iter().map(|s| (s, s.pts.clone()))) {
            let c = ps_core::hex(self.wr.string(&s.t));
            for w in pts.windows(2).filter(|w| self.pf.sampai.is_none_or(|rl| w[0][2].min(w[1][2]) >= rl - 0.05)) {
                for q in w {
                    v.extend_from_slice(&[(q[0] - o[0]) as f32, (q[1] - o[1]) as f32, (q[2] - o[2]) as f32]);
                    v.extend_from_slice(&c);
                }
            }
        }
    }

    /// Panel Properti → Pit final.
    pub(super) fn properti_pit_final(&mut self, ui: &mut egui::Ui) {
        ui.label(tebal(self.nama_jenis()));
        ui.add_space(4.0);
        self.sg_panel_batas(ui);
        self.properti_bentuk_awal(ui);
        ui.add_space(4.0);
        let ada_base = self.pit.as_ref().is_some_and(|p| p.get("base").is_some_and(|b| !b.is_null()));
        // pit impor (Edit pit) tetap punya hasil dan bagian edit walau project belum punya bentuk awal
        let ada_pit = self.pf.hasil.is_some() || self.pf.jalan.is_some() || !self.pf.galat.is_empty();
        if !ada_base && !ada_pit {
            ui.label(
                RichText::new(t("Project ini belum punya bentuk awal pit: gambar garis urat / poligon di atas."))
                    .color(redup())
                    .small(),
            );
            return;
        }
        ui.horizontal(|ui| {
            let sibuk = self.pf.jalan.is_some();
            if ui
                .add_enabled(!sibuk && ada_base, egui::Button::new(if self.staging() { t("Buat staging") } else { t("Buat pit") }))
                .on_hover_text(t("Bentuk awal → bench-bench → permukaan pit & volume (mode dari dasar, tanpa jalan)"))
                .clicked()
            {
                self.buat_pit();
            }
            if ui.add_enabled(!sibuk && ada_base, egui::Button::new(t("▤ Bench demi bench"))).on_hover_text(t("Pratinjau satu bench dan jalannya, atur arah / switchback / zona turun, terima, lalu lanjut ke bench berikutnya")).clicked() {
                if self.pd.jalan() { self.pd.buka = true } else { self.pd_mulai(false, ui.ctx()) }
            }
            if sibuk {
                ui.spinner();
            } else if self.pf.hasil.is_some() && ui.button(t("Hapus hasil")).clicked() {
                self.hapus_pit();
            }
        });
        if !self.pf.galat.is_empty() {
            ui.colored_label(Color32::from_rgb(0xc9, 0x2a, 0x2a), tr!("⚠ {}", self.pf.galat));
        }
        let Some(p) = self.pf.hasil.clone() else { return };
        let ztop = p.hasil.bench.last().map_or(f64::NAN, |b| b.zc);
        ui.add_space(6.0);
        egui::Grid::new("pf_kpi").num_columns(2).striped(true).spacing([14.0, 5.0]).show(ui, |ui| {
            let mut baris = |k: &str, v: String| {
                ui.label(RichText::new(k).color(redup()));
                ui.label(v);
                ui.end_row();
            };
            baris(t("Bench"), p.hasil.bench.len().to_string());
            baris(t("Galian"), tr!("{} m³", angka(p.vol.tot, 0)));
            baris(t("Bukaan pit"), tr!("{} m²", angka(p.vol.area, 0)));
            baris(t("Kedalaman"), format!("{} m", angka(ztop - p.hasil.zmin, 1)));
            baris(t("Lantai"), format!("RL {}", angka(p.hasil.zmin, 1)));
            baris(t("Crest teratas"), format!("RL {}", angka(ztop, 1)));
        });
        if let Some(l) = p.lereng_total() {
            // overall slope aktual (termasuk jalan) vs batas pO; geometri tidak diubah, hanya ditandai
            let batas = self.prm_f("pO");
            let lewat = batas.is_some_and(|b| l.curam > b + 0.5);
            let mut s = tr!("Overall slope aktual: rata-rata {}°, paling curam {}°", angka(l.rata, 1), angka(l.curam, 1));
            if let Some(b) = batas {
                s += &format!(" ({} {}°)", if lewat { t("melebihi batas") } else { t("dalam batas") }, angka(b, 1));
            }
            ui.label(RichText::new(s).small().color(if lewat { Color32::from_rgb(0xc9, 0x2a, 0x2a) } else { redup() }))
                .on_hover_text(t("Dari crest teratas yang masih di dalam tanah ke lantai terdekat. Paling curam = persentil 95. Pemeriksaan ini tidak mengubah desain dan bukan pengganti analisis geoteknik."));
        }
        self.sg_info(ui, &p);
        for w in &p.hasil.warn {
            let w = w.trim_start_matches(['⚠', ' ']);
            let (c, w) = if let Some(x) = w.strip_prefix('ℹ') { (redup(), x.trim()) } else { (Color32::from_rgb(0xb3, 0x5c, 0x00), w) };
            ui.label(RichText::new(i18n::catatan(w)).color(c).small());
        }
        if let Some(n) = &p.rapi {
            self.baris_rapi(ui, n);
        }
        // info panel hasil (perbaikan otomatis jalan terlipat a11)
        for w in &p.hasil.info {
            let c = if w.starts_with('⚠') { Color32::from_rgb(0xb3, 0x5c, 0x00) } else { redup() };
            ui.label(RichText::new(w.trim_start_matches(['⚠', 'ℹ', ' '])).color(c).small());
        }
        self.tombol_terbaca(ui);
        ui.add_space(6.0);
        let buka = self.pf.buka_bagian.take_if(|b| *b == "edit").is_some();
        egui::CollapsingHeader::new(t("Edit pit")).default_open(false).open((buka || self.et.aktif || self.man.kuas).then_some(true)).show(ui, |ui| {
            ui.small(RichText::new(t("Bench baru di bawah lantai pit sekarang. Bila lantai baru tidak muat, dinding lama didorong (pushback) sampai menyatu dengan desain lama; jalan meniru jalan lama.")).color(redup()));
            let h = if p.prm[0] > 0.0 { p.prm[0] } else { 10.0 };
            let mut zt = self.pf.zt.unwrap_or(p.hasil.zmin - 2.0 * h);
            ui.horizontal(|ui| {
                ui.label(RichText::new(t("RL lantai baru")).color(redup()));
                if ui.add(egui::DragValue::new(&mut zt).speed(1.0).suffix(" m")).changed() {
                    self.pf.zt = Some(zt);
                }
                let sibuk = self.pf.jalan.is_some();
                if ui.add_enabled(!sibuk && zt < p.hasil.zmin - 0.5, egui::Button::new(t("Perdalam"))).clicked() {
                    self.perdalam_pit(zt);
                }
            });
            ui.separator();
            self.et_panel(ui);
            ui.separator();
            ui.small(RichText::new(t("Bentuk ulang: string bench terpilih digeser horizontal (+ keluar, − ke dalam), bench di bawahnya dibangun ulang sampai lantai.")).color(redup()));
            let l: Vec<Vec<[f64; 3]>> = p.hasil.s.iter().map(|q| q.pts.clone()).collect();
            let db = ps_core::desain::edit::daftar_bench(&l);
            let lb = |x: &(usize, f64, f64, bool)| format!("RL {} · {} · {} m²", angka(x.1, 1), if x.3 { "toe" } else { "crest" }, angka(x.2, 0));
            let cur = self.pf.be_sel.and_then(|i| db.iter().find(|x| x.0 == i)).map(lb).unwrap_or_else(|| t("pilih string…").to_string());
            ui.horizontal(|ui| {
                egui::ComboBox::from_id_salt("be_sel").selected_text(cur).width(210.0).show_ui(ui, |ui| {
                    for x in &db {
                        ui.selectable_value(&mut self.pf.be_sel, Some(x.0), lb(x));
                    }
                });
                ui.add(egui::DragValue::new(&mut self.pf.be_d).speed(0.5).range(-100.0..=100.0).suffix(" m"));
            });
            ui.horizontal(|ui| {
                ui.checkbox(&mut self.pf.be_up, t("bench di atas ikut"));
                let sibuk = self.pf.jalan.is_some();
                if ui.add_enabled(!sibuk && self.pf.be_sel.is_some(), egui::Button::new(t("Bentuk ulang"))).clicked() {
                    self.bentuk_ulang_pit();
                }
            });
            ui.separator();
            ui.small(RichText::new(t("Push Back / Shrinkage: semua string digeser horizontal sejauh jarak ini (keluar / ke dalam); bench & jalan lama tetap sejajar.")).color(redup()));
            ui.horizontal(|ui| {
                ui.label(RichText::new(t("Jarak")).color(redup()));
                ui.add(egui::DragValue::new(&mut self.pf.rsz_d).speed(0.5).range(0.5..=200.0).suffix(" m"));
                let sibuk = self.pf.jalan.is_some();
                let d = self.pf.rsz_d.max(0.5);
                if ui.add_enabled(!sibuk, egui::Button::new(t("Push Back"))).clicked() {
                    self.ubah_ukuran_pit(true, d);
                }
                if ui.add_enabled(!sibuk, egui::Button::new(t("Shrinkage"))).clicked() {
                    self.ubah_ukuran_pit(false, d);
                }
            });
            ui.separator();
            ui.small(RichText::new(t("Zona: bila digambar, Push Back / Shrinkage hanya di dalam zona dan Perdalam menjadi sump di dalam zona.")).color(redup()));
            ui.horizontal_wrapped(|ui| {
                let on = self.dig.aktif == Some("zona");
                let lb = if on { format!("✓ {}", t("Selesai")) } else { t("Gambar zona").to_string() };
                if ui.selectable_label(on, lb).clicked() {
                    if on { self.dig_selesai() } else { self.dig_mulai("zona") }
                }
                if on && ui.button(t("Batal")).clicked() {
                    self.dig_batal();
                }
                if self.pf.zona.is_some() && !on && ui.button(t("Hapus zona")).clicked() {
                    self.pf.zona = None;
                }
            });
            if self.pf.zona.is_some() {
                ui.horizontal(|ui| {
                    ui.checkbox(&mut self.pf.sump_jalan, t("Jalan ke sump"));
                    ui.label(RichText::new(t("Lantai sump min")).color(redup()));
                    ui.add(egui::DragValue::new(&mut self.pf.sump_lantai).speed(0.5).range(0.0..=200.0).suffix(" m"));
                });
            }
            if self.pf.sebelum.is_some() && ui.button(t("Batalkan edit")).clicked() {
                self.pf.hasil = self.pf.sebelum.take();
                self.kotor = true;
            }
        });
        egui::CollapsingHeader::new(t("Volume per bench")).default_open(false).show(ui, |ui| {
            egui::Grid::new("pf_vol").num_columns(3).striped(true).spacing([10.0, 3.0]).show(ui, |ui| {
                ui.label(RichText::new(t("Bench (RL)")).color(redup()));
                ui.label(RichText::new(t("Volume m³")).color(redup()));
                ui.label(RichText::new(t("Kumulatif m³")).color(redup()));
                ui.end_row();
                let mut c = 0.0;
                for r in p.vol.rows.iter().rev() {
                    c += r.v;
                    ui.label(format!("{} – {}", angka(r.lo, 1), angka(r.hi, 1)));
                    ui.label(angka(r.v, 0));
                    ui.label(angka(c, 0));
                    ui.end_row();
                }
            });
            ui.label(
                RichText::new(tr!(
                    "Volume = topografi dikurangi permukaan pit (grid {} m), dibagi per interval tinggi bench dari lantai. Tanpa faktor swell.",
                    p.vol.cell
                ))
                .color(redup())
                .small(),
            );
        });
        ui.add_space(8.0);
        ui.label(tebal(t("Ekspor")));
        ui.checkbox(&mut self.pf.potong, t("Potong string di topografi (hanya bagian galian)"));
        ui.checkbox(&mut self.pf.tutup, t("Tutup string (bench ditutup mengikuti kontur topografi)"));
        for (i, nm) in
            [t("String pit Surpac (.str)"), t("String pit (.dxf, polyline 3D)"), t("Permukaan akhir (.dxf 3DFACE)"), t("Tabel volume per bench (.csv)")]
                .into_iter()
                .enumerate()
        {
            if ui.button(nm).clicked() {
                self.ekspor(i, None);
            }
        }
    }

    /// Tulis satu berkas ekspor (0 = .str, 1 = .dxf, 2 = .dxf permukaan, 3 = .csv); `dir` = tanpa dialog (kait uji).
    fn ekspor(&mut self, jenis: usize, dir: Option<&std::path::Path>) {
        let Some(p) = self.pf.hasil.clone() else { return };
        if jenis == 3 && p.mesh_topo.is_empty() {
            self.pesan = t("⚠ Volume perlu topografi.").into();
            return;
        }
        let (tgl, hari) = tanggal();
        let a = p.awalan();
        let (nm, isi, ext) = match jenis {
            0 => (format!("{a}_{hari}.str"), p.teks_str(&tgl, self.pf.potong, self.pf.tutup), "str"),
            1 => (format!("{a}_string_{hari}.dxf"), p.teks_dxf(self.pf.potong, self.pf.tutup), "dxf"),
            2 => (format!("{a}_permukaan_akhir_{hari}.dxf"), p.teks_dxf_permukaan(), "dxf"),
            _ => (format!("{a}_volume_{hari}.csv"), p.teks_csv(), "csv"),
        };
        let path = match dir {
            Some(d) => Some(d.join(&nm)),
            None => rfd::FileDialog::new().add_filter(ext, &[ext]).set_file_name(&nm).save_file(),
        };
        let Some(path) = path else { return };
        match std::fs::write(&path, isi) {
            Ok(()) => self.pesan = tr!("Diekspor: {}", path.display()),
            Err(e) => self.pesan = tr!("⚠ Gagal mengekspor: {}", e),
        }
    }

    fn ekspor_semua(&mut self, dir: &std::path::Path) {
        let _ = std::fs::create_dir_all(dir);
        for i in 0..4 {
            self.ekspor(i, Some(dir));
        }
        self.az_ekspor(Some(dir));
    }
}
