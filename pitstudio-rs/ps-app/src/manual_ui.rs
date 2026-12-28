//! Edit Manual (a14 `MWOP`, a56 Putus / Sambung, a65 mouse & keyboard, a20 Move Vertex / Trim / Overcut) dan kuas Kuas Dinding
//! (a14 PD) pada mode *Edit titik*. Mesin: `ps_core::desain::manual` lewat `pit_final::edit_manual`, `pit_final::sapu_kuas`.
//! Mode String: klik = pilih, Shift / Ctrl = tambah / kurangi, klik ganda = ruas, Delete = hapus ruas atau string, Esc = lepas.
use super::*;
use ps_core::desain::manual::{Op, Proyeksi, UjungLepas, ujung_lepas};
use std::sync::Mutex;

type P3 = [f64; 3];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Snap {
    Auto,
    Titik,
    Garis,
    Mati,
}

/// perintah yang menunggu dua titik diklik
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Dua {
    Potong,
    Luruskan,
}

pub struct ManUi {
    pub buka: bool,
    /// true = klik memilih string / ruas, false = titik
    pub string: bool,
    pub pilih: Vec<usize>,
    pub ruas: Option<(usize, usize)>,
    pub dua: Option<Dua>,
    pub titik: Vec<(usize, usize)>,
    pub sorot: bool,
    pub tol: f64,
    pub fix: f64,
    pub red: f64,
    pub rapat: f64,
    pub halus: f64,
    pub off: f64,
    pub odz: f64,
    pub salin: bool,
    pub proj: usize,
    pub rl: f64,
    pub g: P3,
    pub snap: Snap,
    /// "RL ikut titik tujuan" (`mwsz`)
    pub snap_rl: bool,
    pub trim_luar: bool,
    pub trim_simpan: bool,
    pub poligon: Option<Vec<[f64; 2]>>,
    pub oc_tol: f64,
    pub oc_batas: bool,
    /// Kuas Dinding: aktif, tarik (keluar) / dorong, jarak, jari-jari, sapuan berjalan
    pub kuas: bool,
    pub kuas_masuk: bool,
    pub kuas_d: f64,
    pub kuas_r: f64,
    pub sapuan: Vec<P3>,
    lepas: Vec<UjungLepas>,
    lepas_kunci: (usize, usize, u64),
}

impl Default for ManUi {
    fn default() -> Self {
        ManUi {
            buka: false,
            string: true,
            pilih: Vec::new(),
            ruas: None,
            dua: None,
            titik: Vec::new(),
            sorot: true,
            tol: 1.0,
            fix: 3.0,
            red: 0.5,
            rapat: 2.0,
            halus: 2.0,
            off: 5.0,
            odz: 0.0,
            salin: true,
            proj: 0,
            rl: 0.0,
            g: [0.0; 3],
            snap: Snap::Auto,
            snap_rl: true,
            trim_luar: false,
            trim_simpan: true,
            poligon: None,
            oc_tol: 0.3,
            oc_batas: true,
            kuas: false,
            kuas_masuk: false,
            kuas_d: 5.0,
            kuas_r: 25.0,
            sapuan: Vec::new(),
            lepas: Vec::new(),
            lepas_kunci: (0, 0, 0),
        }
    }
}

/// Ruas terdekat (≤ `maks` piksel) dari `m`: (string, ruas, posisi 0..1). `ke` = proyeksi titik ke layar.
pub(crate) fn ruas_terdekat(s: &[Vec<P3>], m: egui::Pos2, maks: f32, ke: &dyn Fn(P3) -> Option<egui::Pos2>, lewati: Option<(usize, usize)>) -> Option<(usize, usize, f32)> {
    let mut best = None;
    let mut bd = maks;
    for (si, q) in s.iter().enumerate() {
        let mut a = q.first().and_then(|p| ke(*p));
        for (i, p) in q.iter().enumerate().skip(1) {
            let b = ke(*p);
            if let (Some(a), Some(b)) = (a, b)
                && !lewati.is_some_and(|(k, v)| k == si && (v == i || v + 1 == i))
            {
                let e = b - a;
                let t = ((m - a).dot(e) / e.length_sq().max(1e-9)).clamp(0.0, 1.0);
                let d = (a + e * t).distance(m);
                if d < bd {
                    bd = d;
                    best = Some((si, i - 1, t));
                }
            }
            a = b;
        }
    }
    best
}

