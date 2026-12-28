//! Blok tambang & jadwal dari pit yang sedang didesain (a31 / a40 / a41 / a53 / a54 / a55 / a67): batas fase, ukuran blok,
//! kalender kerja, fleet + pustaka unit alat, cara gali Klik blok / Otomatis. Mesin: `ps_core::bentuk_blok`, `rencana`, `jadwal`.

use super::*;
use ps_core::bentuk_blok::{self as bb, Dasar, Kalender, Ukuran, Unit};
use ps_core::cadangan::{AturanData, KelasData};
use ps_core::rencana::{HasilKlik, Klik};
use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize)]
pub struct FleetU {
    pub nm: String,
    /// id unit di pustaka
    pub u: String,
    pub n: u32,
}

/// yang ikut tersimpan di project (`jadwal_native`)
#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Atur {
    pub uk: Ukuran,
    pub unit: Vec<Unit>,
    pub fleet: Vec<FleetU>,
    pub kal: Kalender,
    pub manual: bool,
    pub isi: bool,
    /// target & aturan (`tg` / `sq`)
    pub tg: serde_json::Map<String, serde_json::Value>,
    pub sq: serde_json::Map<String, serde_json::Value>,
}

impl Default for Atur {
    fn default() -> Self {
        let kini = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64 / 86400);
        let (y, m, d) = bb::tanggal(kini + 1);
        let o = |v: serde_json::Value| v.as_object().cloned().unwrap_or_default();
        Atur {
            uk: Ukuran::default(),
            unit: Unit::bawaan(),
            fleet: vec![FleetU { nm: "Fleet A1".into(), u: "u_ex120".into(), n: 1 }],
            kal: Kalender { start: format!("{y}-{m:02}-{d:02}"), ..Default::default() },
            manual: true,
            isi: false,
            // plCfgDef
            tg: o(json!({"ore":0,"gmin":0,"srmax":0,"bcm":0})),
            sq: o(json!({"mode":"bench","ds":1,"db":1,"lead":1,"prec":true,"acc":true,"ramp":true,"lead2":3})),
        }
    }
}

#[derive(Default)]
pub struct BlokUi {
    pub a: Atur,
    pub bnd: Vec<[f64; 2]>,
    /// jadwal yang tampil dihitung dari pit project ini (bukan data demo)
    pub dari_pit: bool,
    pub klik: Klik,
    /// volume pit saat blok dihitung (tanda blok basi)
    vol: f64,
    unit_buka: bool,
    /// klik blok di 3D = kunci ke periode terpilih
    pub kunci_on: bool,
    /// hasil jadwal tampil sebagai permukaan galian (bukan blok)
    pub muka: bool,
    pub cabang: Vec<cabang_ui::Cabang>,
}

impl BlokUi {
    /// kapasitas fleet (BCM/shift) = jumlah unit × kapasitas unit
    fn kap(&self, f: &FleetU) -> f64 {
        self.a.unit.iter().find(|u| u.id == f.u).map_or(0.0, |u| u.kapasitas() * f64::from(f.n.max(1)))
    }
}

fn angka_isi(ui: &mut egui::Ui, lab: &str, v: &mut f64, r: std::ops::RangeInclusive<f64>, sat: &str) -> bool {
    ui.label(RichText::new(lab).color(redup()));
    ui.add(egui::DragValue::new(v).range(r).speed(0.5).max_decimals(3).suffix(sat)).changed()
}

impl App {
    /// project dibuka: batas fase (`sched` format HTML) dan pengaturan jadwal native
    pub(super) fn bt_buka(&mut self) {
        self.bt = Default::default();
        let Some(pj) = &self.pit else { return };
        if let Some(a) = pj.get("jadwal_native").and_then(|v| serde_json::from_value(v.clone()).ok()) {
            self.bt.a = a;
        }
    }

    /// batas fase & pengaturan jadwal ke project sebelum disimpan
    pub(super) fn bt_simpan(&self, pj: &mut serde_json::Value) {
        if !self.bt.dari_pit && self.bt.bnd.is_empty() && self.jl.tugas.is_empty() && self.jl.fase.len() < 2 {
            return;
        }
        let mut a = self.bt.a.clone();
        if let Some(j) = self.jadwal.as_ref().filter(|_| self.bt.dari_pit) {
            (a.tg, a.sq) = (j.cfg.tg.clone(), j.cfg.sq.clone());
        }
        pj["jadwal_native"] = serde_json::to_value(a).unwrap_or_default();
        if !pj["sched"]["phs"].is_array() {
            pj["sched"] = json!({"v":1,"nid":1,"ph":0,"set":{},"phs":[{"nm":"Fase 1","off":0,"lock":false,"bnd":null,"base":null,"out":null,"tasks":[]}]});
        }
        self.jl_simpan(pj);
    }

