//! Digitasi bentuk awal pit (tahap 8e-3) — padanan Langkah 2 a3_digit + parameter a4 Pit Studio HTML 0.1.39:
//! mode Dasar pit / Puncak pit / Batas topo, RL, garis tengah urat (lebar) atau poligon bebas, digambar dengan klik di 3D
//! (Enter / klik ganda = selesai, Backspace = hapus titik, Esc = batal) → `base` {kind, src, z, mode, extra} di project,
//! lalu *Buat pit*. RL kosong = otomatis seperti digFinish (dasar = topo minimum − 20, puncak = rata-rata topo,
//! batas topo = floor(maks / H)·H setelah dirapatkan 2 m). Alat bantu: snap ke string desain, kunci sudut,
//! sudut minimum, chamfer (`ps_core::digit`). Snap ke string topografi (`topoSnap`) diutamakan.

use super::*;
use serde_json::{Value, json};

#[derive(Default)]
pub struct DigUi {
    /// "line" | "poly" saat sedang menggambar
    pub aktif: Option<&'static str>,
    pub pts: Vec<[f64; 3]>,
    pub hover: Option<[f64; 3]>,
    /// indeks string topografi yang tampil (`topoIdx`), dibuat saat mulai menggambar
    pub topo: Vec<ps_core::digit::IdxTopo>,
}

/// Pengaturan alat bantu digitasi (`DGA` HTML): snap ke string desain, kunci sudut, sudut minimum, chamfer.
pub struct Dga {
    pub sx: bool,
    /// snap ke string topografi (`dgsn`), diutamakan daripada string desain
    pub st: bool,
    pub tol: f64,
    pub lock: bool,
    pub step: f64,
    pub min_on: bool,
    pub min: f64,
    pub ch: bool,
    pub cut: f64,
    /// "Tambah area pit lain" (a3 ADDA): bentuk berikutnya (gambar / impor) masuk `base.extra`
    pub tambah: bool,
    /// "Tambah urat lain" (a3 ADDV): garis urat berikutnya masuk `base.extra` sebagai urat (vein, tanpa jalan sendiri)
    pub urat: bool,
    /// a88: selama digit dasar pit, tampilan disayat mendatar di RL dasar dan titik jatuh tepat di bidang itu
    pub sayat: bool,
}

impl Default for Dga {
    fn default() -> Self {
        Dga { sx: true, st: true, tol: 3.0, lock: false, step: 90.0, min_on: false, min: 120.0, ch: true, cut: 10.0, tambah: false, urat: false, sayat: false }
    }
}

/// Isian parameter project (`prm`, disimpan sebagai teks seperti HTML).
const PRM: [(&str, &str, &str, f64); 14] = [
    ("pH", "Tinggi bench", " m", 1.0),
    ("pA", "Sudut lereng bench", "°", 0.5),
    ("pB", "Lebar berm", " m", 0.5),
    ("pN", "Berm setiap", " bench", 1.0),
    ("pF", "Lebar lantai min.", " m", 0.5),
    ("pFA", "Luas lantai min.", " m²", 10.0),
    ("pO", "Sudut lereng keseluruhan maks", "°", 0.5),
    ("ptf", "Ikuti topografi, jarak tangkap", " m", 0.5),
    ("rW", "Lebar jalan", " m", 0.5),
    ("rG", "Kemiringan jalan", " %", 0.5),
    ("rL", "Landing awal", " m", 1.0),
    ("rR", "Radius putar", " m", 0.5),
    ("vgap", "Gabung dasar urat bila celah <", " m", 1.0),
    ("vw", "Lebar dasar urat", " m", 1.0),
];
/// isian yang di project berada di luar `prm` (`ptf`, `rL`, `rR`), dan nilai bawaan input HTML bila project tidak menyebutkannya
const AKAR: [&str; 3] = ["ptf", "rL", "rR"];
fn bawaan(k: &str) -> Option<f64> {
    match k {
        "ptf" => Some(3.0),
        "rL" | "vgap" => Some(20.0),
        "rR" => Some(12.0),
        "pFA" => Some(300.0),
        _ => None,
    }
}

impl App {
    pub(super) fn prm_f(&self, k: &str) -> Option<f64> {
        let pj = self.pit.as_ref()?;
        let v = if AKAR.contains(&k) { pj.get(k)? } else { pj.get("prm")?.get(k)? };
        v.as_f64().or_else(|| v.as_str().and_then(|s| s.trim().parse().ok()))
    }

    pub(super) fn prm_set(&mut self, k: &str, v: Option<f64>) {
        let Some(pj) = self.pit.as_mut() else { return };
        if !pj["prm"].is_object() {
            pj["prm"] = json!({});
        }
        let isi = if AKAR.contains(&k) { &mut pj[k] } else { &mut pj["prm"][k] };
        *isi = Value::String(v.map_or(String::new(), |x| if x.fract() == 0.0 { format!("{x:.0}") } else { format!("{x}") }));
    }

    pub(super) fn mode_dig(&self) -> String {
        self.pit
            .as_ref()
            .and_then(|p| p["base"]["mode"].as_str().or(p["smode"].as_str()))
            .unwrap_or("bot")
            .to_string()
    }

    /// a88 `dslOk`: RL bidang sayat selama digit garis urat / poligon dasar atau puncak pit; None = tidak berlaku
    pub(super) fn dig_rl_sayat(&self) -> Option<Option<f64>> {
        (matches!(self.dig.aktif, Some("poly" | "line")) && self.mode_dig() != "topo").then(|| self.prm_f("srl").filter(|z| z.is_finite()))
    }

