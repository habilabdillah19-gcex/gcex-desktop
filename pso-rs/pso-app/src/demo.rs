//! Demo terpandu: simulasi skrip pada model sintetis bawaan (tanpa berkas pengguna). Kartu penjelasan di bawah, kecepatan 1×/2×/4×.
use crate::*;
use eframe::egui::{self, RichText};
use std::time::Instant;

pub struct Demo { pub langkah: usize, pub mulai: Instant, pub jeda: bool, pub laju: f64, pub masuk: bool, pub tema_awal: tema::Tema, pub presentasi_awal: bool }

pub struct Langkah { pub judul: &'static str, pub teks: &'static str, pub detik: f64 }

pub const LANGKAH: [Langkah; 10] = [
    Langkah { judul: "Selamat datang", teks: "Demo ini menjalankan alur lengkap pada model sintetis fiktif: parameter, optimasi pit shell, peta level, penampang, 3D, NPV dan ekspor.", detik: 5.0 },
    Langkah { judul: "Block model", teks: "Model dibangun dari parameter grid. Peta level (atas) dan penampang (bawah) menampilkan topografi dan kadar.", detik: 5.0 },
    Langkah { judul: "Parameter ekonomi", teks: "Harga logam, recovery, biaya tambang dan proses menentukan nilai tiap blok; sudut lereng menentukan geometri pit.", detik: 5.0 },
    Langkah { judul: "Menjalankan optimasi", teks: "Max-closure / min-cut (Dinic) menghitung rangkaian shell dari revenue factor berbeda.", detik: 3.0 },
    Langkah { judul: "Grafik shell", teks: "Setiap batang adalah satu shell: ore dan waste (kt) dengan nilai dasar. Klik batang untuk memilih shell.", detik: 5.0 },
    Langkah { judul: "Peta level", teks: "Garis kuning adalah crest shell terpilih; warna menunjukkan kedalaman shell.", detik: 5.0 },
    Langkah { judul: "Penampang", teks: "Penampang E–W memperlihatkan blok tergali (gelap) terhadap topografi dan kadar yang tersisa.", detik: 5.0 },
    Langkah { judul: "Tampilan 3D", teks: "Topografi, pit dan permukaan shell diproyeksikan 3D; seret untuk memutar, gulir untuk zoom.", detik: 6.0 },
    Langkah { judul: "NPV & sensitivitas", teks: "Jadwal produksi menghasilkan NPV terbaik / terburuk; tornado memperlihatkan variabel yang paling berpengaruh.", detik: 6.0 },
    Langkah { judul: "Ekspor", teks: "Shell terpilih dapat diekspor ke STR+DTM Surpac, outline, blok CSV, .mdl dan ringkasan. Demo selesai.", detik: 5.0 },
];

impl App {
    pub fn mulai_demo(&mut self, _ctx: &egui::Context) {
        if self.demo.is_some() || self.sibuk() { return; }
        self.demo = Some(Demo { langkah: 0, mulai: Instant::now(), jeda: false, laju: 1.0, masuk: false, tema_awal: self.tema, presentasi_awal: self.presentasi });
    }
    pub fn demo_selesai(&mut self) {
        if let Some(d) = self.demo.take() { self.presentasi = d.presentasi_awal; }
    }

    fn demo_masuk(&mut self, ctx: &egui::Context, i: usize) {
        match i {
            0 => { self.baru_proyek(); self.presentasi = true; self.kiri = true; self.kanan = true; self.vp = Vp::Bagi; }
            1 => { self.vp = Vp::Bagi; self.lap = Lapisan::Kadar; }
            2 => { self.presentasi = false; self.kanan = true; self.tab_kanan = TabKanan::Prop; self.grup = "Ekonomi".into(); self.simpul = "grup:Ekonomi".into(); }
            3 => { self.jalankan(ctx); }
            4 => { self.vp = Vp::Grafik; self.tab_kanan = TabKanan::Data; self.demo_pilih_terbaik(); }
            5 => { self.vp = Vp::Peta; self.lap = Lapisan::Shell; }
            6 => { self.vp = Vp::Penampang; }
            7 => { self.vp = Vp::D3; self.l3_shell = true; self.l3_topo = true; self.cache3 = None; }
            8 => { self.vp = Vp::Sens; }
            _ => { self.vp = Vp::Bagi; self.tab_kanan = TabKanan::Data; }
        }
    }