    fn bt_batas_pit(&mut self) {
        let Some(p) = &self.pf.hasil else {
            self.pesan = t("Belum ada pit: klik Buat pit dulu.").into();
            return;
        };
        match bb::batas_dari_pit(p, &|x, y| p.topo_z(x, y)) {
            Ok(b) => {
                self.pesan = tr!("Batas fase diambil dari tapak galian pit ({} titik).", b.len());
                self.bt.bnd = b;
            }
            Err(e) => self.pesan = format!("⚠ {e}"),
        }
    }

    /// poligon batas fase selesai digambar
    pub(super) fn bt_dig(&mut self, pts: &[[f64; 3]]) {
        if pts.len() < 3 {
            self.pesan = t("Poligon minimal 3 titik.").into();
            return;
        }
        self.bt.bnd = pts.iter().map(|p| [p[0], p[1]]).collect();
        self.dig = Default::default();
        self.pesan = tr!("Batas fase: {} titik. Lanjut ke langkah 2 lalu ▶ Hitung blok tambang.", pts.len());
    }

    /// ▶ Hitung blok tambang: grid, lantai, strip × blok, cadangan, lalu masukan jadwal
    pub(super) fn bt_hitung(&mut self) {
        if self.bt.bnd.is_empty() {
            self.bt_batas_pit();
        }
        if let Err(e) = self.bt_hitung_isi() {
            laporkan_galat(t("Hitung blok tambang gagal"), &e);
            self.pesan = format!("⚠ {e}");
        }
    }

    fn bt_hitung_isi(&mut self) -> Result<(), String> {
        let p = self.pf.hasil.as_ref().ok_or_else(|| t("Belum ada pit: klik Buat pit dulu.").to_string())?;
        let topo = self.lapisan.iter().find(|l| l.jenis == impor::Jenis::Topo && l.tampil).map(|l| l.garis.clone());
        let lb = self.lapisan.iter().find(|l| l.bm.is_some());
        let m = lb.and_then(|l| l.bm.as_ref());
        let num: Vec<String> = m.map_or(Vec::new(), |m| m.num.keys().cloned().collect());
        // aturan kadar yang sudah dipilih dipertahankan; selain itu bawaan HTML (au, sg, LG ≥ 0,4, HG ≥ 1)
        let cari = |n: &[&str]| num.iter().find(|x| n.contains(&x.to_lowercase().as_str())).cloned();
        let at = match &self.aturan_ui {
            Some(a) => AturanData {
                attr: a.attr.clone(),
                sg: a.sg.clone().unwrap_or_default(),
                sgc: a.sgc,
                prop: a.proporsional,
                sg_vol: a.sg_vol,
                kelas: a.kelas.iter().map(|k| KelasData { nama: k.nama.clone(), lo: k.lo, hi: k.hi }).collect(),
            },
            None => AturanData {
                attr: cari(&["au", "au_ppm", "grade", "kadar"]).or(num.first().cloned()).unwrap_or_default(),
                sg: cari(&["sg", "density", "den"]).unwrap_or_default(),
                sgc: 2.6,
                prop: false,
                sg_vol: 2.5,
                kelas: vec![KelasData { nama: "LG".into(), lo: 0.4, hi: Some(1.0) }, KelasData { nama: "HG".into(), lo: 1.0, hi: None }],
            },
        };
        let mut h = bb::bentuk(&self.bt.bnd, &self.bt.a.uk, &|x, y| p.topo_z(x, y), topo.as_deref(), &Dasar::Pit(p), at, lb.map(|l| l.nama.clone()))?;
        let s = ps_core::cadangan::siapkan(&h.proyek)?;
        let r = s.hitung(m.map(|m| &**m))?;
        bb::isi_blok(&mut h.proyek, &r);
        if h.proyek.blok.is_empty() {
            return Err(t("Tidak ada blok tambang bervolume di dalam batas fase.").into());
        }
        let sa = self.jadwal.as_ref().filter(|_| self.bt.dari_pit).map_or(String::new(), |j| cfg_str(&j.cfg.tg, "sattr"));
        let inp = bb::masukan_jadwal(&h.proyek, &r, &sa, Vec::new())?;
        let cfg = match self.jadwal.take().filter(|_| self.bt.dari_pit) {
            Some(j) => j.cfg,
            None => Pengaturan { tg: self.bt.a.tg.clone(), sq: self.bt.a.sq.clone() },
        };
        let (n, vol, bm) = (inp.blok.len(), inp.blok.iter().map(|o| o.vol).sum::<f64>(), m.is_some());
        self.bt.vol = p.vol.tot;
        // titik pusat dunia berpindah ke grid blok: kamera ikut digeser supaya pandangan tidak melompat
        let (a, b) = (self.proyek.pusat(), h.proyek.pusat());
        self.kam.target += Vec3::new((a[0] - b[0]) as f32, (a[1] - b[1]) as f32, (a[2] - b[2]) as f32);
        self.proyek = h.proyek;
        self.bt.a.uk = h.ukuran;
        self.siap = Some(s);
        self.cadangan = None;
        self.lap_bm.blok = r.blok;
        self.jadwal = Some(DataJadwal { inp, fleet: Vec::new(), kal: Vec::new(), cfg, kal_info: String::new(), ringkas: String::new(), peringatan: false, ms: 0.0, hasil: None });
        self.bt.dari_pit = true;
        self.bt.klik = Default::default();
        self.bt.cabang.clear();
        self.ada_hasil = false;
        self.jl.hasil = None;
        (self.tampil.bench_min, self.tampil.bench_maks) = rentang_bench(&self.proyek);
        self.tampil.sampai_periode = 0;
        self.tampil.warna = if bm { ModeWarna::OreWaste } else { ModeWarna::Bench };
        self.un.warna = Default::default();
        self.terpilih = None;
        self.kotor = true;
        self.pesan = tr!("Blok tambang: {} blok · {} BCM{}.", n, angka(vol, 0), if bm { "" } else { t(" · tanpa block model (tanpa kadar)") });
        Ok(())
    }