    /// bidang potong 3D: sayat mendatar saat digit (0,5 m di atas RL supaya garis bantu tetap tampil), selain itu "Lihat di 3D"
    pub(super) fn potong_3d(&self) -> [f32; 4] {
        match self.dig_rl_sayat() {
            Some(Some(z)) if self.dga.sayat => [0.0, 0.0, -1.0, (z + 0.5 - self.proyek.pusat()[2]) as f32],
            _ if self.say.potong == [0.0; 4] => self.kk.clip.map_or([0.0; 4], |z| [0.0, 0.0, -1.0, (z + 0.5 - self.proyek.pusat()[2]) as f32]),
            _ => self.say.potong,
        }
    }

    /// keping "Sayat di RL" di kiri atas tampilan 3D, hanya selama digit
    pub(super) fn dig_keping(&mut self, ctx: &egui::Context, rect: egui::Rect) {
        let Some(z) = self.dig_rl_sayat() else { return };
        egui::Area::new(egui::Id::new("dgslw")).fixed_pos(rect.min + Vec2::new(10.0, 52.0)).order(egui::Order::Foreground).show(ctx, |ui| {
            egui::Frame::popup(ui.style()).inner_margin(6.0).show(ui, |ui| {
                let (s, tip) = match z {
                    None => (t("Sayat di RL (isi RL dulu)").to_string(), t("Isi RL dasar / RL crest di panel dulu, baru tampilan bisa disayat mendatar di elevasi itu.")),
                    Some(z) => (tr!("Sayat di RL {}", ps_core::js::to_fixed(z, 2).trim_end_matches('0').trim_end_matches('.')), t("Potong tampilan mendatar di RL ini: semua yang di atasnya disembunyikan dan titik digit jatuh tepat di bidang RL.")),
                };
                ui.add_enabled(z.is_some(), egui::Checkbox::new(&mut self.dga.sayat, s)).on_hover_text(tip).on_disabled_hover_text(tip);
            });
        });
    }

    /// Titik di bawah kursor: permukaan (mesh) atau bidang RL isian.
    pub(super) fn dig_titik(&self, a: Vec3, arah: Vec3, hit: Option<f32>) -> Option<[f64; 3]> {
        let o = self.proyek.pusat();
        // sayat aktif: permukaan di atas bidang tidak terlihat, titik tepat di bidang RL
        let hit = hit.filter(|_| !(self.dga.sayat && matches!(self.dig_rl_sayat(), Some(Some(_)))));
        let jt = match (self.prm_f("srl"), hit) {
            (_, Some(h)) => Some(h),
            (Some(z), None) => {
                let zl = (z - o[2]) as f32;
                (arah.z.abs() > 1e-6).then(|| (zl - a.z) / arah.z).filter(|&v| v > 0.0)
            }
            _ => (arah.z.abs() > 1e-6).then(|| -a.z / arah.z).filter(|&v| v > 0.0),
        }?;
        let q = a + arah * jt;
        Some([q.x as f64 + o[0], q.y as f64 + o[1], q.z as f64 + o[2]])
    }

    /// `digPoint`: snap ke segmen string desain → kunci sudut (Shift membalik) → sudut minimum.
    pub(super) fn dga_terapkan(&self, mut p: [f64; 3], shift: bool) -> [f64; 3] {
        let d = &self.dga;
        let topo = self.lap_bm.topo.as_ref().map(|s| &s.raster);
        let tz = |e: f64, n: f64| topo.map_or(f64::NAN, |r| r.z(e, n));
        let kena = if d.st { ps_core::digit::topo_snap(&self.dig.topo, p[0], p[1], d.tol) } else { None };
        if let Some(q) = kena {
            p = [q.0, q.1, p[2]];
        } else if d.sx
            && let Some(h) = self.pf.hasil.as_ref()
        {
            let segs: Vec<[f64; 4]> = h.hasil.s.iter().flat_map(|q| q.pts.windows(2).map(|w| [w[0][0], w[0][1], w[1][0], w[1][1]])).collect();
            if let Some(q) = ps_core::digit::dga_snap(&segs, p[0], p[1], d.tol) {
                p = [q[0], q[1], p[2]];
            }
        }
        let pts = &self.dig.pts;
        if d.lock != shift {
            p = ps_core::digit::dga_lock(pts, p, d.step, &tz);
        }
        if d.min_on {
            p = ps_core::digit::dga_min(pts, p, d.min, &tz);
        }
        p
    }

    pub(super) fn dig_klik(&mut self, p: [f64; 3], ganda: bool, shift: bool) {
        if ganda {
            self.dig_selesai();
        } else {
            let q = self.dga_terapkan(p, shift);
            self.dig.pts.push(q);
            // titik sambung jalan (front bulanan) cukup satu klik
            if self.dig.aktif == Some("frs") || self.dig.aktif == Some("pds") || (matches!(self.dig.aktif, Some("pda" | "pdj" | "pdx")) && self.dig.pts.len() == 2) {
                self.dig_selesai();
            }
        }
    }

    pub(super) fn idx_topo(&self) -> Vec<ps_core::digit::IdxTopo> {
        let Some(pj) = self.pit_kini() else { return Vec::new() };
        ps_core::proyek_pit::isi(&pj).topo.iter().filter(|t| t.tampil).map(|t| ps_core::digit::IdxTopo::baru(&t.l)).collect()
    }

