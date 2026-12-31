//! Data bor → **Filter lubang** (panel Filter HTML: `flkp`, `flid`, `flbe`, `flr0/1`, `flore`, `gfe`, `fltp`, `kpbaru`)
//! dan **Kampanye pemboran** (`kpl`, `kpadd`, `kpatur`, `kpmrg`, ✎ / ❄ / ✕, warna kepala collar `kpcm`).
//! Logika filter ada di `oreworks::saring` (paritas `holePass`).
use crate::{App, Kunci};
use eframe::egui::{self, Color32, RichText};
use oreworks::lapangan::{hx, Kampanye};
use oreworks::model::{Lubang, Project};
use oreworks::saring::{self, FilterBor};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Dialog kecil kampanye (`dlg` HTML).
pub enum DialogKp {
    Baru { nm: String, jenis: String },
    Ubah { i: usize, nm: String, jenis: String },
    Gabung { pilih: Vec<bool>, nm: String },
    Aturan { teks: String, terapkan: bool },
    /// `kpPindahDlg`: lubang (indeks dataset, Hole_ID), keterangan, kampanye tujuan ("+" = baru)
    Pindah { h: Vec<(usize, String)>, ket: String, pil: String, nm: String, jenis: String },
    Turunan { nm: String, par: Vec<String>, n: usize },
    Beku { i: usize },
    Hapus { i: usize },
}

#[derive(Default)]
pub struct StateFilter {
    /// isian yang sedang diketik (diterapkan 300 ms sesudah ketikan terakhir, seperti `flRead`)
    pub edit: FilterBor,
    pub sejak: Option<Instant>,
    pub buka: bool,
    pub buka_kp: bool,
    pub dlg: Option<DialogKp>,
    /// pesan di bawah daftar kampanye (`kpw`)
    pub pesan: String,
    /// (tanda tangan, tampil, total, gc, eksplorasi)
    pub hitung: Option<(u64, usize, usize, usize, usize)>,
    /// kampanye disunting (tambah / ubah / hapus / beku / gabung / aturan / warna collar) → disimpan utuh
    pub kp_ubah: bool,
    /// poligon yang sedang digambar di 3D (titik absolut E, N, RL) — `F2.draw`
    pub gambar: Option<Vec<[f64; 3]>>,
    /// poligon selesai digambar, menunggu nama
    pub nama_poli: Option<(String, Vec<[f64; 2]>)>,
}

/// `activeHoles`: lubang semua dataset bor yang menyala (bukan pemetaan); Hole_ID sama → dataset terakhir
/// (kecuali mode append), urutan = kemunculan pertama.
pub fn lubang_aktif<'a>(p: &'a Project, on: &dyn Fn(usize) -> bool) -> Vec<&'a Lubang> {
    let mut idx: std::collections::HashMap<&str, usize> = std::collections::HashMap::new();
    let mut out: Vec<&Lubang> = Vec::new();
    for (i, d) in p.dataset.iter().enumerate() {
        if d.pemetaan || !on(i) {
            continue;
        }
        for h in &d.lubang {
            match idx.get(h.id.as_str()) {
                Some(&k) => {
                    if !d.append {
                        out[k] = h;
                    }
                }
                None => {
                    idx.insert(&h.id, out.len());
                    out.push(h);
                }
            }
        }
    }
    out
}

impl App {
    fn semua_lubang(&self) -> Vec<&Lubang> {
        let Some(p) = &self.proj else { return Vec::new() };
        lubang_aktif(p, &|i| self.on.get(&Kunci::Dataset(i)).copied().unwrap_or(true))
    }

    /// jumlah lubang per kampanye (`hitung`)
    pub(crate) fn hitung_kp(&mut self) {
        let Some(p) = self.proj.clone() else { return };
        let kp = &p.lap.kampanye;
        let hs: Vec<&Lubang> = p.dataset.iter().filter(|d| !d.pemetaan).flat_map(|d| d.lubang.iter()).collect();
        self.kp_jumlah = kp.list.iter().map(|c| hs.iter().filter(|h| kp.anggota(c, h, 0)).count()).collect();
        self.flt.hitung = None;
        // nilai unik kolom collar (mode warna "kol"); proyek hanya disalin bila berubah
        let kv = if kp.cw_m == "kol" { kp.hitung_kol_nilai(self.semua_lubang().into_iter()) } else { Vec::new() };
        if kv != kp.kol_nilai {
            if let Some(k) = self.kp_mut() {
                k.kol_nilai = kv;
            }
        }
    }

    /// Perubahan kampanye: tandai, hitung ulang, bangun ulang lubang.
    fn kp_berubah(&mut self, pesan: String) {
        self.flt.kp_ubah = true;
        self.flt.pesan = pesan;
        self.hitung_kp();
        self.kotor = true;
    }

    fn kp_mut(&mut self) -> Option<&mut oreworks::lapangan::SetKampanye> {
        let p = self.proj.as_mut()?;
        Some(&mut Arc::make_mut(p).lap.kampanye)
    }

    /// `semua()` dengan indeks dataset: lubang aktif (bukan pemetaan) dari dataset yang menyala.
    fn lubang_aktif_ds(&self) -> Vec<(&Lubang, usize)> {
        let Some(p) = &self.proj else { return Vec::new() };
        oreworks::ekspor::lubang_aktif(p, &|i| !p.dataset[i].pemetaan && self.on.get(&Kunci::Dataset(i)).copied().unwrap_or(true))
    }

    /// `anggotaList(c)` sebagai (indeks dataset, Hole_ID)
    fn anggota_ds(&self, i: usize) -> Vec<(usize, String)> {
        let Some(p) = &self.proj else { return Vec::new() };
        let kp = &p.lap.kampanye;
        let Some(c) = kp.list.get(i) else { return Vec::new() };
        self.lubang_aktif_ds().into_iter().filter(|(h, _)| kp.anggota(c, h, 0)).map(|(h, d)| (d, h.id.clone())).collect()
    }

    /// Objek dataset HTML ke-i: hasil impor / bangun ulang yang belum disimpan, atau dari berkas.
    pub(crate) fn json_dataset(&self, i: usize, cache: &mut Option<Option<oreworks::format::Mentah>>) -> Option<serde_json::Value> {
        let d = self.proj.as_ref()?.dataset.get(i)?;
        if let Some(b) = &d.baru {
            return Some((**b).clone());
        }
        let m = cache.get_or_insert_with(|| self.path.as_ref().or(self.asal_sementara.as_ref()).and_then(|p| oreworks::format::baca_owproj(p).ok()));
        m.as_ref()?.bagian.get("dataset")?.items().get(i).map(oreworks::format::V::ke_json)
    }

    /// `pindah(H, c)`: ubah `kp` / `src` lubang di model dan di objek dataset (disimpan sebagai
    /// ganti item dataset). `kp` = None: lepas dari kampanye (`delete h.kp`).
    pub(crate) fn pindah_ke(&mut self, h: &[(usize, String)], kp: Option<(&str, &str)>) {
        let mut per: std::collections::BTreeMap<usize, std::collections::HashSet<String>> = Default::default();
        for (i, id) in h {
            per.entry(*i).or_default().insert(id.clone());
        }
        let mut cache = None;
        let mut js: Vec<(usize, Option<serde_json::Value>)> = Vec::new();
        for &i in per.keys() {
            js.push((i, self.json_dataset(i, &mut cache)));
        }
        let nd = self.tersimpan.n_dataset;
        let Some(arc) = self.proj.as_mut() else { return };
        let p = Arc::make_mut(arc);
        for (i, j) in js {
            let ids = &per[&i];
            let Some(d) = p.dataset.get_mut(i) else { continue };
            d.versi += 1;
            for l in d.lubang.iter_mut().filter(|l| ids.contains(&l.id)) {
                oreworks::lapangan::pindah_lubang(l, kp);
            }
            if let Some(mut j) = j {
                oreworks::lapangan::pindah_json(&mut j, ids, kp);
                d.baru = Some(Arc::new(j));
                if i < nd {
                    self.ds_ganti.insert(i);
                }
            }
        }
        self.kotor = true;
    }