    /// kait uji `PITSTUDIO_BLOK="bench,strip,blok,az;auto|klik=s|b,s|b…;lap=1..4;unit;simpan=berkas"`: blok dari tapak pit, lalu jadwal
    /// (`klik`: blok teratas kolom itu; diawali `!` = Jalankan dulu sebelum klik berikutnya)
    pub(super) fn bt_kait(&mut self, v: &str) {
        // sekali saja: pit yang dibuat ulang oleh kait ini tidak menjalankannya lagi
        static SUDAH: std::sync::Once = std::sync::Once::new();
        let mut kali_ini = false;
        SUDAH.call_once(|| kali_ini = true);
        if kali_ini {
            self.bt_perintah(v);
        }
    }

    /// perintah berurutan `bt_kait` (kait uji dan demo terpandu)
    pub(super) fn bt_perintah(&mut self, v: &str) {
        self.ps_buka = true;
        for a in v.split(';') {
            let (k, x) = a.split_once('=').unwrap_or((a, ""));
            match k {
                "auto" => {
                    self.bt.a.manual = false;
                    self.jalankan_jadwal(true);
                }
                "klik" => {
                    self.bt.a.manual = true;
                    self.langkah = 3;
                    for q in x.split(',') {
                        if q == "!" {
                            self.jalankan_jadwal(true);
                            continue;
                        }
                        let n: Vec<i32> = q.split('|').filter_map(|y| y.parse().ok()).collect();
                        let i = self.proyek.blok.iter().enumerate().filter(|(_, o)| n == [o.s, o.b]).max_by_key(|(_, o)| o.k).map(|q| q.0);
                        if let Some(i) = i {
                            self.bt_klik(i, false);
                        }
                    }
                }
                "jalur" => self.jl_kait(x),
                "angkut" => self.jl_kait_angkut(x),
                "turun" => {
                    // batas fase x,y/x,y/… lalu Turun per bench
                    if !x.is_empty() {
                        self.bt.bnd = x.split('/').filter_map(|q| q.split_once(',')).filter_map(|(x, y)| Some([x.parse().ok()?, y.parse().ok()?])).collect();
                    }
                    self.langkah = 3;
                    self.jl_turun();
                }
                // `rinci=sxs:1.28:unsur,…`: kategori Oxide / Sulfide + unsur lain, Properti block model terbuka
                "rinci" => {
                    if let Some(i) = self.lapisan.iter().position(|l| l.bm.is_some()) {
                        self.pilih = Pilih::Lapisan(i);
                        let mut a = self.b3_aturan(self.lapisan[i].bm.as_ref().expect("bm"));
                        let q: Vec<&str> = x.split(':').collect();
                        a.rinci.atribut = Some(q[0].into());
                        a.rinci.kategori = ps_core::cadangan::Rinci::oksida(q.get(1).and_then(|v| v.parse().ok()).unwrap_or(0.8));
                        a.rinci.unsur = q.get(2).map_or(Vec::new(), |u| u.split(',').map(Into::into).collect());
                        self.aturan_ui = Some(a);
                    }
                }
                // `gt=fleet|kelas|ringkas|tutup`: laporan grade × tonnage jadwal jalur
                "gt" => {
                    (self.lap_bm.per_periode, self.lap_bm.buka) = (true, !x.contains("tutup"));
                    self.ps_buka &= !x.contains("tutup");
                    self.lap_bm.per_fleet = x.contains("fleet");
                    self.lap_bm.ringkas = x.contains("ringkas");
                    self.jl.warna_kelas = x.contains("kelas");
                }
                "muka_jadwal" => {
                    self.tampil.sampai_periode = x.parse().unwrap_or(1);
                    self.mj_set(true);
                }
                "face" => (1..=2).for_each(|n| self.mj_ekspor(n, Some(format!("{x}{n}").into()))),
                // kunci=s|b@periode,… (blok teratas kolom) lalu Jalankan ulang · cabang=simpan / nomor yang dipakai
                "kunci" => {
                    for q in x.split(',') {
                        let Some((sb, p)) = q.split_once('@') else { continue };
                        let n: Vec<i32> = sb.split('|').filter_map(|y| y.parse().ok()).collect();
                        let i = self.proyek.blok.iter().enumerate().filter(|(_, o)| n == [o.s, o.b]).max_by_key(|(_, o)| o.k).map(|q| q.0);
                        if let Some(i) = i {
                            self.tampil.sampai_periode = p.parse().unwrap_or(1);
                            (self.bt.kunci_on, self.langkah) = (true, 4);
                            self.bt_klik(i, false);
                        }
                    }
                    self.jalankan_jadwal(true);
                }
                "cabang" => match x.parse() {
                    Ok(i) => self.cb_pakai(i),
                    Err(_) => self.cb_simpan(),
                },
                "fase" => {
                    self.fs_lanjut();
                    if x == "salin" {
                        self.fs_salin();
                    }
                }
                "ulang" => {
                    self.jl_jalankan();
                }
                "muka" => {
                    self.jl.muka_pakai = x == "2";
                    self.mk_mulai();
                }
                "ekspor" => (1..=3).for_each(|n| self.jl_ekspor(n, Some(format!("{x}{n}").into()))),
                "lap" => self.langkah = x.parse().unwrap_or(3),
                "unit" => self.bt.unit_buka = true,
                "simpan" => self.simpan_pit(Some(x.into())),
                _ => {
                    let n: Vec<f64> = k.split(',').filter_map(|y| y.trim().parse().ok()).collect();
                    if let [h, s, b, az] = n[..] {
                        self.bt.a.uk = Ukuran { bench: h, strip: s, blok: b, az, ..Default::default() };
                    }
                    // "-" = tanpa menghitung blok (cara gali jalur alat)
                    if k != "-" {
                        self.bt_hitung();
                    }
                }
            }
        }
        self.un_kait();
        eprintln!("[blok] {} blok · {} periode · {}", self.proyek.blok.len(), self.proyek.periode.len(), self.pesan);
    }