/// `mvSnap` (a20): titik string lain ≤ 12 px, lalu titik pada garis lain ≤ 12 px. `lewati` = titik yang diseret.
pub(crate) fn snap_seret(s: &[Vec<P3>], lewati: (usize, usize), m: egui::Pos2, mode: Snap, ke: &dyn Fn(P3) -> Option<egui::Pos2>) -> Option<P3> {
    let (si, vi) = lewati;
    if matches!(mode, Snap::Auto | Snap::Titik) {
        let mut best = None;
        let mut bd = 12.0f32;
        for (k, q) in s.iter().enumerate() {
            let tutup = q.len() > 3 && q[0] == q[q.len() - 1];
            for (j, p) in q.iter().enumerate() {
                if k == si && (j == vi || (tutup && ((vi == 0 && j + 1 == q.len()) || (j == 0 && vi + 1 == q.len())))) {
                    continue;
                }
                if let Some(c) = ke(*p) {
                    let d = c.distance(m);
                    if d < bd {
                        bd = d;
                        best = Some(*p);
                    }
                }
            }
        }
        if best.is_some() {
            return best;
        }
    }
    if matches!(mode, Snap::Auto | Snap::Garis) {
        let (k, i, t) = ruas_terdekat(s, m, 12.0, ke, Some(lewati))?;
        let (a, b, t) = (s[k][i], s[k][i + 1], t as f64);
        return Some([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]);
    }
    None
}

/// Klik string `i` pada pilihan `p`: biasa = ganti, tambah = Shift / Ctrl (tambah atau kurangi)
pub(crate) fn klik_pilih(p: &mut Vec<usize>, i: usize, tambah: bool) {
    if !tambah {
        *p = vec![i];
    } else if let Some(k) = p.iter().position(|&x| x == i) {
        p.remove(k);
    } else {
        p.push(i);
    }
}

fn nama_op(op: &Op) -> &'static str {
    match op {
        Op::Sambung => t("Sambung A + B"),
        Op::PutusRuas(..) => t("Hapus ruas"),
        Op::PutusTitik(..) => t("Putus"),
        Op::Potong(_) => t("Potong antara 2 titik"),
        Op::Luruskan(_) => t("Luruskan antara 2 titik"),
        Op::Poligon => t("Tutup jadi poligon"),
        Op::Kurangi(_) => t("Kurangi titik"),
        Op::Perapat(_) => t("Perapat titik"),
        Op::Haluskan(_) => t("Haluskan"),
        Op::Offset { .. } => "Offset",
        Op::Proyeksi(_) => t("Proyeksi RL"),
        Op::Balik => t("Balik arah"),
        Op::Hapus => t("Hapus string"),
        Op::Geser(_) => t("Geser"),
        Op::Salin(_) => t("Salin"),
        Op::Perbaiki(_) => t("Perbaiki ujung lepas"),
        Op::Trim { .. } => t("Trim string"),
        Op::Overcut { .. } => "Overcut",
    }
}

impl App {
    /// Pilihan string / titik dilepas (sesudah operasi, urungkan, Esc).
    pub(super) fn man_lepas(&mut self) {
        self.man.pilih.clear();
        self.man.ruas = None;
        self.man.dua = None;
        self.man.titik.clear();
    }