    pub(super) fn dig_mulai(&mut self, kind: &'static str) {
        if kind == "bts" || kind == "jlr" || kind == "hrl" || kind == "zona" || kind == "lnk" || kind == "ter" || kind == "trim" || kind == "man" || kind == "glb" || kind == "psw" || kind == "gtz" || kind.starts_with("fr") || kind.starts_with("pd") {
            self.dig = DigUi { aktif: Some(kind), topo: self.idx_topo(), ..Default::default() };
            self.pesan = t("Klik di 3D untuk titik. Enter / klik ganda = selesai · Backspace = hapus titik · Esc = batal.").into();
            return;
        }
        if self.pit.is_none() {
            self.pit = Some(ps_core::proyek_pit::susun(None, t("Pit baru"), &[], None));
        }
        // topografi project baru dibangun saat pertama dibutuhkan
        self.lapbm_permukaan();
        if self.lap_bm.topo.is_none() && self.prm_f("srl").is_none() {
            self.pesan = t("Impor topografi dulu atau isi RL.").into();
            return;
        }
        self.dig = DigUi { aktif: Some(kind), topo: self.idx_topo(), ..Default::default() };
        self.say.pilih = 0;
        self.ct.pilih = false;
        self.pesan = t("Klik di 3D untuk titik. Enter / klik ganda = selesai · Backspace = hapus titik · Esc = batal.").into();
    }

    pub(super) fn dig_batal(&mut self) {
        self.dig = DigUi::default();
    }

    /// `digFinish` + `baseSet` (area utama).
    pub(super) fn dig_selesai(&mut self) {
        let Some(k) = self.dig.aktif else { return };
        let pts = self.dig.pts.clone();
        if k == "line" && pts.len() < 2 {
            self.pesan = t("Garis urat minimal 2 titik.").into();
            return;
        }
        if k.starts_with("fr") {
            self.fr_dig(k, &pts);
            return;
        }
        if k.starts_with("pd") {
            self.pd_dig(k, &pts);
            return;
        }
        if k == "lnk" {
            let (Some(a), Some(b)) = (pts.first(), pts.last()) else { return };
            self.lnk_garis([a[0], a[1]], [b[0], b[1]]);
            return;
        }
        if k == "ter" {
            if pts.len() < 2 {
                self.pesan = t("Sumbu perlu ≥ 2 titik.").into();
                return;
            }
            self.pesan = tr!("Sumbu jalan tengah: {} titik.", pts.len());
            self.ter.line = Some(pts.iter().map(|p| [p[0], p[1]]).collect());
            self.dig = DigUi::default();
            return;
        }
        if k == "man" {
            if pts.len() < 3 {
                self.pesan = t("Poligon minimal 3 titik.").into();
                return;
            }
            self.pesan = tr!("Batas trim: {} titik.", pts.len());
            self.man.poligon = Some(pts.iter().map(|p| [p[0], p[1]]).collect());
            self.dig = DigUi::default();
            return;
        }
        if k == "psw" {
            if pts.len() < 3 {
                self.pesan = t("Poligon minimal 3 titik.").into();
                return;
            }
            self.dig = DigUi::default();
            self.psh_tambah_wilayah(&pts.iter().map(|p| [p[0], p[1]]).collect::<Vec<_>>());
            return;
        }
        if k == "glb" {
            if pts.len() < 3 {
                self.pesan = t("Poligon minimal 3 titik.").into();
                return;
            }
            self.dig = DigUi::default();
            self.kk_batas(t("poligon").into(), pts.iter().map(|p| [p[0], p[1]]).collect(), None);
            return;
        }
        if k == "trim" {
            if pts.len() < 3 {
                self.pesan = t("Poligon minimal 3 titik.").into();
                return;
            }
            self.pesan = tr!("Batas trim: {} titik.", pts.len());
            self.trim.ring = Some(pts.iter().map(|p| [p[0], p[1]]).collect());
            self.dig = DigUi::default();
            return;
        }
        if k == "gtz" {
            self.zn_dig(&pts);
            return;
        }
        if k == "jlr" {
            self.jl_dig(&pts);
            return;
        }
        if k == "hrl" {
            self.jl_angkut(&pts);
            return;
        }
        if k == "bts" {
            self.bt_dig(&pts);
            return;
        }
        if k == "zona" {
            if pts.len() < 3 {
                self.pesan = t("Poligon minimal 3 titik.").into();
                return;
            }
            self.pesan = tr!("Zona siap ({} titik).", pts.len());
            self.pf.zona = Some(pts);
            self.dig = DigUi::default();
            return;
        }
        if k == "poly" && pts.len() < 3 {
            self.pesan = t("Poligon minimal 3 titik.").into();
            return;
        }
        let mut pts = pts;
        if k == "poly" && self.dga.min_on && self.dga.min > 0.0 && self.dga.ch {
            let topo = self.lap_bm.topo.as_ref().map(|s| &s.raster);
            let tz = |e: f64, n: f64| topo.map_or(f64::NAN, |r| r.z(e, n));
            pts = ps_core::digit::chamfer_pts(&pts, self.dga.min, self.dga.cut, true, &tz);
        }
        let mode = self.mode_dig();
        let topo = self.lap_bm.topo.as_ref().map(|s| &s.raster);
        let tz = |e: f64, n: f64| topo.map_or(f64::NAN, |r| r.z(e, n));
        let mut z = self.prm_f("srl");
        let src: Vec<[f64; 2]>;
        if mode == "topo" {
            // dirapatkan 2 m lalu ditempel ke permukaan
            let mut s3: Vec<[f64; 3]> = ps_core::permukaan_pit::densify(&pts, 2.0).into_iter().map(|p| [p[0], p[1], tz(p[0], p[1])]).collect();
            if s3.len() > 2 {
                let (a, b) = (s3[0], s3[s3.len() - 1]);
                if ps_core::tin::js_hypot(a[0] - b[0], a[1] - b[1]) < 0.01 {
                    s3.pop();
                }
            }
            if z.is_none() {
                let h = self.prm_f("pH").unwrap_or(10.0);
                let zm = s3.iter().map(|p| p[2]).filter(|v| v.is_finite()).fold(f64::MIN, f64::max);
                z = (zm > f64::MIN).then(|| (zm / h).floor() * h);
            }
            src = s3.iter().map(|p| [p[0], p[1]]).collect();
        } else {
            if z.is_none() {
                let zs: Vec<f64> = pts.iter().map(|p| p[2]).collect();
                let v = if mode == "bot" { zs.iter().cloned().fold(f64::MAX, f64::min) - 20.0 } else { zs.iter().sum::<f64>() / zs.len() as f64 };
                z = Some((v + 0.5).floor());
            }
            src = pts.iter().map(|p| [p[0], p[1]]).collect();
        }
        let z = z.unwrap_or(0.0);
        let ex = (self.dga.tambah || (self.dga.urat && k == "line")) && self.pit.as_ref().is_some_and(|p| p["base"].is_object());
        if !ex {
            self.prm_set("srl", Some(z));
        }
        self.pasang_base(k, &src, z, &mode);
        self.dig = DigUi::default();
        self.pf.hasil = None;
        self.pilih = Pilih::PitFinal;
        self.kotor = true;
        self.pesan = if ex { tr!("Area tambahan siap ({} titik). Tekan Buat pit.", src.len()) } else { tr!("Bentuk awal siap ({} titik, RL {}). Tekan Buat pit.", src.len(), angka(z, 1)) };
    }