    /// `kpPindahDlg(H, ket)`
    pub(crate) fn buka_pindah(&mut self, h: Vec<(usize, String)>, ket: String) {
        if h.is_empty() {
            return;
        }
        let ket = if ket.is_empty() {
            let c: Vec<&str> = h.iter().take(6).map(|x| x.1.as_str()).collect();
            format!("Lubang: {}{}", c.join(", "), if h.len() > 6 { " …" } else { "" })
        } else {
            ket
        };
        self.flt.dlg = Some(DialogKp::Pindah { h, ket, pil: "gc".into(), nm: String::new(), jenis: "GC".into() });
    }

    /// `baru(nm, jenis)`: kampanye dasar (nama sama = kampanye yang ada).
    fn kp_baru(&mut self, nm: &str, jenis: &str) -> Option<usize> {
        let nm = nm.trim().to_string();
        if nm.is_empty() {
            return None;
        }
        let kp = self.kp_mut()?;
        if let Some(i) = kp.list.iter().position(|c| !c.turunan() && c.nm.to_lowercase() == nm.to_lowercase()) {
            return Some(i);
        }
        let id = format!("k{}", kp.n);
        kp.n += 1;
        let col = hx(saring::PAL[(kp.list.len() - 1) % saring::PAL.len()]);
        kp.list.push(Kampanye::dasar_baru(id, nm, jenis.into(), col));
        self.kp_on.push(true);
        Some(self.kp_on.len() - 1)
    }

    /// Terapkan isian filter yang sedang diketik (debounce 300 ms).
    pub(crate) fn filter_tick(&mut self, ctx: &egui::Context) {
        if let Some(t) = self.flt.sejak {
            let e = t.elapsed();
            if e >= Duration::from_millis(300) {
                self.flt.sejak = None;
                if self.fl != self.flt.edit {
                    self.fl = self.flt.edit.clone();
                    self.kotor = true;
                }
            } else {
                ctx.request_repaint_after(Duration::from_millis(300) - e);
            }
        }
    }

    fn ubah_isian(&mut self, langsung: bool) {
        if langsung {
            self.flt.sejak = None;
            self.fl = self.flt.edit.clone();
            self.kotor = true;
        } else {
            self.flt.sejak = Some(Instant::now());
        }
    }

    /// "Tampil N dari M lubang (GC a, eksplorasi b)" — tingkat lubang (tanpa potong topografi / kadar).
    fn hitung_filter(&mut self) -> (usize, usize, usize, usize) {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        (self.angkatan, &self.fl, &self.kp_on, self.lp("gc"), self.lp("pdh")).hash(&mut h);
        let sig = h.finish();
        if let Some(c) = self.flt.hitung.filter(|c| c.0 == sig) {
            return (c.1, c.2, c.3, c.4);
        }
        let Some(p) = self.proj.clone() else { return (0, 0, 0, 0) };
        let (gc, pdh) = (self.lp("gc"), self.lp("pdh"));
        let hs = self.semua_lubang();
        let (mut ng, mut ne) = (0, 0);
        for l in &hs {
            let lapis = if l.src == "EKS" { pdh } else { gc };
            if lapis && l.p.len() >= 2 && self.fl.lolos(l, &p.lap.kampanye, &self.kp_on) {
                if l.src == "GC" || l.src == "CH" {
                    ng += 1;
                } else {
                    ne += 1;
                }
            }
        }
        let r = (ng + ne, hs.len(), ng, ne);
        self.flt.hitung = Some((sig, r.0, r.1, r.2, r.3));
        r
    }

