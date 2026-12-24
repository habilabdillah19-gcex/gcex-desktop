//! Ubah bentuk area yang sudah digambar (a64 butir 5, `BED`): tombol ✎ per area → seret titik, tarik titik tengah ruas = sisip,
//! Shift + klik titik = hapus, Esc / ✎ lagi = selesai. Titik disimpan langsung ke `base.src` / `base.extra[i].src`.
use super::*;
use serde_json::{Value, json};

type P2 = [f64; 2];

#[derive(Default)]
pub struct BedUi {
    /// area yang sedang diubah (0 = bentuk awal utama)
    pub on: Option<usize>,
    seret: Option<usize>,
}

fn area(pj: &Value, i: usize) -> &Value {
    if i == 0 { &pj["base"] } else { &pj["base"]["extra"][i - 1] }
}
fn titik(a: &Value) -> Vec<P2> {
    a["src"].as_array().into_iter().flatten().filter_map(|q| Some([q[0].as_f64()?, q[1].as_f64()?])).collect()
}
/// titik baru ditulis; jejak turunannya (`src3`, `rs`) dihitung ulang oleh mesin
fn tulis(pj: &mut Value, i: usize, p: &[P2]) {
    let a = if i == 0 { pj.get_mut("base") } else { pj["base"]["extra"].get_mut(i - 1) };
    if let Some(a) = a.and_then(Value::as_object_mut) {
        a.insert("src".into(), json!(p));
        a.remove("src3");
    }
}
/// titik tengah tiap ruas (garis urat terbuka, poligon tertutup)
fn tengah(p: &[P2], garis: bool) -> Vec<P2> {
    (0..p.len().saturating_sub(usize::from(garis))).map(|i| (p[i], p[(i + 1) % p.len()])).map(|(a, b)| [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0]).collect()
}
/// hapus titik `v`; ditolak bila tersisa < 2 (garis) / < 3 (poligon)
fn hapus(p: &mut Vec<P2>, v: usize, garis: bool) -> bool {
    let bisa = p.len() > if garis { 2 } else { 3 };
    if bisa {
        p.remove(v);
    }
    bisa
}

impl App {
    fn bed_z(&self, i: usize) -> f64 {
        let Some(pj) = &self.pit else { return 0.0 };
        [area(pj, i)["z"].as_f64(), pj["base"]["z"].as_f64()].into_iter().flatten().find(|z| z.is_finite()).unwrap_or(self.proyek.pusat()[2])
    }
    /// pegangan mode Batas topo menempel di topografi, selain itu di RL area
    fn bed_tinggi(&self, i: usize, p: P2) -> f64 {
        let topo = self.pit.as_ref().is_some_and(|pj| pj["base"]["mode"] == "topo");
        topo.then(|| self.permukaan.as_ref()?.z(p[0], p[1])).flatten().unwrap_or_else(|| self.bed_z(i))
    }

    pub(super) fn bed_tombol(&mut self, ui: &mut egui::Ui, i: usize, nama: &str) {
        if ui.selectable_label(self.bed.on == Some(i), nama).on_hover_text(t("Ubah bentuk area ini (seret / sisip / hapus titik)")).clicked() {
            self.bed = BedUi { on: (self.bed.on != Some(i)).then_some(i), seret: None };
            if self.bed.on.is_some() {
                self.dig_batal();
                self.pesan = t("Ubah bentuk: seret titik putih · seret titik kecil di tengah ruas = sisip · Shift + klik titik = hapus · Esc = selesai. Lalu Buat pit.").into();
            }
        }
    }

