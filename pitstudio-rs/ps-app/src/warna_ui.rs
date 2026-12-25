//! Tampilan → Warna topografi (a59) dan warna garis yang bisa diganti dari panel Lapisan / legenda sayatan (a95). Pilihan diingat
//! di `PitStudio_warna.json` di samping .exe; warna garis juga ikut di file project (`warna`, format HTML).
use super::*;
use ps_core::topowarna::{Skema, TopoWarna};
use serde_json::{Value, json};
use std::collections::BTreeMap;

/// `UWSTR` + `COL`: kunci, nama, warna bawaan string di 3D
pub const STRING: [(&str, &str, u32); 7] = [
    ("str:crest", "Crest (puncak lereng)", 0xc92a2a),
    ("str:toe", "Toe (kaki lereng)", 0x1f6feb),
    ("str:road", "Tepi jalan", 0xe8590c),
    ("str:floor", "Lantai pit", 0x2b8a3e),
    ("str:old", "Pit impor / pit lama", 0x7c8594),
    ("str:fin", "Batas pit final", 0x495057),
    ("str:ref", "Bentuk awal / acuan", 0x7048e8),
];
/// garis potong topografi (`day` di HTML), tidak bisa diganti
const POTONG_TOPO: u32 = 0x0b7285;

#[derive(Default)]
pub struct Warna {
    pub topo: TopoWarna,
    /// `UW`: hanya warna yang diganti pengguna
    garis: BTreeMap<String, u32>,
    /// jendela pemilih warna terbuka untuk kunci-kunci ini
    pilih: Option<(&'static str, Vec<String>)>,
}

fn berkas() -> Option<std::path::PathBuf> {
    std::env::current_exe().ok().map(|p| p.with_file_name("PitStudio_warna.json"))
}
fn teks(c: u32) -> String {
    format!("#{c:06x}")
}
/// `/^#[0-9a-f]{6}$/i`
fn baca(v: &Value) -> Option<u32> {
    let h = v.as_str()?.strip_prefix('#')?;
    (h.len() == 6 && h.bytes().all(|b| b.is_ascii_hexdigit())).then(|| u32::from_str_radix(h, 16).ok())?
}
fn baca_garis(v: &Value) -> BTreeMap<String, u32> {
    v.as_object().map(|o| o.iter().filter_map(|(k, v)| Some((k.clone(), baca(v)?))).collect()).unwrap_or_default()
}
fn ke_egui(c: u32) -> Color32 {
    Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, c as u8)
}
fn bawaan(k: &str) -> u32 {
    STRING.iter().find(|x| x.0 == k).map(|x| x.2).unwrap_or(if k.starts_with("say:tp:") { 0x2f9e44 } else if k == "say:fin" { 0x7048e8 } else { 0x1971c2 })
}
/// tombol warna; true bila berubah
fn tombol(ui: &mut egui::Ui, c: &mut u32) -> bool {
    let mut b = [(*c >> 16) as u8, (*c >> 8) as u8, *c as u8];
    let r = ui.color_edit_button_srgb(&mut b).changed();
    if r {
        *c = u32::from_be_bytes([0, b[0], b[1], b[2]]);
    }
    r
}