    /// kapasitas fleet, kalender dan titik jalan terbaru ke mesin jadwal
    pub(super) fn bt_siapkan_jalan(&mut self) -> Result<(), String> {
        let kal: Vec<PeriodeKal> = self.bt.a.kal.susun(self.bt.a.kal.sediaan())?.into_iter().map(|q| PeriodeKal { lab: i18n::label_periode(&q.0.lab), ..q.0 }).collect();
        let fleet = self.bt.a.fleet.iter().map(|f| Fleet { cap: self.bt.kap(f), role: None }).collect();
        if let Some(j) = &mut self.jadwal {
            (j.kal, j.fleet) = (kal, fleet);
        }
        Ok(())
    }

    /// klik blok di 3D menambah antrean gali (true = klik dipakai)
    pub(super) fn bt_klik(&mut self, i: usize, shift: bool) -> bool {
        let kunci = self.bt.kunci_on && self.ps_buka && self.langkah >= 3 && !self.jl.aktif;
        if !kunci && !(self.bt.dari_pit && self.bt.a.manual && self.ps_buka && self.langkah == 3) {
            return false;
        }
        let (Some(j), Some(key)) = (&self.jadwal, self.proyek.blok.get(i).map(|o| o.key.clone())) else { return false };
        let b = &j.inp.blok;
        let Some(i) = b.iter().position(|o| o.key == key) else { return false };
        let nm = |i: usize| format!("RL {} S{}-{:02}", angka(b[i].k as f64 * j.inp.bh, 1), b[i].s, b[i].b);
        if kunci {
            let n = nm(i);
            self.cb_klik(&key, &n, shift);
            return true;
        }
        self.pesan = match self.bt.klik.klik(b, i, shift) {
            HasilKlik::Masuk(q) => tr!("Dipilih: {} (antrean #{}).", nm(q), self.bt.klik.antrean.len()),
            HasilKlik::Keluar(q) => tr!("{} batal dipilih.", nm(q)),
            HasilKlik::Menunggu(q) => tr!("Kolom ini sudah dipilih ({}). Tekan ▶ Jalankan dulu, baru bisa diturunkan ke bench berikutnya.", nm(q)),
            HasilKlik::Dasar => t("Kolom ini sudah sampai bench terbawah desain.").into(),
            HasilKlik::SudahJalan => t("Blok ini sudah dijalankan: tidak bisa dikeluarkan dengan Shift + klik.").into(),
        };
        true
    }

