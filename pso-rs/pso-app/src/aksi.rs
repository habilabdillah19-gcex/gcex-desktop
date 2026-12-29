//! Aksi aplikasi: berkas, proyek, optimasi di thread latar, ekspor, pintasan papan ketik.
use crate::*;
use eframe::egui::{self, Key, Modifiers};
use pso_core::sesi::{tanggal_surpac, Jenis, Sesi};

pub fn sekarang_iso() -> String {
    let d = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64);
    let (s, ms) = (d.div_euclid(1000), d.rem_euclid(1000));
    let hari = s.div_euclid(86400);
    let z = hari + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let dd = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
    let r = s.rem_euclid(86400);
    format!("{y:04}-{m:02}-{dd:02}T{:02}:{:02}:{:02}.{ms:03}Z", r / 3600, (r % 3600) / 60, r % 60)
}
pub fn tanggal_sekarang() -> String {
    tanggal_surpac(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64))
}

impl App {
    pub fn catat_status(&mut self, t: impl Into<String>, j: Jenis) { self.s.set_status(t, j); }

    // ---------- optimasi ----------
    pub fn jalankan(&mut self, ctx: &egui::Context) {
        if self.sibuk() { return; }
        // validasi isian (min/maks) seperti `input:invalid`
        if let Some(l) = self.isian_tak_valid() {
            let m = format!("Isian \"{l}\" di luar batas yang diizinkan.");
            self.catat_status(m, Jenis::Galat);
            return;
        }
        self.digit = None;
        let kerja = self.s.klon_kerja();
        let (tx, rx) = channel();
        let c2 = ctx.clone();
        self.kerja = Some(Kerja { rx, teks: self.dwi("Menjalankan optimasi…", "Running optimization…"), f: 0.02 });
        self.catat_status("Menjalankan optimasi…", Jenis::Jalan);
        std::thread::spawn(move || {
            let txp = tx.clone();
            let cp = c2.clone();
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                Sesi::kerja_penuh(kerja, &|t, f| { let _ = txp.send(Pesan::Progres(t.to_string(), f)); cp.request_repaint(); })
            }));
            let r = r.unwrap_or_else(|_| Err("Mesin optimasi berhenti karena galat internal.".to_string()));
            let _ = tx.send(Pesan::Selesai(r));
            c2.request_repaint();
        });
    }

    fn isian_tak_valid(&self) -> Option<String> {
        for g in &self.s.skema {
            for it in &g.item {
                if it.tipe != "angka" || !it.terlihat(&self.s.nilai) { continue; }
                let v = self.s.f(&it.id);
                if !v.is_finite() || it.min.is_some_and(|m| v < m) || it.maks.is_some_and(|m| v > m) { return Some(it.label.clone()); }
            }
        }
        None
    }

    pub fn terima_kerja(&mut self, ctx: &egui::Context) {
        let mut selesai: Option<Result<Sesi, String>> = None;
        if let Some(k) = &mut self.kerja {
            while let Ok(p) = k.rx.try_recv() {
                match p { Pesan::Progres(t, f) => { k.teks = t; k.f = f; } Pesan::Selesai(r) => { selesai = Some(r); } }
            }
        }
        if let Some(r) = selesai {
            self.kerja = None;
            match r {
                Ok(k) => {
                    let baru_model = self.s.model.is_none() || !self.s.model_valid;
                    self.s.terima_kerja(k);
                    if baru_model { self.sesuaikan_posisi(); }
                    self.cache3 = None;
                    self.belum_simpan = true;
                    if self.s.hasil.as_ref().is_some_and(|h| !h.k.shell.is_empty()) { self.tab_kanan = TabKanan::Data; }
                }
                Err(e) => { self.catat_status(e.clone(), Jenis::Galat); self.s.catat(format!("Galat: {e}")); }
            }
            ctx.request_repaint();
        } else if let Some(k) = &self.kerja {
            let t = k.teks.clone();
            self.s.status = (format!("{t}…"), Jenis::Jalan);
        }
    }

    // ---------- proyek ----------
    pub fn baru_proyek(&mut self) {
        self.s.reset();
        self.s.catat("Pit Shell Optimization siap.");
        self.path_proyek = None; self.digit = None; self.belum_simpan = false; self.grup = "Sumber & grid block model".into();
        self.s.model = None; self.cache3 = None; self.sesuaikan_posisi();
    }
    pub fn buka_proyek_dialog(&mut self) {
        let Some(p) = rfd::FileDialog::new().set_title(self.dwi("Buka proyek", "Open project")).add_filter("Pit Shell Optimization (.owproj)", &["owproj"]).pick_file() else { return };
        self.buka_proyek(p);
    }
    pub fn buka_proyek(&mut self, p: PathBuf) {
        match self.s.buka_proyek(&p) {
            Ok(()) => {
                self.path_proyek = Some(p); self.belum_simpan = false; self.digit = None;
                self.sesuaikan_posisi();
                if self.s.hasil.as_ref().is_some_and(|h| !h.k.shell.is_empty()) { self.tab_kanan = TabKanan::Data; }
            }
            Err(e) => { let m = format!("Proyek tidak bisa dibuka: {e}"); self.s.catat(m.clone()); self.catat_status(m, Jenis::Galat); }
        }
    }
    pub fn simpan_proyek(&mut self) {
        if self.naskah.is_some() { self.dialog_simpan(); return; }
        let p = match self.path_proyek.clone() { Some(p) => p, None => {
            let Some(p) = (match dialog_uji() { Some(v) => v.into_iter().next(), None => rfd::FileDialog::new().set_title(self.dwi("Simpan proyek", "Save project")).add_filter("Pit Shell Optimization (.owproj)", &["owproj"]).set_file_name(self.s.nama_berkas_proyek()).save_file() }) else { return };
            p } };
        self.tulis_proyek(p);
    }
    pub fn tulis_proyek(&mut self, p: PathBuf) {
        match self.s.simpan_proyek(&p, &sekarang_iso()) {
            Ok(()) => {
                let nm = p.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
                let kb = std::fs::metadata(&p).map_or(0.0, |m| m.len() as f64 / 1024.0);
                self.s.catat(format!("Proyek disimpan ke {nm} ({} KB).", pso_core::sesi::fmt_id(kb, 0)));
                self.catat_status(format!("Proyek disimpan: {nm}."), Jenis::Info);
                self.path_proyek = Some(p); self.belum_simpan = false;
            }
            Err(e) => { let m = format!("Proyek tidak bisa disimpan: {e}"); self.s.catat(m.clone()); self.catat_status(m, Jenis::Galat); }
        }
    }
    pub fn simpan_sebagai(&mut self) { self.nama_baru = self.s.nama_proyek(); self.dialog = Some(Dialog::Nama); }
    pub fn simpan_sebagai_lanjut(&mut self) {
        let n = self.nama_baru.trim().to_string();
        if n.is_empty() { return; }
        self.s.nilai.insert("namaProyek".into(), n.into());
        let Some(p) = rfd::FileDialog::new().set_title(self.dwi("Simpan proyek sebagai", "Save project as")).add_filter("Pit Shell Optimization (.owproj)", &["owproj"]).set_file_name(self.s.nama_berkas_proyek()).save_file() else { return };
        self.tulis_proyek(p);
    }
    pub fn muat_parameter(&mut self) {
        let Some(p) = rfd::FileDialog::new().add_filter("JSON", &["json"]).pick_file() else { return };
        let nm = p.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        match std::fs::read_to_string(&p).map_err(|e| e.to_string()).and_then(|t| self.s.muat_parameter(&t, &nm)) {
            Ok(()) => { self.s.hitung_npv(); self.belum_simpan = true; }
            Err(e) => { let m = format!("Berkas parameter tidak bisa dibaca: {e}"); self.s.catat(m.clone()); self.catat_status(m, Jenis::Galat); }
        }
    }
    pub fn simpan_parameter(&mut self) {
        let Some(p) = rfd::FileDialog::new().add_filter("JSON", &["json"]).set_file_name("PSO_parameter.json").save_file() else { return };
        if let Err(e) = std::fs::write(&p, self.s.parameter_json()) { self.catat_status(e.to_string(), Jenis::Galat); }
    }

    // ---------- impor berkas ----------
    /// Pilihan yang dibutuhkan berkas `id` (sama dengan `PRASYARAT_IMPOR` HTML): sumber data, mode topografi / pit, vein.
    pub fn prasyarat_impor(id: &str) -> Vec<(&'static str, &'static str)> {
        match id {
            "csvBM" => vec![("sumber", "csv")],
            "dtmTopo" => vec![("modeTopo", "dtm")],
            "dtmPit" => vec![("modePit", "dtm")],
            "strKoridor" => vec![("sumber", "proyek"), ("veinAktif", "ya")],
            _ if ["collar", "survey", "assay", "wf"].iter().any(|a| id.strip_prefix(a).is_some_and(|r| r == "GC" || r == "EXP")) => vec![("sumber", "proyek")],
            _ => vec![],
        }
    }
    /// Impor dari menu Data: pilihan yang dibutuhkan disesuaikan dulu, lalu dialog berkas dibuka. Ganti sumber data meminta
    /// konfirmasi karena block model dibangun ulang (dulu: galat "Berkas ini tidak dipakai pada pilihan sekarang").
    pub fn impor_menu(&mut self, id: &str) {
        let butuh = Self::prasyarat_impor(id);
        if butuh.iter().any(|(k, v)| *k == "sumber" && self.s.s("sumber") != *v) { self.dialog = Some(Dialog::Konfirmasi(Tunda::Impor(id.into()))); return; }
        self.impor_lanjut(id);
    }
    pub fn impor_lanjut(&mut self, id: &str) {
        let beda: Vec<(&str, &str)> = Self::prasyarat_impor(id).into_iter().filter(|(k, v)| self.s.s(k) != *v).collect();
        if !beda.is_empty() {
            for (k, v) in &beda { self.s.nilai.insert((*k).into(), (*v).into()); }
            self.s.rapikan_pilihan(); self.s.model_kotor(); self.belum_simpan = true;
            self.s.catat(format!("Pengaturan disesuaikan untuk impor: {}.", beda.iter().map(|(k, v)| format!("{k} = {v}")).collect::<Vec<_>>().join(", ")));
        }
        if let Some(g) = self.s.skema.iter().find(|g| g.item.iter().any(|i| i.id == id)).map(|g| g.grup.clone()) { self.pilih_grup(&g, Some(id)); }
        self.impor(id);
    }
    pub fn impor(&mut self, id: &str) {
        let Some(b) = self.s.skema.iter().flat_map(|g| g.item.iter().map(move |i| (g, i))).find(|(_, i)| i.id == id).map(|(g, i)| (g.grup.clone(), i.clone())) else { return };
        let (grup, it) = b;
        if !it.terlihat(&self.s.nilai) {
            let m = format!("Berkas ini tidak dipakai pada pilihan sekarang. Periksa parameter {grup} (mis. sumber data atau mode).");
            self.catat_status(m, Jenis::Galat);
            self.grup = grup.clone(); self.simpul = format!("grup:{grup}"); self.tab_kanan = TabKanan::Prop;
            return;
        }
        // demo berkursor: popup di dalam aplikasi berisi berkas latihan, dialog sistem tidak dibuka
        if self.naskah.is_some() { self.dialog_impor(id, self.t(&it.label), it.tipe == "berkas-multi"); return; }
        let ext: Vec<String> = if it.terima.is_empty() { vec!["csv".into(), "txt".into()] } else { it.terima.split(',').map(|e| e.trim_start_matches('.').to_string()).collect() };
        let ext: Vec<&str> = if id == "wfGC" || id == "wfEXP" || id == "dtmTopo" || id == "dtmPit" { vec!["str", "dtm"] } else if id == "strKoridor" || id == "strWilayah" { vec!["str"] } else { ext.iter().map(|s| s.as_str()).collect() };
        let mut d = rfd::FileDialog::new().set_title(self.t(&it.label)).add_filter("Berkas", &ext);
        d = d.set_directory(std::env::current_dir().unwrap_or_default());
        let multi = it.tipe == "berkas-multi";
        let paths: Vec<PathBuf> = dialog_uji().unwrap_or_else(|| if multi { d.pick_files().unwrap_or_default() } else { d.pick_file().into_iter().collect() });
        self.muat_berkas_jalur(id, paths);
    }
    pub fn muat_berkas_jalur(&mut self, id: &str, paths: Vec<PathBuf>) {
        if paths.is_empty() { return; }
        let mut files = vec![];
        for p in &paths {
            match std::fs::read(p) {
                Ok(u) => files.push((p.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default(), u)),
                Err(e) => { self.catat_status(format!("{}: {e}", p.display()), Jenis::Galat); return; }
            }
        }
        self.pasang_berkas(id, files);
    }
    pub fn pasang_berkas(&mut self, id: &str, files: Vec<(String, Vec<u8>)>) {
        match self.s.set_berkas(id, files) {
            Ok(()) => { self.belum_simpan = true; self.cache3 = None; }
            Err(e) => { self.catat_status(e.clone(), Jenis::Galat); self.s.catat(format!("Galat: {e}")); }
        }
    }

    // ---------- ekspor ----------
    pub fn simpan_hasil_ekspor(&mut self, r: Result<Vec<(String, Vec<u8>)>, String>) {
        match r {
            Err(e) => self.catat_status(e, Jenis::Galat),
            Ok(files) if files.is_empty() => {}
            // demo langsung: berkas disiapkan di memori saja, tidak ada yang ditulis
            Ok(files) if self.naskah.is_some() => {
                let nm = files.iter().map(|f| f.0.as_str()).collect::<Vec<_>>().join(" + ");
                let kb = files.iter().map(|f| f.1.len()).sum::<usize>() / 1024;
                self.dialog_ekspor(format!("{nm} ({kb} KB)"));
            }
            Ok(files) => {
                let tulis = |dir: &std::path::Path, files: &[(String, Vec<u8>)]| -> Result<(), String> { for (n, u) in files { std::fs::write(dir.join(n), u).map_err(|e| format!("{n}: {e}"))?; } Ok(()) };
                if files.len() == 1 {
                    let Some(p) = (match dialog_uji() { Some(v) => v.into_iter().next().map(|d| d.join(&files[0].0)), None => rfd::FileDialog::new().set_file_name(files[0].0.clone()).save_file() }) else { return };
                    if let Err(e) = std::fs::write(&p, &files[0].1) { self.catat_status(e.to_string(), Jenis::Galat); }
                } else {
                    let Some(dir) = (match dialog_uji() { Some(v) => v.into_iter().next(), None => rfd::FileDialog::new().set_title(self.dwi("Pilih folder tujuan ekspor", "Choose the export folder")).pick_folder() }) else { return };
                    if let Err(e) = tulis(&dir, &files) { self.catat_status(e, Jenis::Galat); }
                }
            }
        }
    }
    pub fn e_str(&mut self) { let t = tanggal_sekarang(); let r = self.s.ekspor_str(&t); self.simpan_hasil_ekspor(r); }
    pub fn e_outline(&mut self) { let t = tanggal_sekarang(); let r = self.s.ekspor_outline(&t); self.simpan_hasil_ekspor(r); }
    pub fn e_blok(&mut self) { let r = self.s.ekspor_blok(); self.simpan_hasil_ekspor(r); }
    pub fn e_mdl(&mut self) { let r = self.s.ekspor_mdl(); self.simpan_hasil_ekspor(r); }
    pub fn e_ringkas(&mut self) { let r = self.s.ekspor_ringkas(); self.simpan_hasil_ekspor(r); }
    pub fn e_wilayah(&mut self) { let t = tanggal_sekarang(); let r = self.s.ekspor_wilayah(&t); if r.is_err() { self.catat_status("Belum ada wilayah untuk diekspor.", Jenis::Galat); } else { self.simpan_hasil_ekspor(r); } }
    /// Grup tampil bila punya isian pada pilihan sekarang (Proyek selalu).
    pub fn grup_tampil(&self, g: &str) -> bool { g == "Proyek" || self.s.skema.iter().any(|x| x.grup == g && x.item.iter().any(|b| b.terlihat(&self.s.nilai))) }
    pub fn ada_hasil(&self) -> bool { self.s.hasil.as_ref().is_some_and(|h| !h.k.shell.is_empty()) }

    // ---------- wilayah ----------
    pub fn alat_wilayah(&mut self, a: AlatPeta) {
        self.digit = None; self.seret_rect = None;
        self.alat = if self.alat == a { AlatPeta::Geser } else { a };
        if self.alat == AlatPeta::Poligon {
            self.digit = Some(Digit { p: vec![], klik: None });
            if !matches!(self.vp, Vp::Peta | Vp::Bagi) { self.vp = Vp::Peta; }
            self.catat_status("Digitasi poligon: klik titik di peta; klik ganda atau Enter menutup, Backspace hapus titik terakhir, Esc batal.", Jenis::Info);
        }
    }
    pub fn digit_tutup(&mut self) {
        let Some(d) = &self.digit else { return };
        let p = d.p.clone();
        match self.s.set_wilayah_poligon(p) {
            Ok(()) => { self.digit = None; self.alat = AlatPeta::Geser; self.belum_simpan = true; self.cache3 = None; }
            Err(e) => self.catat_status(e, Jenis::Galat),
        }
    }

    // ---------- pintasan ----------
    pub fn pintasan(&mut self, ctx: &egui::Context) {
        let ctrl = Modifiers::COMMAND;
        let shift = Modifiers::COMMAND | Modifiers::SHIFT;
        if ctx.input_mut(|i| i.consume_key(shift, Key::S)) { self.simpan_sebagai(); }
        if ctx.input_mut(|i| i.consume_key(shift, Key::B)) { self.kanan = !self.kanan; }
        if ctx.input_mut(|i| i.consume_key(shift, Key::F)) { self.presentasi = !self.presentasi; }
        if ctx.input_mut(|i| i.consume_key(ctrl, Key::B)) { self.kiri = !self.kiri; }
        if ctx.input_mut(|i| i.consume_key(ctrl, Key::S)) { self.simpan_proyek(); }
        if ctx.input_mut(|i| i.consume_key(ctrl, Key::O)) { self.buka_proyek_dialog(); }
        if ctx.input_mut(|i| i.consume_key(ctrl, Key::N)) { self.dialog = Some(Dialog::Konfirmasi(Tunda::Baru)); }
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::F5)) { self.jalankan(ctx); }
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::F1)) { self.dialog = Some(Dialog::Panduan); }
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::F11)) { self.layar_penuh = !self.layar_penuh; ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(self.layar_penuh)); }
        for (n, k) in [Key::Num1, Key::Num2, Key::Num3, Key::Num4, Key::Num5, Key::Num6, Key::Num7].into_iter().enumerate() {
            if ctx.input_mut(|i| i.consume_key(ctrl, k)) { self.vp = [Vp::Bagi, Vp::Peta, Vp::Penampang, Vp::Grafik, Vp::Log, Vp::D3, Vp::Sens][n]; }
        }
        if self.demo.is_none() && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            if self.digit.is_some() || self.alat != AlatPeta::Geser { self.digit = None; self.alat = AlatPeta::Geser; self.seret_rect = None; self.catat_status("Digitasi poligon dibatalkan.", Jenis::Info); }
            else if self.presentasi && self.demo.is_none() { self.presentasi = false; }
            else if self.dialog.is_some() { self.dialog = None; }
        }
        if self.digit.is_some() && !ctx.egui_wants_keyboard_input() {
            if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter)) { self.digit_tutup(); }
            if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Backspace)) { if let Some(d) = &mut self.digit { d.p.pop(); } }
        }
        // berkas dijatuhkan: .owproj dibuka, lainnya diabaikan
        let jatuh: Vec<PathBuf> = ctx.input(|i| i.raw.dropped_files.iter().map(|f| f.path().to_path_buf()).filter(|p| !p.as_os_str().is_empty()).collect());
        if let Some(p) = jatuh.into_iter().find(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("owproj"))) { self.buka_proyek(p); }
    }
}

/// Hanya di build uji (perekam video / uji UI): jawaban dialog berkas dari antrean (kosong = dibatalkan), tidak pernah membuka
/// jendela sistem. Exe rilis selalu `None` -> dialog rfd biasa.
#[cfg(test)]
thread_local! { pub static JAWAB_DIALOG: std::cell::RefCell<std::collections::VecDeque<Vec<PathBuf>>> = Default::default(); }
fn dialog_uji() -> Option<Vec<PathBuf>> {
    #[cfg(test)]
    { return Some(JAWAB_DIALOG.with(|q| q.borrow_mut().pop_front()).unwrap_or_default()); }
    #[cfg(not(test))]
    None
}