impl Warna {
    /// demo bab R: warna garis untuk sesi ini saja (tidak ditulis ke preferensi)
    pub(super) fn demo_garis(&mut self, w: &[(&str, u32)]) {
        self.garis.extend(w.iter().map(|q| (q.0.to_string(), q.1)));
    }
    pub fn muat() -> Warna {
        let v: Value = berkas().and_then(|f| std::fs::read_to_string(f).ok()).and_then(|t| serde_json::from_str(&t).ok()).unwrap_or(Value::Null);
        Warna { topo: Self::topo_dari(&v["psTopoCol"]), garis: baca_garis(&v["psWarna"]), pilih: None }
    }
    pub fn topo_dari(q: &Value) -> TopoWarna {
        let d = TopoWarna::default();
        let f = |k: &str, a: f64, lo: f64, hi: f64| q[k].as_f64().filter(|x| x.is_finite()).map_or(a, |x| x.clamp(lo, hi));
        TopoWarna {
            sk: q["sk"].as_str().map_or(d.sk, Skema::dari_kode),
            satu: baca(&q["one"]).unwrap_or(d.satu),
            hs: q["hs"].as_bool().unwrap_or(d.hs),
            az: f("az", d.az, 0.0, 360.0),
            alt: f("alt", d.alt, 5.0, 90.0),
            k: f("k", d.k, 0.0, 1.0),
            kontur: q["kon"].as_bool().unwrap_or(d.kontur),
            kc: baca(&q["kc"]).unwrap_or(d.kc),
        }
    }
    fn simpan(&self) {
        let w = &self.topo;
        let v = json!({
            "psTopoCol": {"sk": w.sk.kode(), "one": teks(w.satu), "hs": w.hs, "az": w.az, "alt": w.alt, "k": w.k, "kon": w.kontur, "kc": teks(w.kc)},
            "psWarna": self.ke_project(),
        });
        if let Some(f) = berkas() {
            let _ = std::fs::write(f, v.to_string());
        }
    }
    /// `uwGet`: isi `warna` di .pit.json
    pub fn ke_project(&self) -> Value {
        Value::Object(self.garis.iter().map(|(k, c)| (k.clone(), Value::String(teks(*c)))).collect())
    }
    /// `uwLoad`: project yang membawa warna mengganti pilihan sekarang
    pub fn dari_project(&mut self, pj: &Value) {
        if pj["warna"].is_object() {
            self.garis = baca_garis(&pj["warna"]);
            self.simpan();
        }
    }
    pub fn garis(&self, k: &str) -> u32 {
        self.garis.get(k).copied().unwrap_or_else(|| bawaan(k))
    }
    /// warna string pit di 3D menurut tipenya (`COL[s.t] || COL.old`)
    pub fn string(&self, t: &str) -> u32 {
        if t == "day" {
            return POTONG_TOPO;
        }
        let k = format!("str:{t}");
        self.garis(if STRING.iter().any(|x| x.0 == k) { &k } else { "str:old" })
    }
    pub fn warna_say(&self, id: &str) -> Color32 {
        ke_egui(self.garis(&format!("say:{id}")))
    }
    pub fn buka(&mut self, judul: &'static str, k: Vec<String>) {
        self.pilih = Some((judul, k));
    }
}