    /// Jalankan satu perintah Edit Manual pada string yang sedang diedit; tipe string diwariskan dari asalnya.
    pub(super) fn man_op(&mut self, op: Op) -> bool {
        let Some(pj) = self.pit_edit() else { return false };
        let nama = nama_op(&op);
        let ktm = self.pf.ktm.lock().map(|g| g.clone()).unwrap_or_default();
        let (s, sel, tol) = (&self.et.s, &self.man.pilih, self.man.tol);
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| ps_core::pit_final::edit_manual(&pj, s, sel, &op, tol, &ktm)))
            .unwrap_or_else(|_| Err(t("galat internal saat mengedit string").into()));
        let h = match r {
            Ok(h) => h,
            Err(g) => {
                self.pesan = i18n::t_opsi(&g).map_or(g, String::from);
                return false;
            }
        };
        self.et_simpan_undo();
        self.et.t = h.asal.iter().map(|a| a.and_then(|i| self.et.t.get(i).cloned()).unwrap_or_else(|| "old".into())).collect();
        self.et.s = h.l;
        self.et.sel = None;
        self.man_lepas();
        self.man.pilih = h.sel;
        self.pesan = match h.overcut {
            Some((p, d, a, v, b)) => tr!("Overcut: {} string dipotong, {} dihapus · {} m² · {} m³ · {} string batas", p, d, angka(a, 0), angka(v, 0), b),
            None => tr!("✓ {} · {} string", nama, self.et.s.len()),
        };
        true
    }

    /// Klik 3D pada mode String / dua titik. `true` = dipakai.
    pub(super) fn man_klik(&mut self, ganda: bool, tambah: bool, dekat: Option<(usize, usize)>, ruas: Option<(usize, usize, f32)>) -> bool {
        if let Some(d) = self.man.dua {
            let Some(v) = dekat else {
                self.pesan = t("Klik lebih dekat ke titik string.").into();
                return true;
            };
            self.man.titik.push(v);
            if self.man.titik.len() == 2 {
                let p = [self.man.titik[0], self.man.titik[1]];
                self.man.dua = None;
                self.man.titik.clear();
                self.man_op(if d == Dua::Potong { Op::Potong(p) } else { Op::Luruskan(p) });
            } else {
                self.pesan = t("Klik titik kedua.").into();
            }
            return true;
        }
        if !self.man.string {
            return false;
        }
        self.et.sel = None;
        match ruas {
            Some((si, i, _)) if ganda => {
                self.man.pilih = vec![si];
                self.man.ruas = Some((si, i));
                self.pesan = tr!("Ruas {} · string {} · Delete = hapus ruas", i + 1, si + 1);
            }
            Some((si, _, _)) => {
                klik_pilih(&mut self.man.pilih, si, tambah);
                self.man.ruas = None;
                self.pesan = tr!("{} string terpilih", self.man.pilih.len());
            }
            None if !tambah => self.man_lepas(),
            None => {}
        }
        true
    }

    /// Tombol Delete pada mode String: ruas terpilih, selain itu semua string terpilih. `true` = dipakai.
    pub(super) fn man_delete(&mut self) -> bool {
        if let Some((s, i)) = self.man.ruas {
            self.man_op(Op::PutusRuas(s, i));
            return true;
        }
        if self.man.string && !self.man.pilih.is_empty() {
            self.man_op(Op::Hapus);
            return true;
        }
        false
    }

    /// Kuas Kuas Dinding: titik sapuan (minimal berjarak 1,5 m) dikumpulkan selama tombol kiri ditekan. `true` = dipakai.
    pub(super) fn kuas_masukan(&mut self, ui: &egui::Ui, resp: &egui::Response, rect: egui::Rect, vp: Mat4) -> bool {
        if !self.man.kuas || self.pf.jalan.is_some() || self.dig.aktif.is_some() {
            return false;
        }
        let turun = ui.input(|i| i.pointer.primary_down());
        if resp.is_pointer_button_down_on() && turun {
            if let Some(m) = resp.interact_pointer_pos() {
                let nx = (m.x - rect.left()) / rect.width() * 2.0 - 1.0;
                let ny = 1.0 - (m.y - rect.top()) / rect.height() * 2.0;
                let inv = vp.inverse();
                let a = inv * Vec4::new(nx, ny, 0.0, 1.0);
                let b = inv * Vec4::new(nx, ny, 1.0, 1.0);
                let (a, b) = (a.truncate() / a.w, b.truncate() / b.w);
                let d = (b - a).normalize();
                if let Some(h) = raycast(&self.mesh, a, d) {
                    let (q, o) = (a + d * h.1, self.proyek.pusat());
                    let p = [q.x as f64 + o[0], q.y as f64 + o[1], q.z as f64 + o[2]];
                    if self.man.sapuan.last().is_none_or(|l| (l[0] - p[0]).hypot(l[1] - p[1]) > 1.5) {
                        self.man.sapuan.push(p);
                    }
                }
            }
            return true;
        }
        if !turun && !self.man.sapuan.is_empty() {
            let s = std::mem::take(&mut self.man.sapuan);
            self.sapu(s.iter().map(|p| [p[0], p[1]]).collect());
            return true;
        }
        false
    }

    pub(super) fn sapu(&mut self, titik: Vec<[f64; 2]>) {
        let (Some(pj), Some(cur)) = (self.pit_edit(), self.pf.hasil.clone()) else { return };
        if self.pf.jalan.is_some() {
            return;
        }
        let l: Vec<Vec<P3>> = cur.hasil.s.iter().map(|q| q.pts.clone()).collect();
        let (push, d, r, vol0, ktm) = (!self.man.kuas_masuk, self.man.kuas_d, self.man.kuas_r, cur.vol.tot, self.pf.ktm.clone());
        let k: pit_ui::Kerja = Arc::new(Mutex::new(None));
        let k2 = k.clone();
        std::thread::spawn(move || {
            let h = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let mut km = ktm.lock().map(|g| g.clone()).unwrap_or_default();
                let h = ps_core::pit_final::sapu_kuas(&pj, &l, push, d, r, &titik, &mut km);
                h.map(|(mut p, _)| {
                    if let Ok(mut g) = ktm.lock() {
                        *g = km;
                    }
                    let dv = p.vol.tot - vol0;
                    p.hasil.info = vec![tr!("Kuas Dinding: {} {} m · jari-jari {} m · {}{} m³", if push { t("keluar") } else { t("ke dalam") }, angka(d, 1), angka(r, 0), if dv >= 0.0 { "+" } else { "" }, angka(dv, 0))];
                    p
                })
            }))
            .unwrap_or_else(|_| Err(t("galat internal saat menyapu dinding").into()));
            if let Ok(mut g) = k2.lock() {
                *g = Some(h);
            }
        });
        self.pf.jalan = Some(k);
        self.pf.edit_jalan = true;
        self.pf.galat.clear();
        self.pesan = t("Menyapu dinding pit…").into();
    }

    /// String / ruas terpilih, ujung lepas, titik yang ditunggu, dan sapuan kuas.
    pub(super) fn man_overlay(&mut self, ui: &egui::Ui, rect: egui::Rect, vp: Mat4) {
        if self.et.aktif && self.man.sorot {
            let k = (self.et.undo.len(), self.et.redo.len(), self.man.tol.to_bits());
            // saat titik diseret daftar lama dipakai; dihitung ulang sesudah dilepas
            if !self.et.seret && self.man.lepas_kunci != k {
                self.man.lepas = ujung_lepas(&self.et.s, self.man.tol);
                self.man.lepas_kunci = k;
            }
        }
        let o = self.proyek.pusat();
        let ke = move |p: P3| {
            let c = vp * Vec4::new((p[0] - o[0]) as f32, (p[1] - o[1]) as f32, (p[2] - o[2]) as f32, 1.0);
            (c.w > 1e-6).then(|| egui::pos2(rect.left() + (c.x / c.w + 1.0) / 2.0 * rect.width(), rect.top() + (1.0 - c.y / c.w) / 2.0 * rect.height()))
        };
        let p = ui.painter().with_clip_rect(rect);
        let or = Color32::from_rgb(0xe8, 0x59, 0x0c);
        if self.et.aktif {
            // a56: string di bawah kursor disorot seluruhnya + kedua ujungnya, dengan keterangan tertutup / terbuka
            let m = ui.input(|i| if i.pointer.any_down() { None } else { i.pointer.latest_pos() }).filter(|m| !self.man.kuas && rect.contains(*m) && ui.ctx().layer_id_at(*m) == Some(ui.layer_id()));
            if let Some((si, _, _)) = m.and_then(|m| ruas_terdekat(&self.et.s, m, 9.0, &ke, None)) {
                let s = &self.et.s[si];
                p.add(egui::Shape::line(s.iter().filter_map(|v| ke(*v)).collect(), Stroke::new(2.5, Color32::from_rgb(0x15, 0xaa, 0xbf))));
                let tutup = super::edtitik_ui::tertutup(s);
                let (a, b) = (s[0], s[s.len() - 1]);
                if !tutup {
                    for c in [a, b].into_iter().filter_map(ke) {
                        p.circle_filled(c, 5.0, Color32::from_rgb(0xe0, 0x31, 0x31));
                    }
                }
                let k = if tutup {
                    tr!("String {} · poligon tertutup · {} titik · RL {}", si + 1, s.len(), angka(a[2], 1))
                } else {
                    tr!("String {} · garis terbuka, celah ujung {} m · {} titik · RL {}", si + 1, angka((a[0] - b[0]).hypot(a[1] - b[1]), 1), s.len(), angka(a[2], 1))
                };
                let g = p.layout_no_wrap(k, egui::FontId::proportional(11.5), Color32::WHITE);
                let q = m.unwrap_or_default() + egui::vec2(14.0, 12.0);
                p.rect_filled(egui::Rect::from_min_size(q, g.size()).expand2(egui::vec2(6.0, 3.0)), 3.0, Color32::from_rgb(0x1f, 0x2a, 0x37));
                p.galley(q, g, Color32::WHITE);
            }
            for &i in &self.man.pilih {
                if let Some(s) = self.et.s.get(i) {
                    p.add(egui::Shape::line(s.iter().filter_map(|v| ke(*v)).collect(), Stroke::new(3.0, or)));
                }
            }
            if let Some((s, i)) = self.man.ruas
                && let Some(q) = self.et.s.get(s).filter(|q| i + 1 < q.len())
                && let (Some(a), Some(b)) = (ke(q[i]), ke(q[i + 1]))
            {
                p.line_segment([a, b], Stroke::new(6.0, Color32::from_rgb(0xe0, 0x31, 0x31)));
            }
            for &(s, v) in &self.man.titik {
                if let Some(c) = self.et.s.get(s).and_then(|q| q.get(v)).and_then(|v| ke(*v)) {
                    p.circle_stroke(c, 8.0, Stroke::new(2.0, or));
                }
            }
            if self.man.sorot {
                for u in &self.man.lepas {
                    if let Some(c) = ke(u.p) {
                        p.circle_stroke(c, 5.0, Stroke::new(1.5, Color32::from_rgb(0xc2, 0x25, 0x5c)));
                    }
                }
            }
        }
        if self.man.kuas {
            let lingkar = |c: P3, st: Stroke| {
                let q: Vec<egui::Pos2> = (0..36).filter_map(|k| { let a = k as f64 * std::f64::consts::TAU / 36.0; ke([c[0] + self.man.kuas_r * a.cos(), c[1] + self.man.kuas_r * a.sin(), c[2]]) }).collect();
                if q.len() == 36 {
                    p.add(egui::Shape::closed_line(q, st));
                }
            };
            for v in &self.man.sapuan {
                lingkar(*v, Stroke::new(1.0, or));
            }
        }
    }

    /// Bagian panel Edit pit → Edit Manual (hanya saat Edit titik aktif) dan kuas Kuas Dinding.
    pub(super) fn man_panel(&mut self, ui: &mut egui::Ui) {
        let mut op: Option<Op> = None;
        if self.et.aktif {
            ui.horizontal(|ui| {
                ui.label(RichText::new(t("Klik memilih")).color(redup()));
                ui.selectable_value(&mut self.man.string, false, t("Titik"));
                ui.selectable_value(&mut self.man.string, true, "String").on_hover_text(t("Shift / Ctrl + klik = tambah atau kurangi · klik ganda = ruas · Delete = hapus"));
                if self.man.string {
                    self.et.sel = None;
                } else {
                    self.man.pilih.clear();
                    self.man.ruas = None;
                }
            });
            ui.horizontal(|ui| {
                ui.label(RichText::new(t("Snap seret")).color(redup()));
                let nm = |s: Snap| match s {
                    Snap::Auto => t("titik, lalu garis"),
                    Snap::Titik => t("titik saja"),
                    Snap::Garis => t("garis saja"),
                    Snap::Mati => t("tanpa snap"),
                };
                egui::ComboBox::from_id_salt("man_snap").selected_text(nm(self.man.snap)).show_ui(ui, |ui| {
                    for s in [Snap::Auto, Snap::Titik, Snap::Garis, Snap::Mati] {
                        ui.selectable_value(&mut self.man.snap, s, nm(s));
                    }
                });
                ui.checkbox(&mut self.man.snap_rl, t("RL ikut")).on_hover_text(t("RL titik mengikuti titik tujuan; matikan agar string bench tetap datar. Alt = tanpa snap sementara."));
            });
            egui::CollapsingHeader::new(t("Edit Manual")).default_open(true).show(ui, |ui| {
                ui.small(RichText::new(tr!("{} string terpilih", self.man.pilih.len())).color(redup()));
                let ada = !self.man.pilih.is_empty();
                let m = &mut self.man;
                let angka_isi = |ui: &mut egui::Ui, v: &mut f64, r: std::ops::RangeInclusive<f64>, s: &str| {
                    ui.add(egui::DragValue::new(v).speed(0.1).range(r).suffix(s.to_string()));
                };
                ui.horizontal_wrapped(|ui| {
                    let mut b = |ui: &mut egui::Ui, on: bool, nm: &str, o: Op| {
                        if ui.add_enabled(on, egui::Button::new(nm)).clicked() {
                            op = Some(o);
                        }
                    };
                    b(ui, m.pilih.len() == 2, t("Sambung A + B"), Op::Sambung);
                    b(ui, ada, t("Tutup jadi poligon"), Op::Poligon);
                    b(ui, ada, t("Balik arah"), Op::Balik);
                    b(ui, ada, t("Hapus string"), Op::Hapus);
                    if let Some((s, i)) = m.ruas {
                        b(ui, true, t("Hapus ruas"), Op::PutusRuas(s, i));
                    }
                });
                ui.horizontal_wrapped(|ui| {
                    for (d, nm) in [(Dua::Potong, t("Potong antara 2 titik")), (Dua::Luruskan, t("Luruskan antara 2 titik"))] {
                        if ui.selectable_label(m.dua == Some(d), nm).clicked() {
                            m.titik.clear();
                            m.dua = if m.dua == Some(d) { None } else { Some(d) };
                        }
                    }
                });
                egui::Grid::new("man_grid").num_columns(3).spacing([6.0, 3.0]).show(ui, |ui| {
                    let mut baris = |ui: &mut egui::Ui, on: bool, nm: &'static str, isi: &mut dyn FnMut(&mut egui::Ui) -> Op| {
                        ui.label(nm);
                        let o = ui.horizontal(|ui| isi(ui)).inner;
                        if ui.add_enabled(on, egui::Button::new(t("Terapkan"))).clicked() {
                            op = Some(o);
                        }
                        ui.end_row();
                    };
                    baris(ui, ada, t("Kurangi titik"), &mut |ui| { angka_isi(ui, &mut m.red, 0.01..=20.0, " m"); Op::Kurangi(m.red) });
                    baris(ui, ada, t("Perapat titik"), &mut |ui| { angka_isi(ui, &mut m.rapat, 0.2..=100.0, " m"); Op::Perapat(m.rapat) });
                    baris(ui, ada, t("Haluskan"), &mut |ui| { angka_isi(ui, &mut m.halus, 1.0..=20.0, ""); m.halus = m.halus.round(); Op::Haluskan(m.halus) });
                    baris(ui, ada, "Offset", &mut |ui| {
                        angka_isi(ui, &mut m.off, -500.0..=500.0, " m");
                        ui.label("ΔRL");
                        angka_isi(ui, &mut m.odz, -500.0..=500.0, "");
                        ui.checkbox(&mut m.salin, t("salinan"));
                        Op::Offset { d: m.off, dz: m.odz, salin: m.salin }
                    });
                    baris(ui, ada, t("Proyeksi RL"), &mut |ui| {
                        let nm = [t("RL tetap"), t("topografi"), t("permukaan pit")];
                        egui::ComboBox::from_id_salt("man_proj").width(90.0).selected_text(nm[m.proj]).show_ui(ui, |ui| {
                            for (i, n) in nm.iter().enumerate() {
                                ui.selectable_value(&mut m.proj, i, *n);
                            }
                        });
                        if m.proj == 0 {
                            angka_isi(ui, &mut m.rl, -5000.0..=9000.0, "");
                        }
                        Op::Proyeksi(match m.proj { 0 => Proyeksi::Rl(m.rl), 1 => Proyeksi::Topo, _ => Proyeksi::Pit })
                    });
                    for salin in [false, true] {
                        baris(ui, ada, if salin { t("Salin") } else { t("Geser") }, &mut |ui| {
                            for (i, n) in ["E", "N", "RL"].iter().enumerate() {
                                ui.label(*n);
                                ui.add(egui::DragValue::new(&mut m.g[i]).speed(0.1));
                            }
                            if salin { Op::Salin(m.g) } else { Op::Geser(m.g) }
                        });
                    }
                    baris(ui, true, t("Perbaiki ujung lepas"), &mut |ui| { angka_isi(ui, &mut m.fix, 0.1..=50.0, " m"); Op::Perbaiki(m.fix) });
                });
                ui.horizontal(|ui| {
                    ui.checkbox(&mut m.sorot, t("Sorot ujung lepas, celah >"));
                    angka_isi(ui, &mut m.tol, 0.05..=50.0, " m");
                    if m.sorot {
                        ui.small(format!("{}", m.lepas.len()));
                    }
                });
            });
            egui::CollapsingHeader::new(t("Trim string & Overcut")).show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(t("Hapus bagian"));
                    ui.radio_value(&mut self.man.trim_luar, false, t("di dalam poligon"));
                    ui.radio_value(&mut self.man.trim_luar, true, t("di luar poligon"));
                });
                ui.horizontal_wrapped(|ui| {
                    let on = self.dig.aktif == Some("man");
                    let lb = if on { format!("✓ {}", t("Selesai")) } else { t("✎ Gambar poligon").to_string() };
                    if ui.selectable_label(on, lb).clicked() {
                        if on { self.dig_selesai() } else { self.dig_mulai("man") }
                    }
                    if let Some(p) = &self.man.poligon {
                        ui.small(tr!("Batas: {} titik", p.len()));
                        if ui.small_button("✖").clicked() {
                            self.man.poligon = None;
                        }
                    }
                    ui.checkbox(&mut self.man.trim_simpan, t("simpan poligon pemotong"));
                    if ui.add_enabled(self.man.poligon.is_some() || self.man.pilih.len() == 1, egui::Button::new(t("Terapkan"))).on_hover_text(t("Pemotong: poligon yang digambar, atau satu string poligon terpilih.")).clicked() {
                        op = Some(Op::Trim { poligon: self.man.poligon.clone(), sisa_dalam: self.man.trim_luar, simpan_pemotong: self.man.trim_simpan });
                    }
                });
                ui.horizontal_wrapped(|ui| {
                    ui.label(t("Overcut, toleransi"));
                    ui.add(egui::DragValue::new(&mut self.man.oc_tol).speed(0.05).range(0.0..=20.0).suffix(" m"));
                    ui.checkbox(&mut self.man.oc_batas, t("string batas zona"));
                    if ui.button(t("Terapkan")).on_hover_text(t("Bagian desain di atas topografi aktual (sudah tergali melewati desain) dipotong.")).clicked() {
                        op = Some(Op::Overcut { tol: self.man.oc_tol, batas: self.man.oc_batas });
                    }
                });
            });
        }
        if let Some(o) = op {
            let trim = matches!(o, Op::Trim { .. });
            if self.man_op(o) && trim {
                self.man.poligon = None;
            }
        }
        ui.horizontal_wrapped(|ui| {
            let bisa = self.pf.hasil.is_some() && !self.et.ubah;
            if ui.add_enabled(bisa, egui::Button::selectable(self.man.kuas, t("Kuas Dinding"))).on_hover_text(t("Sapukan kuas di dinding pit: dinding di bawah kuas digeser, bench & jalan dibangun ulang sejajar.")).clicked() {
                self.man.kuas = !self.man.kuas;
                self.man.sapuan.clear();
                if self.man.kuas {
                    self.et = Default::default();
                    self.man_lepas();
                    self.dig_batal();
                    self.pesan = t("Kuas Dinding: tahan tombol kiri dan sapukan di dinding pit; lepas = terapkan. Kamera: tombol kanan / roda.").into();
                }
            }
            if self.man.kuas {
                ui.radio_value(&mut self.man.kuas_masuk, false, t("keluar"));
                ui.radio_value(&mut self.man.kuas_masuk, true, t("ke dalam"));
                ui.label(t("Jarak"));
                ui.add(egui::DragValue::new(&mut self.man.kuas_d).speed(0.5).range(0.5..=200.0).suffix(" m"));
                ui.label(t("Jari-jari"));
                ui.add(egui::DragValue::new(&mut self.man.kuas_r).speed(0.5).range(3.0..=500.0).suffix(" m"));
            }
        });
    }

    /// Kait uji `PITSTUDIO_MANUAL`: perintah dipisah `;` — `pilih:i,j` · `offset:d,dz,salin` · `geser:e,n,rl` · `kurangi:t` ·
    /// `overcut:t` · `trim:e,n,e,n,…` (hapus di luar) · `hapus` · `perbarui` · `kuas:d,r,masuk,e,n,e,n,…`
    pub(super) fn man_kait(&mut self, v: &str) {
        for c in v.split(';') {
            let (nm, a) = c.split_once(':').unwrap_or((c, ""));
            let a: Vec<f64> = a.split(',').filter_map(|x| x.trim().parse().ok()).collect();
            let g = |i: usize| a.get(i).copied().unwrap_or(0.0);
            let titik = |k: usize| a.get(k..).unwrap_or(&[]).chunks_exact(2).map(|p| [p[0], p[1]]).collect::<Vec<_>>();
            if !self.et.aktif && nm != "kuas" {
                self.et_mulai();
            }
            match nm {
                "pilih" => self.man.pilih = a.iter().map(|x| *x as usize).collect(),
                "offset" => { self.man_op(Op::Offset { d: g(0), dz: g(1), salin: g(2) > 0.0 }); }
                "geser" => { self.man_op(Op::Geser([g(0), g(1), g(2)])); }
                "kurangi" => { self.man_op(Op::Kurangi(g(0))); }
                "overcut" => { self.man_op(Op::Overcut { tol: g(0), batas: true }); }
                "trim" => { self.man_op(Op::Trim { poligon: Some(titik(0)), sisa_dalam: true, simpan_pemotong: false }); }
                "hapus" => { self.man_op(Op::Hapus); }
                "perbarui" => self.et_perbarui(),
                "kuas" => {
                    (self.man.kuas, self.man.kuas_d, self.man.kuas_r, self.man.kuas_masuk) = (true, g(0), g(1), g(2) > 0.0);
                    self.sapu(titik(3));
                }
                _ => {}
            }
            println!("MANUAL {nm} → {}", self.pesan);
        }
    }
}