    fn demo_pilih_terbaik(&mut self) {
        let Some(h) = &self.s.hasil else { return };
        let b = h.k.shell.iter().enumerate().max_by(|a, c| a.1.st.nilai_dasar.partial_cmp(&c.1.st.nilai_dasar).unwrap_or(std::cmp::Ordering::Equal)).map(|x| x.0);
        if let Some(x) = b { self.pilih_shell(x); }
    }

    pub fn demo_langkah(&mut self, ctx: &egui::Context) {
        let Some(d) = &self.demo else { return };
        if self.sibuk() { return; }
        let (i, masuk, jeda, laju, dur) = (d.langkah, d.masuk, d.jeda, d.laju, LANGKAH.get(d.langkah).map_or(0.0, |l| l.detik));
        if !masuk {
            if let Some(d) = &mut self.demo { d.masuk = true; d.mulai = Instant::now(); }
            self.demo_masuk(ctx, i);
            if i == 3 { if let Some(d) = &mut self.demo { d.mulai = Instant::now(); } }
            return;
        }
        if jeda { if let Some(d) = &mut self.demo { d.mulai = Instant::now() - std::time::Duration::from_secs_f64(0.0); } return; }
        let lewat = self.demo.as_ref().map_or(0.0, |d| d.mulai.elapsed().as_secs_f64());
        if lewat * laju >= dur {
            if i + 1 >= LANGKAH.len() { self.demo_selesai(); } else if let Some(d) = &mut self.demo { d.langkah += 1; d.masuk = false; }
        }
    }

    pub fn kartu_demo(&mut self, ctx: &egui::Context) {
        let Some(d) = &self.demo else { return };
        let (i, jeda, laju) = (d.langkah, d.jeda, d.laju);
        let l = &LANGKAH[i.min(LANGKAH.len() - 1)];
        let w = self.w();
        let (mut jd, mut lw, mut hn) = (jeda, laju, false);
        let mut maju = false;
        egui::Area::new(egui::Id::new("kartu_demo")).anchor(egui::Align2::CENTER_BOTTOM, [0.0, -40.0]).order(egui::Order::Foreground).show(ctx, |ui| {
            egui::Frame::popup(ui.style()).fill(w.kotak).stroke(egui::Stroke::new(1.5, w.aksen)).inner_margin(12).show(ui, |ui| {
                ui.set_max_width(560.0);
                ui.label(RichText::new(format!("{} {}/{} — {}", self.t("Demo"), i + 1, LANGKAH.len(), self.t(l.judul))).strong().size(15.0));
                ui.label(self.t(l.teks));
                ui.add(egui::ProgressBar::new((i + 1) as f32 / LANGKAH.len() as f32).desired_height(4.0));
                ui.horizontal(|ui| {
                    if ui.button(if jd { "▶" } else { "⏸" }).clicked() { jd = !jd; }
                    if ui.button("⏭").on_hover_text(self.t("Lewati langkah")).clicked() { maju = true; }
                    if ui.button("−").clicked() { lw = (lw / 2.0).max(0.25); }
                    ui.label(format!("{lw}×"));
                    if ui.button("+").clicked() { lw = (lw * 2.0).min(8.0); }
                    if ui.button(format!("■ {}", self.t("Berhenti"))).clicked() { hn = true; }
                });
            });
        });
        if hn { self.demo_selesai(); return; }
        if let Some(d) = &mut self.demo {
            d.jeda = jd; d.laju = lw;
            if maju { if d.langkah + 1 >= LANGKAH.len() { self.demo_selesai(); return; } d.langkah += 1; d.masuk = false; }
        }
    }
}