    /// batas fase dan nomor antrean klik di atas 3D
    pub(super) fn bt_overlay(&self, p: &egui::Painter, ke: &dyn Fn(f64, f64, f64) -> Option<egui::Pos2>) {
        if !self.ps_buka || self.pit.is_none() {
            return;
        }
        let tz = |x: f64, y: f64| self.pf.hasil.as_ref().map(|h| h.topo_z(x, y)).filter(|z| z.is_finite());
        if self.langkah <= 2 && self.bt.bnd.len() > 2 {
            let n = self.bt.bnd.len();
            let l: Vec<egui::Pos2> = (0..n)
                .flat_map(|i| {
                    let (a, b) = (self.bt.bnd[i], self.bt.bnd[(i + 1) % n]);
                    (0..8).map(move |k| [a[0] + (b[0] - a[0]) * k as f64 / 8.0, a[1] + (b[1] - a[1]) * k as f64 / 8.0])
                })
                .filter_map(|q| ke(q[0], q[1], tz(q[0], q[1]).unwrap_or(0.0) + 0.5))
                .collect();
            p.add(egui::Shape::closed_line(l, Stroke::new(2.0, Color32::from_rgb(0x7b, 0x2f, 0xbf))));
        }
        let Some(j) = self.jadwal.as_ref().filter(|_| self.langkah >= 3 && !self.jl.aktif && self.lx.p.label && !self.lx.solo) else { return };
        let k = &self.bt.klik;
        let antre = self.bt.dari_pit && self.bt.a.manual && self.langkah == 3;
        let label = k.antrean.iter().enumerate().skip(if antre { k.n_antrean } else { usize::MAX }).map(|(n, key)| (key, format!("#{}", n + 1), Color32::from_rgb(0xb3, 0x5c, 0x00)));
        let label = label.chain(k.kunci.iter().map(|(key, p)| (key, format!("P{}", p + 1), Color32::from_rgb(0x2b, 0x5f, 0x9e))));
        for (key, teks, warna) in label {
            let Some(o) = j.inp.blok.iter().find(|o| &o.key == key) else { continue };
            let g = &self.proyek;
            let (mut c, mut m) = ([0.0; 3], 0.0);
            for i in 0..g.nx * g.ny {
                if g.strip[i] == Some(o.s) && g.blokx[i] == Some(o.b)
                    && let Some((_, top)) = g.rentang(i, o.k)
                    && let (Some(x), Some(y)) = (j.inp.grid.cx[i], j.inp.grid.cy[i])
                {
                    c = [c[0] + x, c[1] + y, c[2] + top];
                    m += 1.0;
                }
            }
            if m > 0.0
                && let Some(q) = ke(c[0] / m, c[1] / m, c[2] / m + 2.0)
            {
                let g = p.layout_no_wrap(teks, egui::FontId::proportional(13.0), Color32::WHITE);
                let r = egui::Rect::from_center_size(q, g.size() + Vec2::new(8.0, 4.0));
                p.rect_filled(r, 3.0, warna);
                p.galley(r.min + Vec2::new(4.0, 2.0), g, Color32::WHITE);
            }
        }
    }