    /// `baseSet` (a3): area baru menjadi BASE, atau — bila "Tambah area pit lain" aktif dan BASE ada — masuk `BASE.extra`
    /// sebagai `{kind, src}` (RL lantai = RL dasar, bisa diubah di daftar area). → true bila jadi area tambahan.
    pub(super) fn pasang_base(&mut self, k: &str, src: &[[f64; 2]], z: f64, mode: &str) -> bool {
        let tambah = std::mem::take(&mut self.dga.tambah);
        let urat = std::mem::take(&mut self.dga.urat);
        let vw = self.prm_f("vw").filter(|v| *v > 0.0).unwrap_or(10.0);
        let Some(pj) = self.pit.as_mut() else { return false };
        if urat && k == "line" && pj["base"].is_object() {
            if !pj["base"]["extra"].is_array() {
                pj["base"]["extra"] = json!([]);
            }
            if let Some(a) = pj["base"]["extra"].as_array_mut() {
                a.push(json!({"kind": k, "src": src, "vein": true, "noRamp": true, "w": vw}));
            }
            return true;
        }
        if tambah && pj["base"].is_object() {
            if !pj["base"]["extra"].is_array() {
                pj["base"]["extra"] = json!([]);
            }
            if let Some(a) = pj["base"]["extra"].as_array_mut() {
                a.push(json!({"kind": k, "src": src}));
            }
            return true;
        }
        pj["base"] = json!({"kind": k, "src": src, "z": z, "mode": mode, "extra": []});
        // pembalikan arah dari Rancang Otomatis milik bentuk awal yang lama
        if let Some(o) = pj.as_object_mut() {
            o.remove("rFlip");
        }
        false
    }