    /// Jendela Filter lubang bor.
    pub(crate) fn jendela_filter(&mut self, ctx: &egui::Context) {
        if !self.flt.buka {
            return;
        }
        let Some(p) = self.proj.clone() else { return };
        let mut buka = true;
        let mut e = self.flt.edit.clone();
        let (mut ketik, mut langsung, mut reset, mut turunan, mut ekspor) = (false, false, false, false, false);
        let bench = saring::bench_tersedia(self.semua_lubang().into_iter());
        let (n, total, ng, ne) = self.hitung_filter();
        let ada_pit = p.permukaan.iter().enumerate().any(|(i, s)| s.jenis == oreworks::model::JenisPermukaan::Pit && self.on.get(&Kunci::Permukaan(i)).copied().unwrap_or(false));
        let f2_aktif = self.f2.aktif(ada_pit);
        egui::Window::new("Filter lubang bor").open(&mut buka).resizable(false).default_width(360.0).show(ctx, |ui| {
            ui.label(RichText::new("Berlaku untuk lubang GC, lubang eksplorasi dan sampel kadar. Beberapa nilai dipisah titik koma.").small().color(crate::tema::redup()));
            egui::Grid::new("flg").num_columns(2).spacing([8.0, 6.0]).show(ui, |ui| {
                ui.label("Berlaku untuk").on_hover_text("Filter hanya mengenai lubang kampanye ini; kampanye lain tidak terpengaruh");
                let nm = |id: &str| if id.is_empty() { "(semua kampanye)".to_string() } else { p.lap.kampanye.get(id).map(|c| c.nm.clone()).unwrap_or_default() };
                egui::ComboBox::from_id_salt("flkp").width(200.0).selected_text(nm(&e.kp)).show_ui(ui, |ui| {
                    langsung |= ui.selectable_value(&mut e.kp, String::new(), "(semua kampanye)").changed();
                    for c in &p.lap.kampanye.list {
                        langsung |= ui.selectable_value(&mut e.kp, c.id.clone(), &c.nm).changed();
                    }
                });
                ui.end_row();
                ui.label("Hole_ID berisi");
                ketik |= ui.add(egui::TextEdit::singleline(&mut e.id).hint_text("mis. _295_ ; PDH").desired_width(200.0)).changed();
                ui.end_row();
                ui.label("Bench");
                ketik |= ui.add(egui::TextEdit::singleline(&mut e.bench).hint_text("mis. 295 ; 300-310").desired_width(200.0)).changed();
                ui.end_row();
            });
            if !bench.is_empty() {
                let pilih: Vec<f64> = saring::rngs(&e.bench).into_iter().filter(|r| r.0 == r.1).map(|r| r.0).collect();
                let judul = format!("Pilih bench dari Hole_ID ({} tersedia{})", bench.len(), if pilih.is_empty() { String::new() } else { format!(", {} dipilih", pilih.len()) });
                egui::CollapsingHeader::new(judul).id_salt("flbd").show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        for b in &bench {
                            let mut c = pilih.contains(&(*b as f64));
                            if ui.checkbox(&mut c, b.to_string()).changed() {
                                let mut t: Vec<String> = e.bench.split([';', ',']).map(|s| s.trim().to_string()).filter(|s| !s.is_empty() && *s != b.to_string()).collect();
                                if c {
                                    t.push(b.to_string());
                                }
                                e.bench = t.join("; ");
                                langsung = true;
                            }
                        }
                    });
                    ui.label(RichText::new("Lubang tanpa pola _bench_ memakai RL collar dibulatkan 5 m.").small().color(crate::tema::redup()));
                });
            }
            egui::Grid::new("flg2").num_columns(2).spacing([8.0, 6.0]).show(ui, |ui| {
                ui.label("RL collar");
                ui.horizontal(|ui| {
                    ketik |= ui.add(egui::TextEdit::singleline(&mut e.rl0).hint_text("min").desired_width(80.0)).changed();
                    ui.label("–");
                    ketik |= ui.add(egui::TextEdit::singleline(&mut e.rl1).hint_text("maks").desired_width(80.0)).changed();
                });
                ui.end_row();
                ui.label("Intercept ore").on_hover_text("Cut-off dan panjang minimum diambil dari Warna kepala collar → Intercept ore; unsur Au");
                let t = |v: &str| match v {
                    "ada" => "hanya yang ada ore",
                    "tak" => "hanya yang tanpa ore",
                    _ => "(semua lubang)",
                };
                egui::ComboBox::from_id_salt("flore").width(200.0).selected_text(t(&e.ore)).show_ui(ui, |ui| {
                    for v in ["", "ada", "tak"] {
                        langsung |= ui.selectable_value(&mut e.ore, v.to_string(), t(v)).changed();
                    }
                });
                ui.end_row();
            });
            ui.horizontal(|ui| {
                turunan = ui.button("✚ Jadikan kampanye baru").on_hover_text("Simpan hasil filter sebagai kampanye turunan (tautan ke kampanye induk + aturan filter)").clicked();
                ekspor = ui.button("⇩ Ekspor data bor terfilter (CSV)").on_hover_text("Collar, Survey, Assay, Geologi dari lubang & interval yang lolos semua filter").clicked();
            });
            egui::Grid::new("flg3").num_columns(2).spacing([8.0, 6.0]).show(ui, |ui| {
                ui.label("Filter kadar");
                let utama_semua = "Au (g/t) · semua lubang".replacen("Au (g/t)", &crate::ui_unsur::utama_satuan(), 1);
                let teks = match (e.kadar, e.el_kadar()) {
                    (false, _) => "(tanpa filter)".to_string(),
                    (true, None) => utama_semua.clone(),
                    (true, Some(c)) => c.to_string(),
                };
                let pil = self.ue_pilihan();
                egui::ComboBox::from_id_salt("gfe").width(200.0).selected_text(teks).show_ui(ui, |ui| {
                    if ui.selectable_label(!e.kadar, "(tanpa filter)").clicked() {
                        e.kadar = false;
                        langsung = true;
                    }
                    for c in &pil {
                        let au = c == "Au";
                        let dipilih = e.kadar && (if au { e.el_kadar().is_none() } else { e.el == *c });
                        if ui.selectable_label(dipilih, if au { utama_semua.as_str() } else { c.as_str() }).clicked() {
                            e.kadar = true;
                            e.el = if au { String::new() } else { c.clone() };
                            langsung = true;
                        }
                    }
                });
                ui.end_row();
                if e.kadar {
                    ui.label("≥");
                    ui.horizontal(|ui| {
                        ketik |= ui.add(egui::TextEdit::singleline(&mut e.g0).hint_text("min").desired_width(80.0)).changed();
                        ui.label("≤");
                        ketik |= ui.add(egui::TextEdit::singleline(&mut e.g1).hint_text("maks").desired_width(80.0)).changed();
                    });
                    ui.end_row();
                }
                if e.kadar || f2_aktif {
                    ui.label("Di luar rentang");
                    egui::ComboBox::from_id_salt("gfm").width(200.0).selected_text(if e.abu { "abu-abu" } else { "disembunyikan" }).show_ui(ui, |ui| {
                        langsung |= ui.selectable_value(&mut e.abu, false, "disembunyikan").changed();
                        langsung |= ui.selectable_value(&mut e.abu, true, "abu-abu").changed();
                    });
                    ui.end_row();
                }
            });
            langsung |= ui.checkbox(&mut e.topo, "Hanya bagian di bawah topografi").changed();
            self.bagian_f2(ui, &p, ada_pit, e.abu);
            reset = ui.button("Reset filter").clicked();
            ui.add_space(4.0);
            let fmt = crate::fmt_ribu;
            ui.label(RichText::new(format!("Tampil {} dari {} lubang (GC {}, eksplorasi {})", fmt(n), fmt(total), fmt(ng), fmt(ne))).small());
            let ada_topo = p.permukaan.iter().enumerate().any(|(i, s)| s.jenis == oreworks::model::JenisPermukaan::Topo && self.on.get(&Kunci::Permukaan(i)).copied().unwrap_or(false));
            if e.topo && !ada_topo {
                ui.label(RichText::new("Impor/centang minimal satu topografi untuk filter di bawah topografi.").small().color(crate::tema::jelas(Color32::from_rgb(0xc6, 0x28, 0x28))));
            }
            if e.kadar || e.topo {
                ui.label(RichText::new("Jumlah di atas tingkat lubang; potongan topografi / kadar berlaku per interval di 3D.").small().color(crate::tema::redup()));
            }
        });
        if reset {
            e = FilterBor::default();
            langsung = true;
        }
        if e != self.flt.edit {
            self.flt.edit = e;
            self.ubah_isian(langsung || !ketik);
        }
        if turunan {
            self.mulai_turunan();
        }
        if ekspor {
            self.ekspor_bor(None);
        }
        if !buka {
            self.flt.buka = false;
        }
    }

    /// `f2exp` / kampanye ⇩ (`KP.hanya`): tulis Collar / Survey / Assay / Geologi CSV ke folder pilihan.
    fn ekspor_bor(&mut self, hanya: Option<usize>) {
        self.fl = self.flt.edit.clone();
        self.flt.sejak = None;
        let Some(p) = self.proj.clone() else { return };
        let kp = &p.lap.kampanye;
        let info = |t: &str| {
            if std::env::var_os("OW_UJI_EKSPOR").is_some() {
                eprintln!("ekspor: {t}");
                return;
            }
            rfd::MessageDialog::new().set_level(rfd::MessageLevel::Info).set_title("Ekspor data bor").set_description(t).show();
        };
        let c = hanya.and_then(|i| kp.list.get(i));
        if let Some(c) = c {
            if !self.semua_lubang().iter().any(|h| kp.anggota(c, h, 0)) {
                info("Kampanye ini kosong.");
                return;
            }
        }
        let fl = self.fl.clone();
        let dr = if fl.topo { self.drape_sekarang() } else { Default::default() };
        let o = p.origin;
        let tz = |e: f64, n: f64| dr.z_topo_min(e + o[0], n + o[1]) - o[2];
        let topo = (!dr.topo.is_empty()).then_some(&tz as &dyn Fn(f64, f64) -> f64);
        let lolos = |h: &Lubang| match c {
            Some(c) => kp.anggota(c, h, 0),
            None => fl.lolos(h, kp, &self.kp_on),
        };
        // HTML: pembungkus `ivPass` untuk KP.hanya tidak mengenai closure f2exp → filter kadar / topo tetap berlaku
        let ga: std::collections::HashMap<&str, &Vec<oreworks::model::Iv>> = oreworks::ekspor::interval_aktif(&p, &|i| self.on_(crate::Kunci::Dataset(i)), |d| &d.geo).into_iter().collect();
        let dr2 = if self.f2.pit { self.drape_sekarang() } else { Default::default() };
        let pit_z = |e: f64, n: f64| dr2.z_pit_min(e, n);
        let topo_z = |e: f64, n: f64| dr2.z_topo_min(e, n);
        let ada_pit = !dr2.pit.is_empty();
        let uji = oreworks::poligon::penguji(&self.f2, &ga, ada_pit.then_some(&pit_z as &dyn Fn(f64, f64) -> f64), (!dr2.topo.is_empty()).then_some(&topo_z as &dyn Fn(f64, f64) -> f64), o);
        let pos = self.f2.aktif(ada_pit).then_some(&uji as &dyn Fn(&Lubang, [f64; 3], f64) -> bool);
        let aa: std::collections::HashMap<&str, &Vec<oreworks::model::Iv>> = if fl.el_kadar().is_some() { oreworks::ekspor::interval_aktif(&p, &|i| self.on_(crate::Kunci::Dataset(i)), |d| &d.ael).into_iter().collect() } else { Default::default() };
        let ivl = |h: &Lubang, f: f64, t: f64| oreworks::ekspor::iv_lolos(&fl, topo, pos, aa.get(h.id.as_str()).map(|v| v.as_slice()), h, f, t);
        let nama = |h: &Lubang| kp.dasar(h).map(|k| k.nm.clone()).unwrap_or_default();
        let r = oreworks::ekspor::ekspor_terfilter(&p, &|i| self.on_(crate::Kunci::Dataset(i)), &lolos, &ivl, &nama);
        if r.n_lubang == 0 {
            info("Tidak ada lubang yang lolos filter.");
            return;
        }
        let dir = match std::env::var_os("OW_UJI_EKSPOR") {
            Some(d) => Some(std::path::PathBuf::from(d)),
            None => rfd::FileDialog::new().set_title("Folder tujuan ekspor CSV").pick_folder(),
        };
        let Some(dir) = dir else { return };
        static RE: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
        let slug = match c {
            Some(c) => RE.get_or_init(|| regex::Regex::new(r"[^A-Za-z0-9_\-]+").unwrap()).replace_all(&c.nm, "_").into_owned(),
            None => "terfilter".into(),
        };
        let tg = &crate::ui_impor::waktu_iso()[..10];
        let mut galat = Vec::new();
        for (n, isi) in &r.berkas {
            let f = dir.join(format!("{n}_{slug}_{tg}.csv"));
            if let Err(e) = std::fs::write(&f, format!("\u{feff}{isi}")) {
                galat.push(format!("{}: {e}", f.display()));
            }
        }
        if galat.is_empty() {
            info(&format!("Ekspor {} lubang · assay {} · geologi {} interval yang lolos filter.\n{} berkas di {}", r.n_lubang, r.n_assay, r.n_geo, r.berkas.len(), dir.display()));
        } else {
            info(&format!("Gagal menulis:\n{}", galat.join("\n")));
        }
    }

    /// Filter geologi, desain pit, area poligon (`#f2`).
    fn bagian_f2(&mut self, ui: &mut egui::Ui, p: &Project, ada_pit: bool, abu: bool) {
        let on = |i: usize| self.on.get(&Kunci::Dataset(i)).copied().unwrap_or(false);
        let mut f = self.f2.clone();
        ui.add_space(4.0);
        ui.label(RichText::new("Filter geologi").strong());
        let mut gcols: Vec<&String> = Vec::new();
        for (i, d) in p.dataset.iter().enumerate() {
            if on(i) {
                for c in &d.gcols {
                    if !gcols.contains(&c) {
                        gcols.push(c);
                    }
                }
            }
        }
        if !f.gc.is_empty() && !gcols.iter().any(|c| **c == f.gc) {
            f.gc.clear();
            f.codes = None;
        }
        ui.horizontal(|ui| {
            ui.label("Kolom");
            egui::ComboBox::from_id_salt("f2c").width(200.0).selected_text(if f.gc.is_empty() { "(tanpa filter)" } else { f.gc.as_str() }).show_ui(ui, |ui| {
                if ui.selectable_label(f.gc.is_empty(), "(tanpa filter)").clicked() {
                    f.gc.clear();
                    f.codes = None;
                }
                for c in &gcols {
                    if ui.selectable_label(f.gc == **c, c.as_str()).clicked() && f.gc != **c {
                        f.gc = c.to_string();
                        f.codes = None;
                    }
                }
            });
        });
        if !f.gc.is_empty() {
            let ga = oreworks::ekspor::interval_aktif(p, &on, |d| &d.geo);
            let l2 = oreworks::poligon::kode_kolom(ga.iter().map(|x| x.1), &f.gc);
            let semua = || l2.iter().map(|x| x.0.clone()).chain(std::iter::once(String::new())).collect::<Vec<_>>();
            if f.codes.is_none() {
                f.codes = Some(semua());
            }
            let codes = f.codes.as_mut().unwrap();
            ui.horizontal(|ui| {
                if ui.link("semua").clicked() {
                    *codes = semua();
                }
                ui.label("·");
                if ui.link("kosongkan").clicked() {
                    codes.clear();
                }
                ui.label(RichText::new(format!("· {} dari {} kode", codes.iter().filter(|c| !c.is_empty()).count(), l2.len())).small());
            });
            ui.horizontal_wrapped(|ui| {
                let kotak = |ui: &mut egui::Ui, v: &str, col: [u8; 3], teks: String, codes: &mut Vec<String>| {
                    let mut c = codes.iter().any(|x| x == v);
                    ui.horizontal(|ui| {
                        if ui.checkbox(&mut c, "").changed() {
                            if c {
                                codes.push(v.to_string());
                            } else {
                                codes.retain(|x| x != v);
                            }
                        }
                        let (r, _) = ui.allocate_exact_size(egui::vec2(10.0, 10.0), egui::Sense::hover());
                        ui.painter().rect_filled(r, 0.0, Color32::from_rgb(col[0], col[1], col[2]));
                        ui.label(RichText::new(teks).small());
                    });
                };
                for (i, (v, m)) in l2.iter().enumerate() {
                    let col = oreworks::poligon::GPAL.get(i).copied().unwrap_or([140, 140, 140]);
                    kotak(ui, v, col, format!("{v} {} m", (*m).round()), codes);
                }
                kotak(ui, "", [0xe0, 0xe0, 0xe0], "(tanpa data)".into(), codes);
            });
        }
        ui.add_enabled_ui(ada_pit, |ui| {
            ui.checkbox(&mut f.pit, "Hanya di dalam desain pit")
                .on_hover_text("Bagian lubang di antara permukaan desain pit dan topografi")
                .on_disabled_hover_text("Impor / nyalakan desain pit dulu (Topografi & desain pit)");
        });
        ui.add_space(4.0);
        ui.label(RichText::new("Area poligon (lokasi bor interest)").strong());
        ui.horizontal(|ui| {
            let t = if self.flt.gambar.is_some() { "■ Selesai (Enter)" } else { "✎ Gambar poligon" };
            let b = egui::Button::new(t).fill(if self.flt.gambar.is_some() { Color32::from_rgb(0xd8, 0x1b, 0x60) } else { ui.visuals().widgets.inactive.weak_bg_fill });
            if ui.add(b).on_hover_text("Klik titik-titik di tampilan 3D (paling mudah di tampilan Plan); klik ganda / Enter = selesai, Esc = batal, Backspace = hapus titik terakhir").clicked() {
                if self.flt.gambar.is_some() {
                    self.selesai_gambar();
                } else {
                    self.flt.gambar = Some(Vec::new());
                }
            }
            if ui.button("Impor…").on_hover_text("DXF (POLYLINE / LWPOLYLINE), CSV Easting–Northing, atau Surpac STR").clicked() {
                self.impor_poligon(&mut f);
            }
            if ui.button("Ekspor…").on_hover_text("Ekspor poligon (DXF + CSV)").clicked() {
                self.ekspor_poligon(&f);
            }
        });
        ui.checkbox(&mut f.pon, "Pakai poligon sebagai filter (bagian lubang di dalam poligon yang dicentang)");
        let mut hapus = None;
        for (i, q) in f.poly.iter_mut().enumerate() {
            ui.horizontal(|ui| {
                ui.checkbox(&mut q.on, "");
                let mut c = oreworks::lapangan::hex_rgb(&q.col).unwrap_or([255, 109, 0]);
                if ui.color_edit_button_srgb(&mut c).changed() {
                    q.col = format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2]);
                }
                ui.label(&q.nm);
                ui.label(RichText::new(format!("{} titik · {} m²", q.pts.len(), crate::fmt_ribu(oreworks::poligon::luas(&q.pts).abs().round() as usize))).small().color(crate::tema::redup()));
                if ui.small_button("✕").on_hover_text("Hapus poligon").clicked() {
                    hapus = Some(i);
                }
            });
        }
        if let Some(i) = hapus {
            f.poly.remove(i);
        }
        if f.aktif(ada_pit) {
            let n = f.poly_on().count();
            let mut b: Vec<String> = Vec::new();
            if let (false, Some(c)) = (f.gc.is_empty(), &f.codes) {
                b.push(format!("{} ({} kode)", f.gc, c.len()));
            }
            if f.pit {
                b.push("di dalam pit".into());
            }
            if n > 0 {
                b.push(format!("{n} poligon"));
            }
            ui.label(RichText::new(format!("Filter aktif: {}{}", b.join(" · "), if abu { " · di luar = abu-abu" } else { " · di luar = disembunyikan" })).small().color(crate::tema::redup()));
        }
        if f != self.f2 {
            self.f2 = f;
        }
    }

    fn impor_poligon(&mut self, f: &mut oreworks::poligon::FilterPos) {
        let berkas: Vec<std::path::PathBuf> = match std::env::var_os("OW_UJI_POLI") {
            Some(d) => std::env::split_paths(&d).collect(),
            None => rfd::FileDialog::new().add_filter("Poligon", &["dxf", "csv", "txt", "str"]).pick_files().unwrap_or_default(),
        };
        if berkas.is_empty() {
            return;
        }
        let dr = self.drape_sekarang();
        let cad = self.proj.as_ref().map(|p| p.origin[2] + self.kam.target.z as f64).unwrap_or(0.0);
        let pz = |pts: &[[f64; 2]]| oreworks::poligon::poly_z(pts, &|e, n| dr.z_topo_min(e, n), cad);
        let mut n = 0;
        for b in &berkas {
            let Ok(raw) = std::fs::read(b) else { continue };
            let t = String::from_utf8_lossy(&raw);
            let nm = b.file_name().and_then(|x| x.to_str()).unwrap_or("poligon");
            for (k, pts) in oreworks::poligon::baca_berkas(nm, &t) {
                n += f.tambah(k, pts, &pz) as usize;
            }
        }
        self.status = if n > 0 { format!("{n} poligon diimpor.") } else { "Tidak ada poligon tertutup yang terbaca (DXF POLYLINE / LWPOLYLINE, CSV Easting–Northing, atau Surpac STR).".into() };
    }

    fn ekspor_poligon(&mut self, f: &oreworks::poligon::FilterPos) {
        let Some((dxf, csv)) = oreworks::poligon::ekspor(&f.poly) else {
            self.status = "Belum ada poligon.".into();
            return;
        };
        let dir = match std::env::var_os("OW_UJI_EKSPOR") {
            Some(d) => Some(std::path::PathBuf::from(d)),
            None => rfd::FileDialog::new().set_title("Folder tujuan ekspor poligon").pick_folder(),
        };
        let Some(dir) = dir else { return };
        let r1 = std::fs::write(dir.join("Poligon_area.dxf"), dxf);
        let r2 = std::fs::write(dir.join("Poligon_area.csv"), format!("\u{feff}{csv}"));
        self.status = match (r1, r2) {
            (Ok(()), Ok(())) => format!("Poligon_area.dxf + Poligon_area.csv ditulis ke {}", dir.display()),
            (Err(e), _) | (_, Err(e)) => format!("Gagal menulis poligon: {e}"),
        };
    }

    /// `finishDraw`: ≥ 3 titik → minta nama
    pub(crate) fn selesai_gambar(&mut self) {
        let Some(p) = self.flt.gambar.take() else { return };
        if p.len() < 3 {
            self.status = "Poligon butuh minimal 3 titik.".into();
            return;
        }
        let pts = p.iter().map(|q| [(q[0] * 1000.0).round() / 1000.0, (q[1] * 1000.0).round() / 1000.0]).collect();
        self.flt.nama_poli = Some((format!("Area {}", self.f2.pid()), pts));
    }

    /// Dialog nama poligon (pengganti `prompt`).
    pub(crate) fn dialog_nama_poligon(&mut self, ctx: &egui::Context) {
        let Some((mut nm, pts)) = self.flt.nama_poli.take() else { return };
        let mut selesai = None;
        egui::Modal::new(egui::Id::unique("f2nama")).show(ctx, |ui| {
            ui.label(RichText::new("Nama poligon").strong());
            let r = ui.add(egui::TextEdit::singleline(&mut nm).desired_width(240.0));
            if ui.memory(|m| m.focused().is_none()) {
                r.request_focus();
            }
            if ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                selesai = Some(true);
            }
            if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                selesai = Some(false);
            }
            ui.horizontal(|ui| {
                if ui.add(egui::Button::new(RichText::new("Simpan").color(Color32::WHITE)).fill(Color32::from_rgb(0x17, 0x80, 0x6b))).clicked() {
                    selesai = Some(true);
                }
                if ui.button("Batal").clicked() {
                    selesai = Some(false);
                }
            });
        });
        match selesai {
            Some(true) => {
                let dr = self.drape_sekarang();
                let cad = self.proj.as_ref().map(|p| p.origin[2] + self.kam.target.z as f64).unwrap_or(0.0);
                let nama = if nm.trim().is_empty() { format!("Area {}", self.f2.pid()) } else { nm.trim().to_string() };
                let mut f = self.f2.clone();
                let z = oreworks::poligon::poly_z(&pts, &|e, n| dr.z_topo_min(e, n), cad);
                f.poly.push(oreworks::poligon::Poligon { id: f.pid(), nm: nama, on: true, col: oreworks::poligon::PAL_POLI[0].into(), pts, z: Some(z) });
                self.f2 = f;
            }
            Some(false) => {}
            None => self.flt.nama_poli = Some((nm, pts)),
        }
    }

    /// `kpbaru`: periksa kriteria & induk, lalu minta nama.
    fn mulai_turunan(&mut self) {
        // isian terbaru langsung dipakai
        self.fl = self.flt.edit.clone();
        self.flt.sejak = None;
        let Some(p) = self.proj.clone() else { return };
        let kp = &p.lap.kampanye;
        let pesan = |t: &str| {
            rfd::MessageDialog::new().set_level(rfd::MessageLevel::Info).set_title("Jadikan kampanye baru").set_description(t).show();
        };
        let Some(_) = self.fl.kriteria() else {
            pesan("Isi dulu minimal satu kriteria filter (Hole_ID, Bench, RL collar, atau Intercept ore).");
            return;
        };
        let par: Vec<String> = if !self.fl.kp.is_empty() {
            vec![self.fl.kp.clone()]
        } else {
            kp.list.iter().enumerate().filter(|(i, c)| self.kp_on.get(*i).copied().unwrap_or(c.on) && !c.turunan()).map(|(_, c)| c.id.clone()).collect()
        };
        if par.is_empty() {
            pesan("Nyalakan minimal satu kampanye induk.");
            return;
        }
        let uji = saring::kampanye_turunan(&self.fl, kp, "", String::new(), par.clone(), [0; 3]);
        let n = self.semua_lubang().iter().filter(|h| kp.anggota(&uji, h, 0)).count();
        if n == 0 {
            pesan("Tidak ada lubang yang lolos filter ini.");
            return;
        }
        let f = &self.fl;
        let nm = format!(
            "Filter {}",
            if !f.id.trim().is_empty() {
                f.id.trim().to_string()
            } else if !f.bench.trim().is_empty() {
                f.bench.trim().to_string()
            } else if !f.ore.is_empty() {
                (if f.ore == "ada" { "ada ore" } else { "tanpa ore" }).to_string()
            } else {
                "RL".to_string()
            }
        );
        self.flt.buka_kp = true;
        self.flt.dlg = Some(DialogKp::Turunan { nm, par, n });
    }

    /// Jendela Kampanye pemboran + warna kepala collar.
    pub(crate) fn jendela_kampanye(&mut self, ctx: &egui::Context) {
        if !self.flt.buka_kp {
            return;
        }
        let Some(p) = self.proj.clone() else { return };
        let kp = &p.lap.kampanye;
        let mut buka = true;
        let mut aksi: Option<(usize, &str)> = None;
        let mut on_ubah: Option<(usize, bool)> = None;
        let mut col_ubah: Option<(usize, [u8; 3])> = None;
        let mut cw = kp.cw_json.clone();
        let fn_ = crate::fmt_ribu;
        egui::Window::new("Kampanye pemboran").open(&mut buka).resizable(true).default_width(400.0).show(ctx, |ui| {
            egui::ScrollArea::vertical().max_height(320.0).show(ui, |ui| {
                for (i, c) in kp.list.iter().enumerate() {
                    ui.horizontal(|ui| {
                        let mut on = self.kp_on.get(i).copied().unwrap_or(c.on);
                        if ui.checkbox(&mut on, "").changed() {
                            on_ubah = Some((i, on));
                        }
                        let mut col = c.col;
                        if ui.color_edit_button_srgb(&mut col).on_hover_text("Warna kampanye (kepala collar)").changed() {
                            col_ubah = Some((i, col));
                        }
                        ui.vertical(|ui| {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(&c.nm).strong());
                                ui.label(RichText::new(format!("{} lubang", fn_(self.kp_jumlah.get(i).copied().unwrap_or(0)))).small().color(crate::tema::redup()));
                            });
                            ui.label(RichText::new(uraian(kp, c)).small().color(crate::tema::redup()));
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if c.id != "gc" && c.id != "eks" && ui.small_button("✕").on_hover_text("Hapus kampanye (lubangnya tidak dihapus)").clicked() {
                                aksi = Some((i, "hapus"));
                            }
                            if ui.small_button("⇩").on_hover_text("Ekspor kampanye sebagai dataset (Collar / Survey / Assay / Geologi CSV)").clicked() {
                                aksi = Some((i, "eks"));
                            }
                            if !c.par.is_empty() && ui.small_button("❄").on_hover_text("Bekukan: isi menjadi daftar Hole_ID tetap, lepas dari filter & induk").clicked() {
                                aksi = Some((i, "beku"));
                            }
                            if ui.small_button("✎").on_hover_text(if c.turunan() { "Ganti nama" } else { "Ganti nama / jenis" }).clicked() {
                                aksi = Some((i, "ubah"));
                            }
                        });
                    });
                    ui.separator();
                }
            });
            ui.horizontal_wrapped(|ui| {
                if ui.button("+ Kampanye").clicked() {
                    self.flt.dlg = Some(DialogKp::Baru { nm: String::new(), jenis: "GC".into() });
                }
                if ui.button("Aturan awalan…").on_hover_text("Awalan Hole ID → kampanye, dipakai saat impor").clicked() {
                    let t = kp.atur.iter().map(|(aw, k)| format!("{aw} = {}", kp.get(k).map(|c| c.nm.as_str()).unwrap_or(""))).collect::<Vec<_>>().join("\n");
                    self.flt.dlg = Some(DialogKp::Aturan { teks: t, terapkan: false });
                }
                if ui.add_enabled(kp.list.len() >= 2, egui::Button::new("Gabung (merge)…")).on_hover_text("Set gabungan beberapa kampanye (tautan)").clicked() {
                    self.flt.dlg = Some(DialogKp::Gabung { pilih: vec![false; kp.list.len()], nm: String::new() });
                }
            });
            if !self.flt.pesan.is_empty() {
                ui.label(RichText::new(&self.flt.pesan).small().color(crate::tema::jelas(Color32::from_rgb(0x17, 0x80, 0x6b))));
            }
            ui.add_space(6.0);
            ui.label(RichText::new("Warna kepala collar").strong());
            let mut m = cw_s(&cw, "m");
            let nm_m = |m: &str| match m {
                "ore" => "Intercept ore: ada / tidak",
                "kadar" => "Kelas kadar per lubang",
                "kol" => "Kolom collar",
                _ => "Kampanye",
            };
            ui.horizontal(|ui| {
                ui.label("Warnai menurut");
                egui::ComboBox::from_id_salt("kpcm").width(220.0).selected_text(nm_m(&m)).show_ui(ui, |ui| {
                    for v in ["kp", "ore", "kadar", "kol"] {
                        ui.selectable_value(&mut m, v.to_string(), nm_m(v));
                    }
                });
            });
            cw["m"] = m.clone().into();
            let isian = |cw: &mut serde_json::Value, ui: &mut egui::Ui, k: &str, lebar: f32, petunjuk: &str| {
                let mut v = cw_s(cw, k);
                if ui.add(egui::TextEdit::singleline(&mut v).desired_width(lebar).hint_text(petunjuk)).changed() {
                    cw[k] = v.into();
                }
            };
            match m.as_str() {
                "ore" => {
                    ui.horizontal(|ui| {
                        ui.label("Cut-off");
                        isian(&mut cw, ui, "cut", 64.0, "0.5");
                        ui.label("panjang min");
                        isian(&mut cw, ui, "len", 52.0, "");
                        ui.label("m");
                    });
                    ui.label(RichText::new("Unsur Au. Hijau = ada intercept menerus ≥ cut-off sepanjang ≥ panjang min.").small().color(crate::tema::redup()));
                }
                "kadar" => {
                    let mut st = cw_s(&cw, "st");
                    ui.horizontal(|ui| {
                        ui.label("Nilai");
                        egui::ComboBox::from_id_salt("kpst").selected_text(if st == "avg" { "rata-rata tertimbang" } else { "maksimum" }).show_ui(ui, |ui| {
                            ui.selectable_value(&mut st, "max".to_string(), "maksimum");
                            ui.selectable_value(&mut st, "avg".to_string(), "rata-rata tertimbang");
                        });
                    });
                    cw["st"] = st.into();
                    ui.horizontal(|ui| {
                        ui.label("Batas kelas");
                        isian(&mut cw, ui, "kls", 160.0, "mis. 0,5 ; 1 ; 3");
                    });
                    ui.label(RichText::new("Unsur Au.").small().color(crate::tema::redup()));
                }
                "kol" => {
                    let daftar = oreworks::lapangan::kolom_collar(self.semua_lubang().into_iter());
                    let mut kol = cw_s(&cw, "kol");
                    // `ev('kpkol')`: kolom tersimpan yang tidak ada → kolom pertama
                    if !daftar.contains(&kol) {
                        kol = daftar.first().cloned().unwrap_or_default();
                    }
                    ui.horizontal(|ui| {
                        ui.label("Kolom");
                        if daftar.is_empty() {
                            ui.label(RichText::new("(tidak ada kolom tambahan di file collar)").color(crate::tema::redup()));
                        } else {
                            egui::ComboBox::from_id_salt("kpkol").width(200.0).selected_text(kol.clone()).show_ui(ui, |ui| {
                                for k in &daftar {
                                    ui.selectable_value(&mut kol, k.clone(), k);
                                }
                            });
                        }
                    });
                    cw["kol"] = kol.into();
                }
                _ => {
                    ui.label(RichText::new("Warna tiap kampanye diatur di daftar di atas.").small().color(crate::tema::redup()));
                }
            }
        });
        if !buka {
            self.flt.buka_kp = false;
        }
        if let Some((i, v)) = on_ubah {
            if let Some(x) = self.kp_on.get_mut(i) {
                *x = v;
            }
            self.hitung_kp();
            self.kotor = true;
        }
        if let Some((i, c)) = col_ubah {
            if let Some(k) = self.kp_mut() {
                k.list[i].col = c;
            }
            self.kp_berubah(String::new());
        }
        if cw != kp.cw_json {
            if let Some(k) = self.kp_mut() {
                k.cw_json = cw;
                k.urai_cw();
            }
            self.kp_berubah(String::new());
        }
        if let Some((i, "eks")) = aksi {
            self.ekspor_bor(Some(i));
            aksi = None;
        }
        if let Some((i, a)) = aksi {
            let c = &kp.list[i];
            self.flt.dlg = Some(match a {
                "ubah" => DialogKp::Ubah { i, nm: c.nm.clone(), jenis: c.jenis.clone() },
                "beku" => DialogKp::Beku { i },
                _ => DialogKp::Hapus { i },
            });
        }
    }

    pub(crate) fn dialog_kp(&mut self, ctx: &egui::Context) {
        let Some(mut d) = self.flt.dlg.take() else { return };
        let Some(p) = self.proj.clone() else { return };
        let kp = &p.lap.kampanye;
        let fn_ = crate::fmt_ribu;
        let mut selesai: Option<bool> = None;
        let judul = match &d {
            DialogKp::Baru { .. } => "Kampanye baru",
            DialogKp::Ubah { .. } => "Kampanye",
            DialogKp::Gabung { .. } => "Gabung kampanye (merge)",
            DialogKp::Aturan { .. } => "Aturan awalan Hole ID",
            DialogKp::Pindah { .. } => "Pindahkan lubang ke kampanye",
            DialogKp::Turunan { .. } => "Jadikan kampanye baru",
            DialogKp::Beku { .. } => "Bekukan kampanye",
            DialogKp::Hapus { .. } => "Hapus kampanye",
        };
        let mut lbl = "Simpan";
        egui::Modal::new(egui::Id::unique("kpdlg")).show(ctx, |ui| {
            ui.set_width(420.0);
            ui.label(RichText::new(judul).strong().size(14.0));
            ui.add_space(6.0);
            let jenis_ui = |ui: &mut egui::Ui, j: &mut String| {
                ui.horizontal(|ui| {
                    ui.label("Jenis lubang");
                    egui::ComboBox::from_id_salt("kpj").selected_text(if j == "EKS" { "Eksplorasi" } else { "GC" }).show_ui(ui, |ui| {
                        ui.selectable_value(j, "GC".to_string(), "GC");
                        ui.selectable_value(j, "EKS".to_string(), "Eksplorasi");
                    });
                });
            };
            match &mut d {
                DialogKp::Baru { nm, jenis } => {
                    lbl = "Buat";
                    ui.horizontal(|ui| {
                        ui.label("Nama");
                        ui.add(egui::TextEdit::singleline(nm).hint_text("mis. RC 2026 Zona 1"));
                    });
                    jenis_ui(ui, jenis);
                    ui.label(RichText::new("Isi kampanye lewat impor (pilih di kolom Kampanye) atau aturan awalan.").small().color(crate::tema::redup()));
                }
                DialogKp::Ubah { i, nm, jenis } => {
                    ui.horizontal(|ui| {
                        ui.label("Nama");
                        ui.text_edit_singleline(nm);
                    });
                    let c = &kp.list[*i];
                    if !c.turunan() {
                        jenis_ui(ui, jenis);
                    }
                }
                DialogKp::Gabung { pilih, nm } => {
                    lbl = "Gabung";
                    ui.label(RichText::new("Set gabungan berupa tautan: data tidak digandakan dan ikut berubah bila kampanye asal diperbarui.").small().color(crate::tema::redup()));
                    for (i, c) in kp.list.iter().enumerate() {
                        ui.checkbox(&mut pilih[i], format!("{} · {} lubang", c.nm, fn_(self.kp_jumlah.get(i).copied().unwrap_or(0))));
                    }
                    ui.horizontal(|ui| {
                        ui.label("Nama");
                        ui.add(egui::TextEdit::singleline(nm).hint_text("mis. Semua RC + DDH"));
                    });
                }
                DialogKp::Aturan { teks, terapkan } => {
                    ui.label(RichText::new("Satu baris per aturan: AWALAN = Nama kampanye. Dipakai saat impor bila file collar tidak punya kolom Campaign. Kampanye yang belum ada dibuat otomatis.").small().color(crate::tema::redup()));
                    ui.add(egui::TextEdit::multiline(teks).desired_rows(6).desired_width(f32::INFINITY).font(egui::TextStyle::Monospace).hint_text("PDH = Eksplorasi\nGC = GC\nRC26 = RC 2026"));
                    ui.checkbox(terapkan, "Terapkan juga ke data yang sudah ada");
                }
                DialogKp::Pindah { h, ket, pil, nm, jenis } => {
                    lbl = "Pindahkan";
                    ui.label(RichText::new(format!("{} lubang · {}", fn_(h.len()), ket)).small().color(crate::tema::redup()));
                    let dasar: Vec<&Kampanye> = kp.list.iter().filter(|c| !c.turunan()).collect();
                    let nm_pil = if pil == "+" { "+ Kampanye baru…".to_string() } else { kp.get(pil).map(|c| c.nm.clone()).unwrap_or_default() };
                    ui.horizontal(|ui| {
                        ui.label("Kampanye");
                        egui::ComboBox::from_id_salt("kppd").width(240.0).selected_text(nm_pil).show_ui(ui, |ui| {
                            for c in &dasar {
                                ui.selectable_value(pil, c.id.clone(), &c.nm);
                            }
                            ui.selectable_value(pil, "+".to_string(), "+ Kampanye baru…");
                        });
                    });
                    if pil == "+" {
                        ui.horizontal(|ui| {
                            ui.label("Nama");
                            ui.text_edit_singleline(nm);
                        });
                        jenis_ui(ui, jenis);
                    }
                }
                DialogKp::Turunan { nm, par, n } => {
                    lbl = "Buat kampanye";
                    let induk: Vec<&str> = par.iter().filter_map(|q| kp.get(q)).map(|c| c.nm.as_str()).collect();
                    ui.label(RichText::new(format!("{} lubang lolos filter. Kampanye baru berupa tautan ke {} dengan aturan filter ini: isinya ikut berubah bila data induk diperbarui. Nanti bisa dibekukan (❄).", fn_(*n), induk.join(" + "))).small());
                    ui.horizontal(|ui| {
                        ui.label("Nama");
                        ui.text_edit_singleline(nm);
                    });
                }
                DialogKp::Beku { i } => {
                    lbl = "Bekukan";
                    let c = &kp.list[*i];
                    ui.label(format!("Bekukan \"{}\"?\nIsinya menjadi daftar Hole_ID tetap ({} lubang) dan tidak lagi mengikuti filter / kampanye induk.", c.nm, fn_(self.kp_jumlah.get(*i).copied().unwrap_or(0))));
                }
                DialogKp::Hapus { i } => {
                    lbl = "Hapus";
                    let c = &kp.list[*i];
                    ui.label(format!("Hapus kampanye \"{}\"?{}", c.nm, if c.turunan() { "" } else { "\nLubangnya tidak dihapus: kembali ke kampanye bawaan menurut jenisnya." }));
                }
            }
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if ui.button("Batal").clicked() || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                    selesai = Some(false);
                }
                if ui.add(egui::Button::new(RichText::new(lbl).color(Color32::WHITE)).fill(Color32::from_rgb(0x17, 0x80, 0x6b))).clicked() {
                    selesai = Some(true);
                }
            });
        });
        match selesai {
            None => self.flt.dlg = Some(d),
            Some(false) => {}
            Some(true) => {
                // isian belum lengkap: dialog dibuka lagi oleh terapkan_dialog_kp
                self.terapkan_dialog_kp(d);
            }
        }
    }

    /// Jalankan dialog yang di-OK; `false` = isian tidak sah (dialog dibuka lagi).
    fn terapkan_dialog_kp(&mut self, d: DialogKp) -> bool {
        match d {
            DialogKp::Baru { nm, jenis } => match self.kp_baru(&nm, &jenis) {
                Some(i) => {
                    let n = self.proj.as_ref().map(|p| p.lap.kampanye.list[i].nm.clone()).unwrap_or_default();
                    self.kp_berubah(format!("✓ Kampanye {n} dibuat."));
                }
                None => {
                    self.flt.dlg = Some(DialogKp::Baru { nm, jenis });
                    return false;
                }
            },
            DialogKp::Ubah { i, nm, jenis } => {
                if nm.trim().is_empty() {
                    self.flt.dlg = Some(DialogKp::Ubah { i, nm, jenis });
                    return false;
                }
                let mut pindah = false;
                if let Some(k) = self.kp_mut() {
                    k.list[i].nm = nm.trim().into();
                    if !k.list[i].turunan() && k.list[i].jenis != jenis {
                        k.list[i].jenis = jenis.clone();
                        pindah = true;
                    }
                }
                if pindah {
                    // jenis lubang anggota ikut berubah (`pindah(anggotaList(c), c)`)
                    let h = self.anggota_ds(i);
                    let id = self.proj.as_ref().map(|p| p.lap.kampanye.list[i].id.clone()).unwrap_or_default();
                    self.pindah_ke(&h, Some((&id, &jenis)));
                }
                self.kp_berubah(String::new());
            }
            DialogKp::Gabung { pilih, nm } => {
                let Some(p) = self.proj.clone() else { return true };
                let kp = &p.lap.kampanye;
                let par: Vec<String> = kp.list.iter().zip(&pilih).filter(|(_, b)| **b).map(|(c, _)| c.id.clone()).collect();
                if par.len() < 2 {
                    rfd::MessageDialog::new().set_title("Gabung kampanye").set_description("Pilih minimal dua kampanye.").show();
                    self.flt.dlg = Some(DialogKp::Gabung { pilih, nm });
                    return false;
                }
                let nm = if nm.trim().is_empty() { par.iter().filter_map(|q| kp.get(q)).map(|c| c.nm.clone()).collect::<Vec<_>>().join(" + ") } else { nm.trim().to_string() };
                let jenis = kp.get(&par[0]).map(|c| c.jenis.clone()).unwrap_or_else(|| "GC".into());
                let Some(k) = self.kp_mut() else { return true };
                let id = format!("k{}", k.n);
                k.n += 1;
                let col = hx(saring::PAL[(k.list.len() - 1) % saring::PAL.len()]);
                let mentah = serde_json::json!({"id": id, "nm": nm, "jenis": jenis, "on": true, "par": par, "mrg": true});
                k.list.push(Kampanye { id, nm: nm.clone(), jenis, col, on: true, par: par.clone(), f: None, ids: None, mentah: Some(mentah) });
                self.kp_on.push(true);
                self.kp_berubah(String::new());
                let n = self.kp_jumlah.last().copied().unwrap_or(0);
                self.flt.pesan = format!("✓ Set gabungan {nm}: {} lubang dari {} kampanye.", crate::fmt_ribu(n), par.len());
            }
            DialogKp::Aturan { teks, terapkan } => {
                let re = regex::Regex::new(r"^\s*([^=]+?)\s*=\s*(.+?)\s*$").unwrap();
                let mut r = Vec::new();
                for ln in teks.lines() {
                    if let Some(m) = re.captures(ln) {
                        let (aw, nm) = (m[1].to_string(), m[2].to_string());
                        let jenis = if regex::Regex::new(r"(?i)eks|expl|res|def|inf").unwrap().is_match(&nm) { "EKS" } else { "GC" };
                        if let Some(i) = self.kp_baru(&nm, jenis) {
                            let id = self.proj.as_ref().map(|p| p.lap.kampanye.list[i].id.clone()).unwrap_or_default();
                            r.push((aw, id));
                        }
                    }
                }
                let n = r.len();
                if let Some(k) = self.kp_mut() {
                    k.atur = r.clone();
                }
                // "Terapkan juga ke data yang sudah ada": lubang yang kampanye dasarnya beda dipindah
                let mut np = 0;
                if terapkan {
                    let Some(p) = self.proj.clone() else { return true };
                    let kp = &p.lap.kampanye;
                    let mut per: Vec<(String, Vec<(usize, String)>)> = Vec::new();
                    for (h, i) in self.lubang_aktif_ds() {
                        let up = h.id.to_uppercase();
                        let Some((_, k)) = r.iter().find(|(aw, _)| up.starts_with(&aw.to_uppercase())) else { continue };
                        if kp.dasar(h).is_some_and(|c| c.id == *k) {
                            continue;
                        }
                        match per.iter_mut().find(|x| x.0 == *k) {
                            Some(x) => x.1.push((i, h.id.clone())),
                            None => per.push((k.clone(), vec![(i, h.id.clone())])),
                        }
                    }
                    for (k, h) in &per {
                        let jenis = kp.get(k).map(|c| c.jenis.clone()).unwrap_or_else(|| "GC".into());
                        np += h.len();
                        self.pindah_ke(h, Some((k, &jenis)));
                    }
                }
                self.kp_berubah(format!("✓ {n} aturan awalan disimpan{}.", if np > 0 { format!(" · {} lubang dipindah", crate::fmt_ribu(np)) } else { String::new() }));
            }
            DialogKp::Pindah { h, ket, pil, nm, jenis } => {
                let (id, jn) = if pil == "+" {
                    match self.kp_baru(&nm, &jenis) {
                        Some(i) => {
                            let c = &self.proj.as_ref().unwrap().lap.kampanye.list[i];
                            (c.id.clone(), c.jenis.clone())
                        }
                        None => {
                            self.flt.dlg = Some(DialogKp::Pindah { h, ket, pil, nm, jenis });
                            return false;
                        }
                    }
                } else {
                    match self.proj.as_ref().and_then(|p| p.lap.kampanye.get(&pil)) {
                        Some(c) => (c.id.clone(), c.jenis.clone()),
                        None => return true,
                    }
                };
                self.pindah_ke(&h, Some((&id, &jn)));
                self.bor.kp_tak.clear();
                let nmk = self.proj.as_ref().and_then(|p| p.lap.kampanye.get(&id)).map(|c| c.nm.clone()).unwrap_or_default();
                let m = format!("✓ {} lubang dipindah ke kampanye {nmk}.", crate::fmt_ribu(h.len()));
                self.pesan = m.clone();
                self.kp_berubah(m);
            }
            DialogKp::Turunan { nm, par, n } => {
                if nm.trim().is_empty() {
                    self.flt.dlg = Some(DialogKp::Turunan { nm, par, n });
                    return false;
                }
                let fl = self.fl.clone();
                let Some(k) = self.kp_mut() else { return true };
                let id = format!("k{}", k.n);
                k.n += 1;
                let col = hx(saring::PAL[(k.list.len() - 1) % saring::PAL.len()]);
                let c = saring::kampanye_turunan(&fl, k, nm.trim(), id, par, col);
                k.list.push(c);
                self.kp_on.push(true);
                self.kp_berubah(format!("✓ Kampanye turunan {} dibuat ({} lubang). Filter masih aktif; klik Reset filter untuk melihat semua lubang lagi.", nm.trim(), crate::fmt_ribu(n)));
            }
            DialogKp::Beku { i } => {
                let Some(p) = self.proj.clone() else { return true };
                let ids: Vec<String> = {
                    let kp = &p.lap.kampanye;
                    let c = &kp.list[i];
                    self.semua_lubang().iter().filter(|h| kp.anggota(c, h, 0)).map(|h| h.id.clone()).collect()
                };
                let Some(k) = self.kp_mut() else { return true };
                let c = &mut k.list[i];
                c.ids = Some(ids.iter().cloned().collect());
                c.par.clear();
                c.f = None;
                let mut m = match c.mentah.take() {
                    Some(serde_json::Value::Object(m)) => m,
                    _ => serde_json::Map::new(),
                };
                for x in ["par", "f", "mrg"] {
                    m.remove(x);
                }
                m.insert("ids".into(), ids.into());
                c.mentah = Some(serde_json::Value::Object(m));
                let nm = c.nm.clone();
                self.kp_berubah(format!("✓ {nm} dibekukan."));
            }
            DialogKp::Hapus { i } => {
                let dasar = self.proj.as_ref().is_some_and(|p| !p.lap.kampanye.list[i].turunan());
                if dasar {
                    let h = self.anggota_ds(i);
                    self.pindah_ke(&h, None);
                }
                let mut on = self.kp_on.clone();
                let Some(k) = self.kp_mut() else { return true };
                let id = k.list.remove(i).id;
                if i < on.len() {
                    on.remove(i);
                }
                // kampanye turunan kehilangan induk ini; yang tidak punya induk lagi ikut dihapus
                let mut x = 0;
                while x < k.list.len() {
                    let c = &mut k.list[x];
                    if !c.par.is_empty() {
                        c.par.retain(|q| *q != id);
                        if let Some(serde_json::Value::Object(m)) = c.mentah.as_mut() {
                            m.insert("par".into(), c.par.clone().into());
                        }
                        if c.par.is_empty() {
                            k.list.remove(x);
                            if x < on.len() {
                                on.remove(x);
                            }
                            continue;
                        }
                    }
                    x += 1;
                }
                k.atur.retain(|(_, q)| *q != id);
                self.kp_on = on;
                if self.fl.kp == id {
                    self.fl.kp.clear();
                    self.flt.edit.kp.clear();
                }
                self.kp_berubah("Kampanye dihapus.".into());
            }
        }
        true
    }
}