    /// langkah 1: topografi, pit dan batas fase
    pub(super) fn bt_data(&mut self, ui: &mut egui::Ui) {
        let topo = self.lapisan.iter().filter(|l| l.jenis == impor::Jenis::Topo && l.tampil).count();
        let bm = self.lapisan.iter().find(|l| l.bm.is_some()).map(|l| l.nama.clone());
        let pit = self.pf.hasil.as_ref().map(|p| p.vol.tot);
        Self::kartu(ui, |ui| {
            ui.label(tebal(t("Data & area")));
            let mut b = |ok: bool, k: &str, v: String| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(if ok { "✓" } else { "–" }).color(if ok { OK } else { redup() }));
                    ui.label(RichText::new(k).color(redup()));
                    ui.label(v);
                });
            };
            b(topo > 0, t("Topografi"), if topo > 0 { tr!("{} lapisan", topo) } else { t("belum diimpor").into() });
            b(pit.is_some(), t("Pit"), pit.map_or(t("belum dibuat").into(), |v| format!("{} BCM", angka(v, 0))));
            b(bm.is_some(), t("Block model"), bm.unwrap_or(t("belum dimuat (tanpa kadar)").into()));
        });
        let gambar = self.dig.aktif == Some("bts");
        let n = self.bt.bnd.len();
        let mut aksi = 0;
        Self::kartu(ui, |ui| {
            ui.label(tebal(t("Batas fase")));
            ui.label(if n > 0 { tr!("{} titik", n) } else { t("Belum ada batas. Kosong = diambil dari tapak galian pit saat blok dihitung.").into() });
            ui.horizontal_wrapped(|ui| {
                if ui.add_enabled(pit.is_some(), egui::Button::new(t("Dari tapak galian pit"))).clicked() {
                    aksi = 1;
                }
                if ui.selectable_label(gambar, if gambar { t("✓ Selesai menggambar") } else { t("Gambar poligon di 3D") }).clicked() {
                    aksi = 2;
                }
                if ui.add_enabled(n > 0, egui::Button::new(t("Hapus batas"))).clicked() {
                    aksi = 3;
                }
            });
        });
        match aksi {
            1 => self.bt_batas_pit(),
            2 if gambar => self.dig_selesai(),
            2 => self.dig_mulai("bts"),
            3 => self.bt.bnd.clear(),
            _ => {}
        }
    }

    /// langkah 2: ukuran blok tambang & hitung
    pub(super) fn bt_blok(&mut self, ui: &mut egui::Ui) {
        let ada_pit = self.pf.hasil.is_some();
        let basi = self.bt.dari_pit && self.pf.hasil.as_ref().is_some_and(|p| p.vol.tot != self.bt.vol);
        let u = &mut self.bt.a.uk;
        let mut jalan = false;
        Self::kartu(ui, |ui| {
            ui.label(tebal(t("Ukuran blok tambang")));
            egui::Grid::new("ukblk").num_columns(4).spacing([10.0, 4.0]).show(ui, |ui| {
                angka_isi(ui, t("Tinggi bench"), &mut u.bench, 0.5..=50.0, " m");
                angka_isi(ui, t("Azimut strip"), &mut u.az, 0.0..=360.0, "°");
                ui.end_row();
                angka_isi(ui, t("Lebar strip"), &mut u.strip, 1.0..=500.0, " m");
                angka_isi(ui, t("Panjang blok"), &mut u.blok, 1.0..=1000.0, " m");
                ui.end_row();
            });
            ui.checkbox(&mut u.otomatis, t("Kotak hitung otomatis (¼ strip, ¼ bench)"));
            if !u.otomatis {
                ui.horizontal(|ui| {
                    angka_isi(ui, t("Kotak hitung"), &mut u.kotak, 0.5..=100.0, " m");
                    angka_isi(ui, t("Tebal lapis"), &mut u.lapis, 0.1..=50.0, " m");
                });
            }
            if basi {
                ui.colored_label(BURUK, t("Pit berubah sejak blok dihitung: hitung ulang."));
            }
            let b = egui::Button::new(tebal(t("▶ Hitung blok tambang")).color(Color32::WHITE)).fill(pri());
            jalan = ui.add_enabled(ada_pit, b).on_disabled_hover_text(t("Belum ada pit: klik Buat pit dulu.")).clicked();
        });
        if jalan {
            self.bt_hitung();
        }
    }

    /// langkah 3: cara gali, kalender, fleet & unit alat
    pub(super) fn bt_urutan(&mut self, ui: &mut egui::Ui) {
        Self::kartu(ui, |ui| {
            self.jl_cara(ui);
            let jalur = self.jl.aktif;
            let bt = &mut self.bt;
            if !bt.a.manual || jalur {
                return;
            }
            ui.label(RichText::new(t("Klik blok tambang di 3D sesuai urutan gali. Sesudah ▶ Jalankan, klik kolom yang sama = turun 1 bench. Shift + klik = keluarkan.")).small().color(redup()));
            let k = &mut bt.klik;
            ui.horizontal(|ui| {
                ui.label(tr!("{} blok diklik · {} menunggu Jalankan", k.antrean.len(), k.antrean.len() - k.n_antrean));
                if ui.add_enabled(k.antrean.len() > k.n_antrean, egui::Button::new(t("Batal 1"))).clicked() {
                    k.antrean.pop();
                }
                if ui.add_enabled(!k.antrean.is_empty(), egui::Button::new(t("Kosongkan"))).clicked() {
                    k.antrean.clear();
                    k.n_antrean = 0;
                }
            });
            ui.checkbox(&mut bt.a.isi, t("Sisa blok yang belum diklik diisi otomatis"));
        });
        if self.jl.aktif {
            self.jl_panel(ui);
        }
        let bt = &mut self.bt;
        Self::kartu(ui, |ui| {
            ui.label(tebal(t("Kalender kerja")));
            let k = &mut bt.a.kal;
            ui.horizontal_wrapped(|ui| {
                ui.label(t("Periode per"));
                for (v, n) in [("shift", "shift"), ("hari", "hari"), ("minggu", "minggu"), ("bulan", "bulan")] {
                    ui.selectable_value(&mut k.t, v.into(), t(n));
                }
            });
            ui.horizontal(|ui| {
                ui.label(t("Mulai"));
                ui.add(egui::TextEdit::singleline(&mut k.start).desired_width(84.0)).on_hover_text("yyyy-mm-dd");
                ui.label(t("shift / hari"));
                ui.add(egui::DragValue::new(&mut k.sh).range(1..=3));
            });
            ui.horizontal_wrapped(|ui| {
                ui.label(t("Libur"));
                for (i, n) in ["Min", "Sen", "Sel", "Rab", "Kam", "Jum", "Sab"].into_iter().enumerate() {
                    let i = i as u32;
                    let mut on = k.off.contains(&i);
                    if ui.toggle_value(&mut on, t(n)).changed() {
                        k.off.retain(|x| *x != i);
                        if on {
                            k.off.push(i);
                        }
                    }
                }
            });
            ui.horizontal(|ui| {
                ui.label(t("Tanggal libur"));
                ui.add(egui::TextEdit::singleline(&mut k.lib).hint_text("2027-01-01, 2027-03-11").desired_width(220.0));
            });
            if k.mulai().is_none() {
                ui.colored_label(BURUK, t("Tanggal mulai tidak sah (yyyy-mm-dd)."));
            }
        });
        Self::kartu(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(tebal(t("Fleet")));
                ui.toggle_value(&mut bt.unit_buka, t("Pengaturan unit alat"));
            });
            let (mut hapus, nf) = (None, bt.a.fleet.len());
            let kap: Vec<f64> = bt.a.fleet.iter().map(|f| bt.kap(f)).collect();
            for (i, f) in bt.a.fleet.iter_mut().enumerate() {
                ui.horizontal(|ui| {
                    ui.add(egui::TextEdit::singleline(&mut f.nm).desired_width(78.0));
                    let nm = bt.a.unit.iter().find(|u| u.id == f.u).map_or("?", |u| u.nm.as_str());
                    egui::ComboBox::from_id_salt(("flu", i)).width(190.0).selected_text(nm).show_ui(ui, |ui| {
                        for u in &bt.a.unit {
                            ui.selectable_value(&mut f.u, u.id.clone(), &u.nm);
                        }
                    });
                    ui.add(egui::DragValue::new(&mut f.n).range(1..=50).prefix("× "));
                    ui.label(RichText::new(tr!("{} BCM/shift", angka(kap[i], 0))).small());
                    if nf > 1 && ui.small_button("×").clicked() {
                        hapus = Some(i);
                    }
                });
            }
            if let Some(i) = hapus {
                bt.a.fleet.remove(i);
            }
            ui.horizontal(|ui| {
                if ui.button(t("+ Fleet")).clicked() {
                    let (n, u) = (bt.a.fleet.len() + 1, bt.a.unit.first().map_or(String::new(), |u| u.id.clone()));
                    bt.a.fleet.push(FleetU { nm: format!("Fleet A{n}"), u, n: 1 });
                }
                ui.label(RichText::new(tr!("total {} BCM/shift", angka(kap.iter().sum(), 0))).small().color(redup()));
            });
        });
        if bt.unit_buka {
            Self::kartu(ui, |ui| bt_unit(ui, &mut bt.a));
        }
    }
}