    /// Daftar area (a3 plinfo) bila ada area tambahan: jenis, jumlah titik, RL lantai area tambahan (kosong = RL dasar), hapus.
    fn daftar_area(&mut self, ui: &mut egui::Ui) {
        let Some(pj) = self.pit.as_ref() else { return };
        let ex: Vec<Value> = pj["base"]["extra"].as_array().cloned().unwrap_or_default();
        if ex.is_empty() {
            if pj["base"]["src"].as_array().is_some_and(|a| a.len() > 1) {
                self.bed_tombol(ui, 0, t("✎ Ubah bentuk area"));
            }
            return;
        }
        let z0 = pj["base"]["z"].as_f64().unwrap_or(f64::NAN);
        let mut semua = vec![pj["base"].clone()];
        semua.extend(ex);
        let (mut hapus, mut rl): (Option<usize>, Option<(usize, Option<f64>)>) = (None, None);
        let mut atas: Option<(usize, &str, Option<f64>)> = None;
        let mut jalan: Option<(usize, bool)> = None;
        let ron = pj["rOn"].as_bool().unwrap_or(true);
        let dasar = pj["base"]["mode"].as_str().or(pj["smode"].as_str()).unwrap_or("bot") == "bot";
        egui::Grid::new("dig_area").num_columns(8).spacing([8.0, 2.0]).show(ui, |ui| {
            for (i, a) in semua.iter().enumerate() {
                let urat = a["kind"].as_str() == Some("line");
                let n = a["src"].as_array().map_or(0, |v| v.len());
                ui.label(format!("{} {} · {} {}", if urat { t("Urat") } else { t("Area") }, i + 1, n, t("titik")));
                if i == 0 {
                    ui.label(RichText::new(tr!("RL {}", angka(z0, 1))).color(redup()));
                } else {
                    let v = a["z"].as_f64();
                    let mut on = v.is_some();
                    let mut z = v.unwrap_or(z0);
                    ui.horizontal(|ui| {
                        if ui.checkbox(&mut on, "").on_hover_text(t("RL lantai area ini (kosong = RL dasar)")).changed() {
                            rl = Some((i, on.then_some(z)));
                        }
                        if on && ui.add(egui::DragValue::new(&mut z).speed(1.0).prefix("RL ")).changed() {
                            rl = Some((i, Some(z)));
                        }
                    });
                }
                // a80: "atas" hanya untuk Dasar pit, "bawah" untuk Puncak pit / Batas topo, kecuali sudah berisi nilai
                for (k, tanda, sesuai, tip) in [
                    ("zTop", "≤ RL ", dasar, "RL atas area ini: di atasnya dianggap sudah tergali (tahap sebelumnya)"),
                    ("zBot", "≥ RL ", !dasar, "RL bawah area ini (kosong = ikut RL bawah galian)"),
                ] {
                    let v = a[k].as_f64();
                    if !sesuai && v.is_none() {
                        ui.label("");
                        continue;
                    }
                    let mut on = v.is_some();
                    let mut z = v.unwrap_or(z0 + 50.0);
                    ui.horizontal(|ui| {
                        if ui.checkbox(&mut on, "").on_hover_text(t(tip)).changed() {
                            atas = Some((i, k, on.then_some(z)));
                        }
                        if on && ui.add(egui::DragValue::new(&mut z).speed(1.0).prefix(tanda)).changed() {
                            atas = Some((i, k, Some(z)));
                        }
                    });
                }
                if ron {
                    // a3: noRamp per area — area tanpa jalan sendiri dilayani jalan area lain setelah pit menyatu
                    let mut j = !a["noRamp"].as_bool().unwrap_or(false);
                    if ui.checkbox(&mut j, t("jalan")).on_hover_text(t("Area ini punya jalan sendiri (A, B, C …). Tanpa centang: dilayani jalan area lain setelah pit menyatu.")).changed() {
                        jalan = Some((i, j));
                    }
                }
                self.bed_tombol(ui, i, "✎");
                if ui.small_button("✕").on_hover_text(t("Hapus area")).clicked() {
                    hapus = Some(i);
                }
                ui.end_row();
            }
        });
        if hapus.is_some() {
            self.bed = Default::default();
        }
        let Some(pj) = self.pit.as_mut() else { return };
        if let Some((i, z)) = rl
            && let Some(a) = pj["base"]["extra"].get_mut(i - 1).and_then(Value::as_object_mut)
        {
            match z {
                Some(z) => a.insert("z".into(), json!(z)),
                None => a.remove("z"),
            };
            self.pf.hasil = None;
        }
        if let Some((i, j)) = jalan {
            let a = if i == 0 { pj["base"].as_object_mut() } else { pj["base"]["extra"].get_mut(i - 1).and_then(Value::as_object_mut) };
            if let Some(a) = a {
                if j {
                    a.remove("noRamp");
                } else {
                    a.insert("noRamp".into(), json!(true));
                }
            }
            self.pf.hasil = None;
        }
        if let Some((i, k, z)) = atas {
            let a = if i == 0 { pj["base"].as_object_mut() } else { pj["base"]["extra"].get_mut(i - 1).and_then(Value::as_object_mut) };
            if let Some(a) = a {
                match z {
                    Some(z) => a.insert(k.into(), json!(z)),
                    None => a.remove(k),
                };
            }
            self.pf.hasil = None;
        }
        if let Some(i) = hapus {
            // a3: hapus area 1 → area tambahan pertama naik menjadi BASE (kind, src, rs)
            if i == 0 {
                let mut ex = pj["base"]["extra"].as_array().cloned().unwrap_or_default();
                let n = ex.remove(0);
                for k in ["kind", "src", "rs", "src3", "lockEntry"] {
                    match n.get(k) {
                        Some(v) => pj["base"][k] = v.clone(),
                        None => {
                            if let Some(o) = pj["base"].as_object_mut() {
                                o.remove(k);
                            }
                        }
                    }
                }
                pj["base"]["extra"] = Value::Array(ex);
            } else if let Some(a) = pj["base"]["extra"].as_array_mut() {
                a.remove(i - 1);
            }
            self.pf.hasil = None;
            self.kotor = true;
        }
    }

    /// Impor bentuk awal dari berkas .str / .dxf (`#plf` HTML): string terbesar → poligon / garis urat; RL = isian RL,
    /// bila kosong RL rata-rata string dibulatkan.
    pub(super) fn impor_batas(&mut self, p: &std::path::Path) {
        let nama = p.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        let r = std::fs::read(p).map_err(|e| e.to_string()).and_then(|b| ps_core::berkas::baca_garis(&b, &nama));
        let (l, bad) = match r {
            Ok(v) => v,
            Err(e) => {
                self.pesan = format!("⚠ {nama}: {e}");
                return;
            }
        };
        let Some((k, src, zm)) = ps_core::digit::pilih_batas(&l) else {
            self.pesan = format!("⚠ {nama}: {}", t("tidak ada string yang bisa dipakai"));
            return;
        };
        if self.pit.is_none() {
            self.pit = Some(ps_core::proyek_pit::susun(None, t("Pit baru"), &[], None));
        }
        let z = self.prm_f("srl").unwrap_or_else(|| zm.round());
        self.prm_set("srl", Some(z));
        let mode = self.mode_dig();
        let n = src.len();
        let ex = self.pasang_base(k, &src, z, &mode);
        self.dig = DigUi::default();
        self.pf.hasil = None;
        self.pilih = Pilih::PitFinal;
        self.kotor = true;
        self.pesan = if ex { tr!("Area tambahan diimpor dari {} ({} titik). Tekan Buat pit.", nama, n) } else { tr!("Bentuk awal diimpor dari {} ({} titik, RL {}). Tekan Buat pit.", nama, n, angka(z, 1)) };
        if bad > 0 {
            self.pesan += &tr!(" · {} titik berkoordinat tidak wajar dilewati", bad);
        }
    }