impl App {
    /// isi submenu Tampilan → Warna topografi
    pub(super) fn menu_warna_topo(&mut self, ui: &mut egui::Ui) {
        let a = self.wr.topo;
        let w = &mut self.wr.topo;
        ui.set_min_width(230.0);
        for (s, _, nm) in Skema::SEMUA {
            ui.horizontal(|ui| {
                ui.radio_value(&mut w.sk, s, t(nm));
                if s == Skema::Satu {
                    tombol(ui, &mut w.satu);
                }
            });
        }
        // bilah contoh rendah → tinggi
        let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 8.0), egui::Sense::hover());
        for i in 0..48 {
            let c = w.elevasi(i as f32 / 47.0, 0.0, 1.0).map(|x| (x * 255.0) as u8);
            let x = r.left() + r.width() * i as f32 / 48.0;
            ui.painter().rect_filled(egui::Rect::from_min_size(egui::pos2(x, r.top()), Vec2::new(r.width() / 48.0 + 0.5, 8.0)), 0.0, Color32::from_rgb(c[0], c[1], c[2]));
        }
        ui.separator();
        ui.checkbox(&mut w.hs, t("Hillshade (bayangan lereng)"));
        ui.add_enabled_ui(w.hs, |ui| {
            const ARAH: [&str; 8] = ["U", "TL", "T", "TG", "S", "BD", "B", "BL"];
            let ar = t(ARAH[(w.az / 45.0).round() as usize % 8]);
            ui.add(egui::Slider::new(&mut w.az, 0.0..=345.0).step_by(15.0).suffix(format!("° ({ar})")).text(t("Arah matahari")));
            ui.add(egui::Slider::new(&mut w.alt, 15.0..=75.0).step_by(5.0).suffix("°").text(t("Tinggi matahari")));
            let mut k = w.k * 100.0;
            if ui.add(egui::Slider::new(&mut k, 10.0..=100.0).step_by(5.0).suffix("%").text(t("Kekuatan"))).changed() {
                w.k = k / 100.0;
            }
        });
        ui.horizontal(|ui| {
            ui.checkbox(&mut w.kontur, t("Garis kontur topografi"));
            tombol(ui, &mut w.kc);
        });
        if ui.button(t("Bawaan")).on_hover_text(t("Kembali ke warna dan bayangan bawaan")).clicked() {
            *w = TopoWarna::default();
        }
        if a != *w {
            self.kotor = true;
            self.wr.simpan();
        }
    }

    /// jendela kecil pemilih warna garis (`uwPick`)
    pub(super) fn jendela_warna(&mut self, ctx: &egui::Context) {
        let Some((judul, ks)) = self.wr.pilih.take() else { return };
        let (mut buka, mut tutup, mut ubah) = (true, false, false);
        egui::Window::new(t(judul)).id(egui::Id::new("uwpop")).open(&mut buka).collapsible(false).resizable(false).default_pos([252.0, 420.0]).show(ctx, |ui| {
            for k in &ks {
                ui.horizontal(|ui| {
                    let mut c = self.wr.garis(k);
                    if tombol(ui, &mut c) {
                        self.wr.garis.insert(k.clone(), c);
                        ubah = true;
                    }
                    ui.label(STRING.iter().find(|x| x.0 == k).map_or_else(|| t("Garis di sayatan"), |x| t(x.1)));
                });
            }
            ui.separator();
            ui.horizontal(|ui| {
                if ui.button(t("Bawaan")).clicked() {
                    ks.iter().for_each(|k| {
                        self.wr.garis.remove(k);
                    });
                    ubah = true;
                }
                tutup = ui.button(t("Tutup")).clicked();
            });
        });
        if ubah {
            self.kotor = true;
            self.wr.simpan();
        }
        if buka && !tutup {
            self.wr.pilih = Some((judul, ks));
        }
    }

    /// Lapisan "String desain": tampil / sembunyi + kotak warna (klik = ganti warna crest, toe, jalan, lantai, pit lama)
    pub(super) fn lapis_string(&mut self, ui: &mut egui::Ui) -> bool {
        let (c, u, mut on) = (ke_egui(self.wr.garis("str:crest")), ke_egui(self.wr.garis("str:toe")), self.lapis_string);
        let r = Self::lapis_klik(ui, &mut on, [c, u], t("String desain"));
        self.lapis_string = on;
        if r.1 {
            self.wr.buka("Warna string pit", STRING[..5].iter().map(|x| x.0.to_string()).collect());
        }
        r.0
    }

    /// baris lapisan dengan kotak warna yang bisa diklik: (centang berubah, kotak diklik)
    fn lapis_klik(ui: &mut egui::Ui, on: &mut bool, c: [Color32; 2], nama: &str) -> (bool, bool) {
        ui.horizontal(|ui| {
            ui.add_space(6.0);
            let a = ui.checkbox(on, "").changed();
            let (r, resp) = ui.allocate_exact_size(Vec2::new(16.0, 12.0), egui::Sense::click());
            let m = r.center().x;
            ui.painter().rect_filled(egui::Rect::from_min_max(r.min, egui::pos2(m, r.max.y)), 0.0, c[0]);
            ui.painter().rect_filled(egui::Rect::from_min_max(egui::pos2(m, r.min.y), r.max), 0.0, c[1]);
            let k = resp.on_hover_text(t("Klik untuk mengganti warna")).on_hover_cursor(egui::CursorIcon::PointingHand).clicked();
            ui.label(nama);
            (a, k)
        })
        .inner
    }
}

#[cfg(test)]
mod uji {
    use super::*;

    /// a95: warna ikut bolak-balik di `warna` project; isian rusak diabaikan; kunci tak dikenal tetap tersimpan
    #[test]
    fn warna_project_bolak_balik() {
        let v = json!({"str:crest": "#00A650", "str:toe": "merah", "say:tp:topo.str": "#ff7f00", "lain": "#12345"});
        let w = Warna { garis: baca_garis(&v), ..Default::default() };
        assert_eq!(w.ke_project(), json!({"str:crest": "#00a650", "say:tp:topo.str": "#ff7f00"}));
        assert_eq!((w.string("crest"), w.string("toe"), w.string("old"), w.string("xroad"), w.string("day")), (0x00a650, 0x1f6feb, 0x7c8594, 0x7c8594, POTONG_TOPO));
        assert_eq!((w.garis("say:tp:topo.str"), w.garis("say:tp:x"), w.garis("say:fin"), w.garis("say:res")), (0xff7f00, 0x2f9e44, 0x7048e8, 0x1971c2));
    }
    /// a59: pilihan rusak / di luar rentang kembali ke bawaan
    #[test]
    fn pilihan_topo_rusak() {
        assert_eq!(Warna::topo_dari(&Value::Null), TopoWarna::default());
        let w = Warna::topo_dari(&json!({"sk": "tidak-ada", "az": "x", "alt": 900, "k": 0.3, "kc": "#zzzzzz", "kon": false}));
        assert_eq!((w.sk, w.az, w.alt, w.k, w.kc, w.kontur), (Skema::Alami, 315.0, 90.0, 0.3, 0x5a4630, false));
    }
}
