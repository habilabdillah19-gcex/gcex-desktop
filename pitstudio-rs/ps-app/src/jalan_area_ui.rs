//! Jalan keluar per area pit (padanan *Tarik arah jalan* a9 dan *Jalan berikutnya* a85): jalan utama `rs` / `rv` di area,
//! maksimal 2 jalan berikutnya `rx[] = {rs, rv, flip}`. Dua jalan berlawanan arah belum dibuatkan simpang (sama dengan HTML).
use super::*;
use serde_json::{Value, json};

type P2 = [f64; 2];

fn p2(v: &Value) -> Option<P2> {
    Some([v[0].as_f64()?, v[1].as_f64()?])
}
fn area(pj: &Value, i: usize) -> &Value {
    if i == 0 { &pj["base"] } else { &pj["base"]["extra"][i - 1] }
}
fn area_mut(pj: &mut Value, i: usize) -> &mut Value {
    if i == 0 { &mut pj["base"] } else { &mut pj["base"]["extra"][i - 1] }
}
fn n_area(pj: &Value) -> usize {
    if pj["base"].is_object() { 1 + pj["base"]["extra"].as_array().map_or(0, Vec::len) } else { 0 }
}

/// `nearArea(p)`: area yang tepinya paling dekat ke titik p
fn area_terdekat(pj: &Value, p: P2) -> Option<usize> {
    let mut b = (f64::INFINITY, None);
    for i in 0..n_area(pj) {
        let a = area(pj, i);
        let s: Vec<P2> = a["src"].as_array().into_iter().flatten().filter_map(p2).collect();
        let n = s.len();
        for k in 0..n {
            if k + 1 == n && a["kind"] != "poly" && n > 1 {
                break;
            }
            let (q, r) = (s[k], s[(k + 1) % n]);
            let (dx, dy) = (r[0] - q[0], r[1] - q[1]);
            let l2 = dx * dx + dy * dy;
            let t = if l2 > 0.0 { (((p[0] - q[0]) * dx + (p[1] - q[1]) * dy) / l2).clamp(0.0, 1.0) } else { 0.0 };
            let d = (q[0] + t * dx - p[0]).hypot(q[1] + t * dy - p[1]);
            if d < b.0 {
                b = (d, Some(i));
            }
        }
    }
    b.1
}

/// Tambah jalan berikutnya di area terdekat titik `a` (arah a → b). Err = alasan ditolak.
fn tambah(pj: &mut Value, a: P2, b: P2) -> Result<String, &'static str> {
    let i = area_terdekat(pj, a).ok_or("Gambar bentuk awal pit dulu.")?;
    let ar = area_mut(pj, i);
    if !ar["rx"].is_array() {
        ar["rx"] = json!([]);
    }
    let rx = ar["rx"].as_array_mut().unwrap();
    if rx.len() >= 2 {
        return Err("Maksimal 3 jalan per area (1 utama + 2 berikutnya). Hapus salah satu dulu.");
    }
    rx.push(json!({"rs": a, "rv": [b[0] - a[0], b[1] - a[1]]}));
    let nm = nama(i, rx.len());
    pj["rOn"] = json!(true);
    Ok(nm)
}

/// nama jalan seperti HTML: huruf area + nomor jalan (A = utama, A2, A3)
fn nama(i: usize, k: usize) -> String {
    let h = (b'A' + (i % 26) as u8) as char;
    if k == 0 { h.to_string() } else { format!("{h}{}", k + 1) }
}

impl App {
    pub(super) fn jalan_tambah(&mut self, a: P2, b: P2) {
        let Some(pj) = self.pit.as_mut() else { return };
        self.pesan = match tambah(pj, a, b) {
            Ok(nm) => {
                self.kotor = true;
                tr!("Jalan {} ditambahkan. Tekan Buat pit untuk membangunnya.", nm)
            }
            Err(e) => t(e).into(),
        };
    }