    /// Tombol keyboard saat menggambar.
    pub(super) fn dig_kunci(&mut self, ctx: &egui::Context) {
        if self.dig.aktif.is_none() {
            return;
        }
        let (enter, bs, esc) = ctx.input(|i| (i.key_pressed(egui::Key::Enter), i.key_pressed(egui::Key::Backspace), i.key_pressed(egui::Key::Escape)));
        if esc {
            self.dig_batal();
        } else if enter {
            self.dig_selesai();
        } else if bs && !ctx.egui_wants_keyboard_input() {
            self.dig.pts.pop();
        }
    }

    /// Garis / titik yang sedang digambar dan bentuk awal tersimpan (di RL acuan).
    pub(super) fn dig_overlay_3d(&self, ui: &egui::Ui, rect: egui::Rect, vp: Mat4) {
        let o = self.proyek.pusat();
        let ke = |e: f64, n: f64, z: f64| -> Option<egui::Pos2> {
            let c = vp * Vec4::new((e - o[0]) as f32, (n - o[1]) as f32, (z - o[2]) as f32, 1.0);
            if c.w <= 1e-6 {
                return None;
            }
            Some(egui::pos2(rect.left() + (c.x / c.w + 1.0) / 2.0 * rect.width(), rect.top() + (1.0 - c.y / c.w) / 2.0 * rect.height()))
        };
        let p = ui.painter().with_clip_rect(rect);
        let zr = self.prm_f("srl");
        self.label_rl_overlay(&p, &ke);
        self.fr_overlay(&p, &ke);
        self.pd_overlay(&p, &ke);
        self.bt_overlay(&p, &ke);
        self.jl_overlay(&p, &ke);
        self.zn_overlay(&p, &ke);
        self.bed_overlay(&p, &ke);
        if let Some(k) = self.dig.aktif {
            let zr = if k == "bts" || k == "jlr" || k == "hrl" || k == "zona" || k == "lnk" || k == "ter" || k == "trim" || k == "man" || k == "glb" || k == "psw" || k == "gtz" || k.starts_with("fr") || k.starts_with("pd") { None } else { zr };
            let mut q: Vec<[f64; 3]> = self.dig.pts.clone();
            if let Some(h) = self.dig.hover {
                q.push(h);
            }
            let s: Vec<egui::Pos2> = q.iter().filter_map(|v| ke(v[0], v[1], zr.unwrap_or(v[2]) + 0.3)).collect();
            if s.len() > 1 {
                let st = Stroke::new(2.0, Color32::from_rgb(0xe8, 0x59, 0x0c));
                let tutup = (k == "poly" || k == "bts" || k == "zona" || k == "trim" || k == "man" || k == "glb" || k == "psw" || k == "gtz" || k == "frp" || k == "pdz") && s.len() > 2;
                p.extend(ruas_garis(&s, tutup, st));
            }
            for v in &self.dig.pts {
                if let Some(c) = ke(v[0], v[1], zr.unwrap_or(v[2]) + 0.3) {
                    p.circle(c, 4.5, Color32::from_rgb(0xff, 0xd4, 0x3b), Stroke::new(1.0, tx()));
                }
            }
            return;
        }
        if let Some([a, b]) = self.lnk.garis {
            let z = if self.lnk.z0.is_finite() { self.lnk.z0 } else { 0.0 };
            let s: Vec<egui::Pos2> = self.lnk.profil(self.prm_f("rG")).iter().filter_map(|&(t, dz)| ke(a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, z + dz + 0.3)).collect();
            if s.len() > 1 {
                p.add(egui::Shape::line(s, Stroke::new(2.5, Color32::from_rgb(0x0b, 0x72, 0x85))));
            }
        }
        if let Some(l) = &self.ter.line {
            let tz = |e: f64, n: f64| self.lap_bm.topo.as_ref().map_or(f64::NAN, |r| r.raster.z(e, n));
            let s: Vec<egui::Pos2> = ps_core::permukaan_pit::densify(&l.iter().map(|p| [p[0], p[1], 0.0]).collect::<Vec<_>>(), 3.0)
                .iter()
                .filter_map(|p| {
                    let z = tz(p[0], p[1]);
                    ke(p[0], p[1], if z.is_finite() { z + 2.0 } else { zr.unwrap_or(0.0) })
                })
                .collect();
            if s.len() > 1 {
                p.add(egui::Shape::line(s, Stroke::new(2.0, Color32::from_rgb(0xe8, 0x59, 0x0c))));
            }
        }
        if let Some(z) = &self.pf.zona {
            let s: Vec<egui::Pos2> = z.iter().filter_map(|v| ke(v[0], v[1], v[2] + 0.3)).collect();
            if s.len() > 2 {
                p.add(egui::Shape::closed_line(s, Stroke::new(2.0, Color32::from_rgb(0x7b, 0x2f, 0xbf))));
            }
        }
        self.jalan_panah(&p, &ke);
        // bentuk awal tersimpan (bila pit belum dibuat)
        if self.pf.hasil.is_some() {
            return;
        }
        let Some(b) = self.pit.as_ref().map(|p| &p["base"]).filter(|b| b.is_object()) else { return };
        let z = b["z"].as_f64().unwrap_or(0.0);
        let src: Vec<egui::Pos2> =
            b["src"].as_array().into_iter().flatten().filter_map(|q| ke(q[0].as_f64()?, q[1].as_f64()?, z)).collect();
        if src.len() > 1 {
            let st = Stroke::new(2.0, Color32::from_rgb(0xc9, 0x2a, 0x2a));
            if b["kind"] == "poly" {
                p.add(egui::Shape::closed_line(src, st));
            } else {
                p.add(egui::Shape::line(src, st));
            }
        }
    }

