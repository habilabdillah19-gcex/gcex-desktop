//! Dialog **Permukaan → Gabung topografi (periode)…** (port `sfGabungDialog` HTML): centang topografi
//! yang digabung, isi tanggal survei, penyangga di tepi data baru → `oreworks::gabung::gabung`.

use crate::{tema, App, Kunci, Pilihan};
use eframe::egui;
use oreworks::model::{JenisPermukaan, Permukaan};
use serde_json::json;
use std::sync::Arc;

pub struct DialogGabung {
    pub buka: bool,
    /// (indeks permukaan, dicentang, tanggal survei YYYY-MM-DD)
    baris: Vec<(usize, bool, String)>,
    buf: f64,
}

impl Default for DialogGabung {
    fn default() -> Self {
        DialogGabung { buka: false, baris: Vec::new(), buf: 1.5 }
    }
}

impl DialogGabung {
    /// Urutan prioritas lama → baru (`urut()` HTML): tanggal terisi diurutkan, tanpa tanggal di belakang,
    /// selebihnya urutan impor.
    fn urut(&self) -> Vec<(usize, String)> {
        let mut s: Vec<(usize, String, usize)> = self.baris.iter().filter(|b| b.1).enumerate().map(|(k, b)| (b.0, b.2.trim().to_string(), k)).collect();
        s.sort_by(|a, b| {
            let (ta, tb) = (&a.1, &b.1);
            let c = if !ta.is_empty() && !tb.is_empty() { ta.cmp(tb) } else { std::cmp::Ordering::Equal };
            c.then(match (ta.is_empty(), tb.is_empty()) {
                (false, true) => std::cmp::Ordering::Less,
                (true, false) => std::cmp::Ordering::Greater,
                _ => std::cmp::Ordering::Equal,
            })
            .then(a.2.cmp(&b.2))
        });
        s.into_iter().map(|(i, t, _)| (i, t)).collect()
    }
}

impl App {
    pub(crate) fn buka_gabung(&mut self) {
        let Some(p) = &self.proj else { return };
        let t: Vec<usize> = (0..p.permukaan.len()).filter(|&i| p.permukaan[i].jenis == JenisPermukaan::Topo).collect();
        if t.len() < 2 {
            self.pesan = "Butuh minimal dua topografi (impor topografi tiap periode dulu).".into();
            rfd::MessageDialog::new().set_title("Gabung topografi").set_description(&self.pesan).show();
            return;
        }
        // tanggal yang sudah diisi sebelumnya dipertahankan
        let lama: std::collections::HashMap<usize, String> = self.gabung.baris.iter().map(|b| (b.0, b.2.clone())).collect();
        self.gabung.baris = t.into_iter().map(|i| (i, true, lama.get(&i).cloned().unwrap_or_default())).collect();
        self.gabung.buka = true;
    }