    pub(super) fn panel_jalan_area(&mut self, ui: &mut egui::Ui) {
        let Some(pj) = self.pit.as_ref().filter(|p| p["base"].is_object() && p["rOn"].as_bool().unwrap_or(true)) else { return };
        if self.staging() {
            return;
        }
        let mut baris: Vec<(usize, usize, bool)> = Vec::new();
        for i in 0..n_area(pj) {
            for (k, x) in area(pj, i)["rx"].as_array().into_iter().flatten().enumerate() {
                baris.push((i, k, x["flip"].as_bool().unwrap_or(false)));
            }
        }
        let utama = p2(&pj["base"]["rv"]).is_some();
        ui.horizontal_wrapped(|ui| {
            for (k, nm, tip) in [
                ("pda", "↗ Tarik arah jalan utama", "Klik titik 1 (pintu masuk) lalu titik 2 (arah turun jalan)"),
                ("pdx", "✚ Jalan berikutnya", "Jalan keluar lain dari area terdekat: klik titik 1 lalu titik 2. Maksimal 3 jalan per area; jalan utama tidak berubah."),
            ] {
                let on = self.dig.aktif == Some(k);
                if ui.selectable_label(on, t(nm)).on_hover_text(t(tip)).clicked() {
                    if on { self.dig_batal() } else { self.dig_mulai(k) }
                }
            }
        });
        let mut aksi: Option<(usize, usize, bool)> = None;
        for (i, k, balik) in baris {
            ui.horizontal(|ui| {
                ui.label(RichText::new(tr!("Jalan {}", nama(i, k + 1))).strong());
                if ui.small_button(t("⇄ Balik")).on_hover_text(t("Balik arah putar jalan ini")).clicked() {
                    aksi = Some((i, k, true));
                }
                if ui.small_button("✕").on_hover_text(t("Hapus jalan ini")).clicked() {
                    aksi = Some((i, k, false));
                }
                if balik {
                    ui.small(RichText::new(t("⚠ berlawanan arah")).color(Color32::from_rgb(0xb3, 0x5c, 0x00)))
                        .on_hover_text(t("Jalan ini berputar berlawanan dengan jalan utama, jadi keduanya bersilangan di lereng. Simpang jalan belum dibuat otomatis."));
                }
            });
        }
        if utama && ui.small_button(t("Hapus arah jalan utama")).on_hover_text(t("Pintu masuk jalan utama kembali dipilih otomatis")).clicked() {
            if let Some(b) = self.pit.as_mut().and_then(|p| p["base"].as_object_mut()) {
                b.remove("rs");
                b.remove("rv");
                self.kotor = true;
            }
        }
        if let (Some((i, k, balik)), Some(pj)) = (aksi, self.pit.as_mut()) {
            let rx = area_mut(pj, i)["rx"].as_array_mut().unwrap();
            if balik {
                rx[k]["flip"] = json!(!rx[k]["flip"].as_bool().unwrap_or(false));
            } else {
                rx.remove(k);
            }
            self.kotor = true;
        }
    }

    /// Panah pintu masuk dan arah tiap jalan di 3D selama bagian bentuk awal dipakai (pit belum dibuat).
    pub(super) fn jalan_panah(&self, p: &egui::Painter, ke: &dyn Fn(f64, f64, f64) -> Option<egui::Pos2>) {
        let Some(pj) = self.pit.as_ref().filter(|p| p["base"].is_object() && p["rOn"].as_bool().unwrap_or(true)) else { return };
        if self.staging() || self.pf.hasil.is_some() {
            return;
        }
        for i in 0..n_area(pj) {
            let a = area(pj, i);
            for (k, x) in std::iter::once(a).chain(a["rx"].as_array().into_iter().flatten()).enumerate() {
                let (Some(s), Some(v)) = (p2(&x["rs"]), p2(&x["rv"])) else { continue };
                let z = |q: P2| self.permukaan.as_ref().and_then(|t| t.z(q[0], q[1])).unwrap_or_else(|| pj["base"]["z"].as_f64().unwrap_or(0.0)) + 0.8;
                let e = [s[0] + v[0], s[1] + v[1]];
                if let (Some(c), Some(d)) = (ke(s[0], s[1], z(s)), ke(e[0], e[1], z(e))) {
                    let w = Color32::from_rgb(0x2b, 0x8a, 0x3e);
                    p.arrow(c, d - c, Stroke::new(2.5, w));
                    p.text(c, egui::Align2::RIGHT_BOTTOM, nama(i, k), egui::FontId::proportional(13.0), w);
                }
            }
        }
    }
}

#[cfg(test)]
mod uji {
    use super::*;

    #[test]
    fn jalan_berikutnya_masuk_area_terdekat_dan_dibatasi() {
        let mut pj = json!({"rOn": false, "base": {"kind": "line", "src": [[0, 0], [100, 0]], "z": 200,
            "extra": [{"kind": "poly", "src": [[300, 0], [400, 0], [400, 100], [300, 100]]}]}});
        assert_eq!(tambah(&mut pj, [50.0, 10.0], [90.0, 10.0]), Ok("A2".into()));
        assert_eq!(tambah(&mut pj, [290.0, 50.0], [290.0, 90.0]), Ok("B2".into()));
        assert_eq!(tambah(&mut pj, [10.0, 0.0], [0.0, 0.0]), Ok("A3".into()));
        assert!(tambah(&mut pj, [10.0, 0.0], [0.0, 0.0]).is_err());
        assert_eq!(pj["base"]["rx"][0]["rv"], json!([40.0, 0.0]));
        assert_eq!(pj["base"]["extra"][0]["rx"].as_array().unwrap().len(), 1);
        assert_eq!(pj["rOn"], true);
        assert!(tambah(&mut json!({"base": null}), [0.0, 0.0], [5.0, 0.0]).is_err());
    }
}