    /// Panel Properti → Pit final: bentuk awal + parameter.
    pub(super) fn properti_bentuk_awal(&mut self, ui: &mut egui::Ui) {
        let buka = self.pf.buka_bagian.take_if(|b| *b == "awal").is_some();
        egui::CollapsingHeader::new(t("Bentuk awal & parameter")).default_open(self.pf.hasil.is_none()).open(buka.then_some(true)).show(ui, |ui| {
            let mode = self.mode_dig();
            let mut m2 = mode.clone();
            ui.horizontal(|ui| {
                for (v, nm) in [("bot", "Dasar pit"), ("top", "Puncak pit"), ("topo", "Batas topo")] {
                    ui.selectable_value(&mut m2, v.to_string(), t(nm));
                }
            });
            if m2 != mode {
                if let Some(pj) = self.pit.as_mut() {
                    pj["smode"] = Value::String(m2.clone());
                    if pj["base"].is_object() {
                        pj["base"]["mode"] = Value::String(m2.clone());
                    }
                }
                self.pf.hasil = None;
                self.kotor = true;
            }
            let lab = match m2.as_str() {
                "bot" => t("RL dasar"),
                "top" => t("RL crest atas"),
                _ => t("RL acuan bench"),
            };
            egui::Grid::new("dig_prm").num_columns(2).spacing([8.0, 3.0]).show(ui, |ui| {
                // a80: isian yang tidak relevan dengan mode disembunyikan, kecuali sudah berisi nilai
                let mut rl_on = self.prm_f("srl").is_some();
                let mut rl = self.prm_f("srl").unwrap_or(0.0);
                ui.label(RichText::new(lab).color(redup())).on_hover_text(t("Kosong = otomatis dari topografi saat digitasi selesai"));
                ui.horizontal(|ui| {
                    let c1 = ui.checkbox(&mut rl_on, "").changed();
                    let c2 = ui.add_enabled(rl_on, egui::DragValue::new(&mut rl).speed(1.0).suffix(" m")).changed();
                    if c1 || c2 {
                        self.prm_set("srl", rl_on.then_some(rl));
                        if let Some(pj) = self.pit.as_mut()
                            && rl_on
                            && pj["base"].is_object()
                        {
                            pj["base"]["z"] = json!(rl);
                        }
                        self.pf.hasil = None;
                        self.kotor = true;
                    }
                });
                ui.end_row();
                for (k, nm, sesuai, tip) in [
                    ("pZmax", "RL atas galian", m2 == "bot", "Kosong = sampai topografi. Galian di atas RL ini dianggap sudah tergali."),
                    ("pZmin", "RL bawah galian", m2 != "bot", "Bench dibangun turun sampai RL ini (kosong = lantai minimum)."),
                ] {
                    let ada = self.prm_f(k);
                    if !sesuai && ada.is_none() {
                        continue;
                    }
                    let (mut on, mut v) = (ada.is_some(), ada.or(self.prm_f("srl")).unwrap_or(0.0));
                    ui.label(RichText::new(t(nm)).color(redup())).on_hover_text(t(tip));
                    ui.horizontal(|ui| {
                        let c1 = ui.checkbox(&mut on, "").changed();
                        if c1 | ui.add_enabled(on, egui::DragValue::new(&mut v).speed(1.0).suffix(" m")).changed() {
                            self.prm_set(k, on.then_some(v));
                        }
                    });
                    ui.end_row();
                }
                let ron = self.pit.as_ref().and_then(|p| p["rOn"].as_bool()).unwrap_or(true);
                let urat = self.pit.as_ref().map_or(0, |p| {
                    let b = &p["base"];
                    b["extra"].as_array().into_iter().flatten().chain([b]).filter(|a| a["kind"] == "line").count()
                });
                for (k, nm, suf, sp) in PRM {
                    if (k.starts_with('r') && !ron) || (k == "vgap" && urat < 2) {
                        continue;
                    }
                    let Some(mut v) = self.prm_f(k).or_else(|| bawaan(k)) else { continue };
                    ui.label(RichText::new(t(nm)).color(redup()));
                    if ui.add(egui::DragValue::new(&mut v).speed(sp).suffix(suf)).changed() {
                        self.prm_set(k, Some(v));
                    }
                    ui.end_row();
                }
                let mut ron = ron;
                ui.label(RichText::new(t("Jalan (ramp)")).color(redup()));
                if ui.checkbox(&mut ron, "").changed()
                    && let Some(pj) = self.pit.as_mut()
                {
                    pj["rOn"] = Value::Bool(ron);
                }
                ui.end_row();
            });
            self.isian_rapi(ui);
            ui.horizontal_wrapped(|ui| {
                let on = self.dig.aktif;
                if m2 != "topo" {
                    let lb = if on == Some("line") { format!("✓ {}", t("Selesai")) } else { t("Gambar garis urat").to_string() };
                    if ui.selectable_label(on == Some("line"), lb).on_hover_text(t("Garis tengah urat sepanjang strike; lebar = Lebar dasar urat")).clicked() {
                        if on == Some("line") { self.dig_selesai() } else { self.dig_mulai("line") }
                    }
                }
                let lb = if on == Some("poly") { format!("✓ {}", t("Selesai")) } else { t("Gambar poligon").to_string() };
                if ui.selectable_label(on == Some("poly"), lb).clicked() {
                    if on == Some("poly") { self.dig_selesai() } else { self.dig_mulai("poly") }
                }
                if on.is_some() && ui.button(t("Batal")).clicked() {
                    self.dig_batal();
                }
                if on.is_none() && self.pit.as_ref().is_some_and(|p| p["base"].is_object()) && m2 != "topo" {
                    // mode Batas topo: pit hanya mengikuti BASE.src (area tambahan tidak menambah galian, sama dengan HTML)
                    let lb = if self.dga.tambah { t("✚ Area berikutnya: gambar / impor sekarang…") } else { t("✚ Tambah area pit lain") };
                    if ui.selectable_label(self.dga.tambah, lb).on_hover_text(t("Bentuk berikutnya (gambar poligon / garis urat / impor) menjadi area pit tambahan; pit-pit bergabung saat bench naik")).clicked() {
                        self.dga.tambah = !self.dga.tambah;
                        self.dga.urat = false;
                    }
                    if ui.selectable_label(self.dga.urat, t("✚ Tambah urat lain")).on_hover_text(t("Gambar garis urat berikutnya di pit yang sama (urat paralel / bercabang). Dasar urat yang berdekatan (< 20 m) digabung otomatis.")).clicked() {
                        self.dga.urat = !self.dga.urat;
                        self.dga.tambah = false;
                        if self.dga.urat {
                            self.dig_mulai("line");
                        }
                    }
                }
                if on.is_none()
                    && ui.button(format!("⇧ {}", t("Impor batas (.str / .dxf)…"))).on_hover_text(t("String tertutup terbesar = poligon, selain itu string terpanjang = garis urat")).clicked()
                    && let Some(p) = rfd::FileDialog::new().add_filter("Surpac / DXF", &["str", "dxf", "txt"]).pick_file()
                {
                    self.impor_batas(&p);
                }
            });
            self.daftar_area(ui);
            self.panel_jalan_area(ui);
            egui::CollapsingHeader::new(t("Alat bantu digitasi")).show(ui, |ui| {
                let d = &mut self.dga;
                ui.horizontal(|ui| {
                    ui.checkbox(&mut d.st, t("Snap ke string topografi"));
                    ui.checkbox(&mut d.sx, t("Snap ke string desain"));
                    ui.add(egui::DragValue::new(&mut d.tol).range(0.5..=50.0).speed(0.5).suffix(" m"));
                });
                ui.horizontal(|ui| {
                    ui.checkbox(&mut d.lock, t("Kunci sudut (Shift membalik)"));
                    ui.add(egui::DragValue::new(&mut d.step).range(1.0..=180.0).speed(1.0).suffix("°"));
                });
                ui.horizontal(|ui| {
                    ui.checkbox(&mut d.min_on, t("Sudut minimum"));
                    ui.add_enabled(d.min_on, egui::DragValue::new(&mut d.min).range(1.0..=179.0).speed(1.0).suffix("°"));
                });
                ui.horizontal(|ui| {
                    ui.add_enabled(d.min_on, egui::Checkbox::new(&mut d.ch, t("Chamfer sudut lancip")));
                    ui.add_enabled(d.min_on && d.ch, egui::DragValue::new(&mut d.cut).range(1.0..=100.0).speed(0.5).suffix(" m"));
                });
            });
            if self.dig.aktif.is_some() {
                ui.small(RichText::new(tr!("{} titik · Enter = selesai · Backspace = hapus titik · Esc = batal", self.dig.pts.len())).color(redup()));
            }
        });
    }
}