#[cfg(test)]
mod uji {
    use super::*;

    fn ke(p: P3) -> Option<egui::Pos2> {
        Some(egui::pos2(p[0] as f32, p[1] as f32))
    }

    #[test]
    fn pilih_banyak_string() {
        let mut p = vec![3];
        klik_pilih(&mut p, 5, true);
        assert_eq!(p, [3, 5]);
        klik_pilih(&mut p, 3, true);
        assert_eq!(p, [5]);
        klik_pilih(&mut p, 1, false);
        assert_eq!(p, [1]);
    }

    #[test]
    fn ruas_dan_snap_layar() {
        let s = vec![vec![[0.0, 0.0, 1.0], [100.0, 0.0, 3.0], [100.0, 100.0, 5.0]], vec![[0.0, 50.0, 9.0], [60.0, 50.0, 9.0]]];
        // ruas kedua string 0, posisi tengah
        assert_eq!(ruas_terdekat(&s, egui::pos2(95.0, 50.0), 8.0, &ke, None), Some((0, 1, 0.5)));
        assert_eq!(ruas_terdekat(&s, egui::pos2(80.0, 50.0), 8.0, &ke, None), None);
        // titik string lain diutamakan; titik yang diseret sendiri tidak dihitung
        assert_eq!(snap_seret(&s, (0, 1), egui::pos2(62.0, 51.0), Snap::Auto, &ke), Some([60.0, 50.0, 9.0]));
        assert_eq!(snap_seret(&s, (0, 1), egui::pos2(100.0, 2.0), Snap::Titik, &ke), None);
        // garis: titik (30,50) di string 1; ruas yang menempel ke titik yang diseret dilewati
        assert_eq!(snap_seret(&s, (0, 1), egui::pos2(30.0, 55.0), Snap::Auto, &ke), Some([30.0, 50.0, 9.0]));
        assert_eq!(snap_seret(&s, (0, 1), egui::pos2(50.0, 2.0), Snap::Garis, &ke), None);
        assert_eq!(snap_seret(&s, (0, 1), egui::pos2(62.0, 51.0), Snap::Mati, &ke), None);
        // cincin: ujung kembar titik yang diseret tidak dihitung
        let c = vec![vec![[0.0, 0.0, 1.0], [50.0, 0.0, 1.0], [50.0, 50.0, 1.0], [0.0, 0.0, 1.0]]];
        assert_eq!(snap_seret(&c, (0, 0), egui::pos2(1.0, 1.0), Snap::Titik, &ke), None);
    }
}