/// `uraian(c)`: keterangan baris kampanye.
fn uraian(kp: &oreworks::lapangan::SetKampanye, c: &Kampanye) -> String {
    if let Some(ids) = &c.ids {
        return format!("beku · daftar {} Hole_ID", crate::fmt_ribu(ids.len()));
    }
    if c.par.is_empty() {
        return if c.jenis == "EKS" { "Eksplorasi".into() } else { "GC".into() };
    }
    let mut t = Vec::new();
    if let Some(f) = &c.f {
        if !f.id.is_empty() {
            t.push(format!("Hole_ID berisi {}", f.id));
        }
        if !f.bench.is_empty() {
            t.push(format!("bench {}", f.bench));
        }
        if f.rl0.is_some() || f.rl1.is_some() {
            let s = |x: Option<f64>| x.map(|v| v.to_string()).unwrap_or_else(|| "…".into());
            t.push(format!("RL {}–{}", s(f.rl0), s(f.rl1)));
        }
        if let Some(o) = f.ore {
            t.push(format!("{} ore (Au ≥ {}{})", if o { "ada" } else { "tanpa" }, f.cut.unwrap_or(kp.cw_cut), f.len.filter(|x| *x > 0.0).map(|l| format!(", ≥ {l} m")).unwrap_or_default()));
        }
    }
    let mrg = c.mentah.as_ref().and_then(|m| m.get("mrg")).and_then(|v| v.as_bool()).unwrap_or(false);
    let induk: Vec<String> = c.par.iter().map(|q| kp.get(q).map(|x| x.nm.clone()).unwrap_or_else(|| "?".into())).collect();
    format!("{}{}{}", if mrg { "gabungan: " } else { "tautan: " }, induk.join(" + "), if t.is_empty() { String::new() } else { format!(" · {}", t.join(" · ")) })
}

fn cw_s(cw: &serde_json::Value, k: &str) -> String {
    match cw.get(k) {
        Some(serde_json::Value::String(s)) => s.clone(),
        Some(v) if !v.is_null() => v.to_string(),
        _ => String::new(),
    }
}