/// Garis yang sedang digambar, ruas demi ruas. `Shape::closed_line` membuat sambungan runcing sepanjang layar (layar tertutup
/// oranye) saat kursor berbalik di atas ruas terakhir.
fn ruas_garis(s: &[egui::Pos2], tutup: bool, st: Stroke) -> Vec<egui::Shape> {
    let n = if tutup { s.len() } else { s.len().saturating_sub(1) };
    (0..n).map(|i| egui::Shape::line_segment([s[i], s[(i + 1) % s.len()]], st)).collect()
}

#[cfg(test)]
mod uji_ruas_garis {
    use super::*;

    /// kursor berada di dekat titik terakhir / berbalik di atas ruasnya: garis tidak keluar dari kotak titiknya
    #[test]
    fn garis_digitasi_tidak_melebar() {
        let q = |x: f32, y: f32| egui::pos2(x, y);
        for h in [q(700.0, 420.0), q(700.01, 420.0), q(699.0, 419.6), q(560.0, 361.0), q(400.2, 300.1)] {
            let s = [q(400.0, 300.0), q(550.0, 360.0), q(700.0, 420.0), h];
            for bentuk in ruas_garis(&s, true, Stroke::new(2.0, Color32::RED)) {
                let mut m = egui::epaint::Mesh::default();
                egui::epaint::Tessellator::new(1.0, Default::default(), [1, 1], vec![]).tessellate_shape(bentuk, &mut m);
                for v in &m.vertices {
                    assert!(egui::Rect::from_two_pos(s[0], s[2]).expand(6.0).contains(v.pos), "kursor {h:?}: {:?}", v.pos);
                }
            }
        }
    }
}