    pub(crate) fn jendela_gabung(&mut self, ctx: &egui::Context) {
        if !self.gabung.buka {
            return;
        }
        let Some(p) = self.proj.clone() else {
            self.gabung.buka = false;
            return;
        };
        let mut buka = true;
        let mut jalan = false;
        egui::Window::new("Gabung topografi (periode)").open(&mut buka).resizable(false).default_width(520.0).show(ctx, |ui| {
            ui.visuals_mut().override_text_color = Some(tema::teks());
            ui.label(
                egui::RichText::new(
                    "Centang topografi yang digabung dan isi tanggal survei. Bila bertampalan, data paling baru yang dipakai; area yang tidak di-update tetap dari periode lama. Tanggal kosong = urutan impor (yang diimpor belakangan dianggap lebih baru).",
                )
                .small()
                .color(tema::redup()),
            );
            ui.add_space(4.0);
            egui::Grid::new("gb_baris").num_columns(2).spacing([12.0, 4.0]).show(ui, |ui| {
                for b in self.gabung.baris.iter_mut() {
                    ui.checkbox(&mut b.1, &p.permukaan[b.0].nm);
                    ui.add(egui::TextEdit::singleline(&mut b.2).hint_text("YYYY-MM-DD").desired_width(110.0));
                    ui.end_row();
                }
            });
            ui.horizontal(|ui| {
                ui.label("Penyangga di tepi data baru");
                ui.add(egui::DragValue::new(&mut self.gabung.buf).range(0.0..=f64::MAX).speed(0.1).suffix(" m"));
            });
            let s = self.gabung.urut();
            if s.len() < 2 {
                ui.label(egui::RichText::new("Pilih minimal dua.").color(egui::Color32::from_rgb(0xc6, 0x28, 0x28)));
            } else {
                let t: Vec<String> = s.iter().map(|(i, tg)| format!("{}{}", p.permukaan[*i].nm, if tg.is_empty() { String::new() } else { format!(" ({tg})") })).collect();
                ui.label(egui::RichText::new(format!("Prioritas (lama → baru): {}", t.join(" → "))).small());
            }
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if ui.add_enabled(s.len() >= 2, egui::Button::new("Gabung")).clicked() {
                    jalan = true;
                }
                if ui.button("Batal").clicked() {
                    self.gabung.buka = false;
                }
            });
        });
        if !buka {
            self.gabung.buka = false;
        }
        if jalan {
            self.jalankan_gabung();
        }
    }

    fn jalankan_gabung(&mut self) {
        let s = self.gabung.urut();
        let buf = if self.gabung.buf.is_finite() { self.gabung.buf } else { 0.0 };
        let Some(arc) = self.proj.as_mut() else { return };
        let p = Arc::make_mut(arc);
        let list: Vec<&Permukaan> = s.iter().map(|(i, _)| &p.permukaan[*i]).collect();
        let g = match oreworks::gabung::gabung(&list, buf, p.origin) {
            Ok(g) => g,
            Err(e) => {
                self.pesan = format!("Gagal menggabung: {e:#}");
                rfd::MessageDialog::new().set_level(rfd::MessageLevel::Error).set_title("Gabung topografi").set_description(&self.pesan).show();
                self.gabung.buka = false;
                return;
            }
        };
        let nm = format!("Topo gabungan ({} periode)", list.len());
        let kt = if list.iter().any(|q| q.kt.as_ref().is_some_and(|k| k["on"] == true)) { json!({"on": true, "d": 0, "maxE": 0, "halus": 2, "auto": 2}) } else { json!({"on": false}) };
        let src: Vec<_> = s.iter().map(|(i, tg)| json!({"nm": p.permukaan[*i].nm, "tgl": tg})).collect();
        let st: Vec<_> = g.st.iter().map(|x| json!({"nm": x.nm, "dipakai": x.dipakai, "dibuang": x.dibuang})).collect();
        // ortofoto yang di-drape ke topografi sumber dipindah ke topo gabungan
        let nama_src: Vec<String> = s.iter().map(|(i, _)| p.permukaan[*i].nm.clone()).collect();
        let mut no = 0;
        for o in p.lap.orto.iter_mut() {
            if o.target != "flat" && nama_src.contains(&o.target) {
                o.target = nm.clone();
                no += 1;
            }
        }
        let gab = json!({"src": src, "buf": buf, "st": st, "orto": no});
        let mut s_baru = Permukaan {
            nm: nm.clone(),
            jenis: JenisPermukaan::Topo,
            on: true,
            warna: JenisPermukaan::Topo.warna(),
            opasitas: 0.7,
            warna_elev: false,
            max_e: 0.0,
            max_em: None,
            kt: Some(kt.clone()),
            tri: Some(g.tri.clone()),
            garis: g.garis,
            baru: None,
        };
        let mut j = serde_json::Map::new();
        for (k, v) in [
            ("nm", json!(nm)),
            ("kind", json!("topo")),
            ("on", json!(true)),
            ("col", json!("#b5c98e")),
            ("op", json!(0.7)),
            ("cm", json!("one")),
            ("maxE", json!(0)),
            ("kt", kt),
            ("gab", gab),
            ("tri", json!(g.tri)),
            ("L", oreworks::simpan::json_garis(&s_baru.garis)),
        ] {
            j.insert(k.into(), v);
        }
        s_baru.baru = Some(Arc::new(serde_json::Value::Object(j)));
        p.permukaan.push(s_baru);
        let n1 = p.permukaan.len();
        if let Some(c) = &self.cache {
            self.cache = Some(Arc::new(c.perluas(n1)));
        }
        for (i, _) in &s {
            self.on.insert(Kunci::Permukaan(*i), false);
        }
        self.on.insert(Kunci::Permukaan(n1 - 1), true);
        self.pilih = Pilihan::Objek(Kunci::Permukaan(n1 - 1));
        self.kotor = true;
        let ket: Vec<String> = g
            .st
            .iter()
            .map(|x| format!("{} {} titik dipakai{}", x.nm, x.dipakai, if x.dibuang > 0 { format!(", {} tertimpa data baru", x.dibuang) } else { String::new() }))
            .collect();
        self.pesan = format!(
            "✓ {nm}: {}. Topografi sumber disembunyikan (centang lagi bila perlu).{}",
            ket.join(" · "),
            if no > 0 { format!(" {no} ortofoto dipindah ke topo gabungan.") } else { String::new() }
        );
        self.gabung.buka = false;
    }
}