/// a53: pustaka unit alat
fn bt_unit(ui: &mut egui::Ui, a: &mut Atur) {
    ui.label(tebal(t("Pengaturan unit alat")));
    ui.label(RichText::new(t("BCM/jam = bucket × fill factor × (3600 / cycle) × efisiensi / (1 + swell). BCM/shift = BCM/jam × jam jadwal × PA × UA.")).small().color(redup()));
    let dipakai: Vec<String> = a.fleet.iter().map(|f| f.u.clone()).collect();
    let mut hapus = None;
    egui::ScrollArea::horizontal().id_salt("unit_sc").show(ui, |ui| {
        egui::Grid::new("unitg").num_columns(13).striped(true).spacing([6.0, 3.0]).show(ui, |ui| {
            for h in [t("Nama"), t("Jenis"), t("Bucket m³"), "FF", t("Cycle dtk"), t("Efisiensi"), t("Swell %"), t("Jam/shift"), "PA %", "UA %", t("BCM/jam (manual)"), "BCM/shift", ""] {
                ui.label(RichText::new(h).small().color(redup()));
            }
            ui.end_row();
            for (i, u) in a.unit.iter_mut().enumerate() {
                ui.add_sized([165.0, 20.0], egui::TextEdit::singleline(&mut u.nm));
                let mut al = u.alat.clone();
                egui::ComboBox::from_id_salt(("unal", i)).width(64.0).selected_text(&al).show_ui(ui, |ui| {
                    for q in bb::ALAT {
                        ui.selectable_value(&mut al, q.0.into(), q.1);
                    }
                });
                if al != u.alat {
                    u.ganti_alat(&al);
                }
                let man = u.alat == "man";
                for (v, r) in [(&mut u.bkt, 0.0..=60.0), (&mut u.ff, 0.0..=1.5), (&mut u.cyc, 0.0..=300.0), (&mut u.eff, 0.0..=1.0), (&mut u.sw, 0.0..=100.0)] {
                    ui.add_enabled(!man, egui::DragValue::new(v).range(r).speed(0.05).max_decimals(2));
                }
                for (v, r) in [(&mut u.sch, 0.0..=24.0), (&mut u.pa, 0.0..=100.0), (&mut u.ua, 0.0..=100.0)] {
                    ui.add(egui::DragValue::new(v).range(r).speed(0.2).max_decimals(1));
                }
                ui.add_enabled(man, egui::DragValue::new(&mut u.prod).range(0.0..=20000.0).speed(1.0));
                ui.label(tebal(angka(u.kapasitas(), 0)));
                if ui.add_enabled(!dipakai.contains(&u.id), egui::Button::new("×").small()).on_disabled_hover_text(t("Unit masih dipakai fleet.")).clicked() {
                    hapus = Some(i);
                }
                ui.end_row();
            }
        });
    });
    if let Some(i) = hapus {
        a.unit.remove(i);
    }
    ui.horizontal(|ui| {
        if ui.button(t("+ Unit")).clicked() {
            let n = (1..).find(|n| !a.unit.iter().any(|u| u.id == format!("u_{n}"))).unwrap_or(1);
            let mut u = Unit::bawaan().swap_remove(3);
            (u.id, u.nm) = (format!("u_{n}"), tr!("Unit {}", n));
            a.unit.push(u);
        }
        if ui.button(t("Kembalikan bawaan")).clicked() {
            let mut b = Unit::bawaan();
            // unit buatan sendiri yang masih dipakai fleet tidak ikut hilang
            b.extend(a.unit.drain(..).filter(|u| dipakai.contains(&u.id) && !bb::ALAT.iter().any(|q| u.id == format!("u_{}", q.0))));
            a.unit = b;
        }
    });
}