    /// tetikus 3D saat bentuk area diubah; true = dipakai
    pub(super) fn bed_masukan(&mut self, ui: &egui::Ui, resp: &egui::Response, rect: egui::Rect, vp: Mat4) -> bool {
        let Some(i) = self.bed.on else { return false };
        let p = self.pit.as_ref().map_or(Vec::new(), |pj| titik(area(pj, i)));
        if p.len() < 2 || self.dig.aktif.is_some() || (ui.input(|k| k.key_pressed(egui::Key::Escape)) && !ui.ctx().egui_wants_keyboard_input()) {
            self.bed = BedUi::default();
            return false;
        }
        let garis = self.pit.as_ref().is_some_and(|pj| area(pj, i)["kind"] == "line");
        let o = self.proyek.pusat();
        let dekat = |l: &[P2], m: egui::Pos2| {
            l.iter()
                .enumerate()
                .filter_map(|(k, q)| Some((k, ct_edit_ui::ke_layar([q[0], q[1], self.bed_tinggi(i, *q)], o, rect, vp)?.distance(m))))
                .filter(|q| q.1 < 11.0)
                .min_by(|a, b| a.1.total_cmp(&b.1))
                .map(|q| q.0)
        };
        let (awal, m, shift) = ui.input(|k| (k.pointer.press_origin(), k.pointer.latest_pos(), k.modifiers.shift));
        if resp.clicked() {
            let kena = resp.interact_pointer_pos().and_then(|m| dekat(&p, m));
            if let Some(v) = kena.filter(|_| shift) {
                let mut p = p;
                if hapus(&mut p, v, garis) {
                    self.bed_tulis(i, &p);
                }
            }
            return kena.is_some();
        }
        if resp.drag_started_by(egui::PointerButton::Primary)
            && let Some(a) = awal
        {
            if let Some(v) = dekat(&p, a) {
                self.bed.seret = Some(v);
            } else {
                let t = tengah(&p, garis);
                if let Some(v) = dekat(&t, a) {
                    let mut p = p;
                    p.insert(v + 1, t[v]);
                    self.bed_tulis(i, &p);
                    self.bed.seret = Some(v + 1);
                    return true;
                }
            }
        }
        let Some(v) = self.bed.seret else { return false };
        if let (true, Some(m)) = (resp.dragged_by(egui::PointerButton::Primary), m) {
            if let Some(q) = self.bed_bidang(i, m, rect, vp).filter(|_| v < p.len()) {
                let mut p = p;
                p[v] = q;
                self.bed_tulis(i, &p);
            }
        } else {
            self.bed.seret = None;
        }
        true
    }

    fn bed_tulis(&mut self, i: usize, p: &[P2]) {
        if let Some(pj) = self.pit.as_mut() {
            tulis(pj, i, p);
        }
        self.pf.hasil = None;
        self.kotor = true;
    }

    /// titik di bawah kursor: permukaan (Batas topo) atau bidang mendatar RL area
    fn bed_bidang(&self, i: usize, m: egui::Pos2, rect: egui::Rect, vp: Mat4) -> Option<P2> {
        if self.pit.as_ref().is_some_and(|pj| pj["base"]["mode"] == "topo")
            && let Some(q) = self.kk_titik(m, rect, vp)
        {
            return Some([q[0], q[1]]);
        }
        let (nx, ny) = ((m.x - rect.left()) / rect.width() * 2.0 - 1.0, 1.0 - (m.y - rect.top()) / rect.height() * 2.0);
        let inv = vp.inverse();
        let [a, b] = [0.0, 1.0].map(|z| inv * Vec4::new(nx, ny, z, 1.0)).map(|q| q.truncate() / q.w);
        let o = self.proyek.pusat();
        let d = b - a;
        let s = ((self.bed_z(i) - o[2]) as f32 - a.z) / d.z;
        (d.z.abs() > 1e-6 && s > 0.0).then(|| a + d * s).map(|q| [q.x as f64 + o[0], q.y as f64 + o[1]])
    }

    pub(super) fn bed_overlay(&self, p: &egui::Painter, ke: &dyn Fn(f64, f64, f64) -> Option<egui::Pos2>) {
        let (Some(i), Some(pj)) = (self.bed.on, &self.pit) else { return };
        let a = area(pj, i);
        let (l, garis) = (titik(a), a["kind"] == "line");
        let ly = |q: &P2| ke(q[0], q[1], self.bed_tinggi(i, *q) + 0.4);
        let (jingga, s) = (Color32::from_rgb(0xf0, 0x8c, 0x00), l.iter().filter_map(ly).collect::<Vec<_>>());
        let st = Stroke::new(2.0, jingga);
        p.add(if garis { egui::Shape::line(s.clone(), st) } else { egui::Shape::closed_line(s.clone(), st) });
        tengah(&l, garis).iter().filter_map(ly).for_each(|c| drop(p.circle_filled(c, 3.0, jingga)));
        s.iter().for_each(|c| drop(p.circle(*c, 5.0, Color32::WHITE, st)));
    }
}

#[cfg(test)]
mod uji {
    use super::*;

    #[test]
    fn sisip_hapus_tulis() {
        let mut p = vec![[0.0, 0.0], [10.0, 0.0], [10.0, 10.0]];
        assert_eq!(tengah(&p, false), [[5.0, 0.0], [10.0, 5.0], [5.0, 5.0]]);
        assert_eq!(tengah(&p, true).len(), 2);
        assert!(!hapus(&mut p, 0, false));
        assert!(hapus(&mut p, 0, true));
        assert!(!hapus(&mut p, 0, true));
        let mut pj = json!({"base": {"src": [[1, 1]], "src3": [[1, 1, 5]], "extra": [{"src": [[2, 2]], "z": 260}]}});
        tulis(&mut pj, 1, &p);
        assert_eq!(pj["base"]["extra"][0], json!({"src": [[10.0, 0.0], [10.0, 10.0]], "z": 260}));
        tulis(&mut pj, 0, &p);
        assert!(pj["base"].get("src3").is_none());
        assert_eq!(titik(area(&pj, 0)), p);
    }
}
