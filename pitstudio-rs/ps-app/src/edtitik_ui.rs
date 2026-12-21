//! Edit titik string pit (padanan a14 Edit Manual + a65 mouse & keyboard Pit Studio HTML): klik titik = pilih, seret =
//! pindah (RL titik tetap), Delete = hapus titik, I = sisip titik di tengah ruas berikutnya, B = putus string di titik ini,
//! Ctrl+Z / Ctrl+Y = urungkan / ulangi, Esc = lepas pilihan. *Perbarui permukaan* → `pit_final::dari_string`.
use super::*;
use std::sync::Mutex;

type P3 = [f64; 3];

#[derive(Default)]
pub struct EtUi {
    pub aktif: bool,
    pub s: Vec<Vec<P3>>,
    /// tipe string (crest/toe/floor/road…) sejajar `s`; string baru hasil Putus mewarisi tipe induknya
    pub t: Vec<String>,
    /// (string, titik)
    pub sel: Option<(usize, usize)>,
    pub seret: bool,
    pub undo: Vec<(Vec<Vec<P3>>, Vec<String>)>,
    pub redo: Vec<(Vec<Vec<P3>>, Vec<String>)>,
    pub ubah: bool,
}

fn tertutup(s: &[P3]) -> bool {
    s.len() > 3 && s[0] == s[s.len() - 1]
}

impl App {
    pub(super) fn et_mulai(&mut self) {
        let Some(h) = &self.pf.hasil else { return };
        self.et = EtUi { aktif: true, s: h.hasil.s.iter().map(|q| q.pts.clone()).collect(), t: h.hasil.s.iter().map(|q| q.t.clone()).collect(), ..Default::default() };
        self.dig_batal();
        self.pesan = t("Edit titik: klik titik string · seret = pindah · Delete = hapus · I = sisip · B = putus · Ctrl+Z / Ctrl+Y · Esc = lepas.").into();
    }

    fn et_simpan_undo(&mut self) {
        self.et.undo.push((self.et.s.clone(), self.et.t.clone()));
        if self.et.undo.len() > 100 {
            self.et.undo.remove(0);
        }
        self.et.redo.clear();
        self.et.ubah = true;
    }

    fn et_proyeksi(&self, rect: egui::Rect, vp: Mat4) -> impl Fn(P3) -> Option<egui::Pos2> + '_ {
        let o = self.proyek.pusat();
        move |p: P3| {
            let c = vp * Vec4::new((p[0] - o[0]) as f32, (p[1] - o[1]) as f32, (p[2] - o[2]) as f32, 1.0);
            if c.w <= 1e-6 {
                return None;
            }
            Some(egui::pos2(rect.left() + (c.x / c.w + 1.0) / 2.0 * rect.width(), rect.top() + (1.0 - c.y / c.w) / 2.0 * rect.height()))
        }
    }

    /// Masukan 3D saat Edit titik aktif; `true` = kejadian dipakai (kamera tidak diputar).
    pub(super) fn et_masukan(&mut self, ui: &egui::Ui, resp: &egui::Response, rect: egui::Rect, vp: Mat4) -> bool {
        if !self.et.aktif {
            return false;
        }
        let m = resp.interact_pointer_pos().or(resp.hover_pos());
        let dekat = |app: &Self, m: egui::Pos2| -> Option<(usize, usize)> {
            let ke = app.et_proyeksi(rect, vp);
            let mut best: Option<(usize, usize)> = None;
            let mut bd = 10.0f32;
            for (si, s) in app.et.s.iter().enumerate() {
                for (vi, p) in s.iter().enumerate() {
                    if let Some(q) = ke(*p) {
                        let d = q.distance(m);
                        if d < bd {
                            bd = d;
                            best = Some((si, vi));
                        }
                    }
                }
            }
            best
        };
        if resp.drag_started_by(egui::PointerButton::Primary) {
            if let (Some(m), Some(sel)) = (m, self.et.sel) {
                if dekat(self, m) == Some(sel) {
                    self.et_simpan_undo();
                    self.et.seret = true;
                }
            }
        }
        if self.et.seret {
            if let (Some(m), Some((si, vi))) = (m, self.et.sel) {
                let z = self.et.s[si][vi][2];
                let nx = (m.x - rect.left()) / rect.width() * 2.0 - 1.0;
                let ny = 1.0 - (m.y - rect.top()) / rect.height() * 2.0;
                let inv = vp.inverse();
                let a = inv * Vec4::new(nx, ny, 0.0, 1.0);
                let b = inv * Vec4::new(nx, ny, 1.0, 1.0);
                let (a, b) = (a.truncate() / a.w, b.truncate() / b.w);
                let d = (b - a).normalize();
                let o = self.proyek.pusat();
                let zl = (z - o[2]) as f32;
                if d.z.abs() > 1e-6 {
                    let tt = (zl - a.z) / d.z;
                    if tt > 0.0 {
                        let q = a + d * tt;
                        let p = [q.x as f64 + o[0], q.y as f64 + o[1], z];
                        let s = &mut self.et.s[si];
                        let tutup = tertutup(s);
                        let n = s.len();
                        s[vi] = p;
                        if tutup && vi == 0 {
                            s[n - 1] = p;
                        } else if tutup && vi == n - 1 {
                            s[0] = p;
                        }
                    }
                }
            }
            if resp.drag_stopped() || !ui.input(|i| i.pointer.primary_down()) {
                self.et.seret = false;
            }
            return true;
        }
        if resp.clicked() {
            if let Some(m) = m {
                self.et.sel = dekat(self, m);
            }
            return true;
        }
        false
    }

    pub(super) fn et_kunci(&mut self, ctx: &egui::Context) {
        if !self.et.aktif || ctx.egui_wants_keyboard_input() {
            return;
        }
        let (del, ins, brk, z, y, esc) = ctx.input(|i| {
            let c = i.modifiers.command;
            (
                i.key_pressed(egui::Key::Delete),
                i.key_pressed(egui::Key::I),
                i.key_pressed(egui::Key::B),
                c && i.key_pressed(egui::Key::Z),
                c && i.key_pressed(egui::Key::Y),
                i.key_pressed(egui::Key::Escape),
            )
        });
        if esc {
            self.et.sel = None;
        }
        if z {
            if let Some(s) = self.et.undo.pop() {
                {
                    let t0 = std::mem::replace(&mut self.et.t, s.1);
                    self.et.redo.push((std::mem::replace(&mut self.et.s, s.0), t0));
                }
                self.et.sel = None;
            }
        }
        if y {
            if let Some(s) = self.et.redo.pop() {
                {
                    let t0 = std::mem::replace(&mut self.et.t, s.1);
                    self.et.undo.push((std::mem::replace(&mut self.et.s, s.0), t0));
                }
                self.et.sel = None;
            }
        }
        if del {
            self.et_hapus();
        }
        if ins {
            self.et_sisip();
        }
        if brk {
            self.et_putus();
        }
    }

    pub(super) fn et_hapus(&mut self) {
        let Some((si, vi)) = self.et.sel else { return };
        let s = &self.et.s[si];
        let tutup = tertutup(s);
        if s.len() <= if tutup { 4 } else { 2 } {
            self.pesan = t("Titik terlalu sedikit untuk dihapus.").into();
            return;
        }
        self.et_simpan_undo();
        let s = &mut self.et.s[si];
        if tutup && (vi == 0 || vi == s.len() - 1) {
            s.remove(0);
            let n = s.len();
            s[n - 1] = s[0];
        } else {
            s.remove(vi);
        }
        self.et.sel = None;
    }

    pub(super) fn et_sisip(&mut self) {
        let Some((si, vi)) = self.et.sel else { return };
        if vi + 1 >= self.et.s[si].len() {
            return;
        }
        self.et_simpan_undo();
        let s = &mut self.et.s[si];
        let (a, b) = (s[vi], s[vi + 1]);
        s.insert(vi + 1, [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0, (a[2] + b[2]) / 2.0]);
        self.et.sel = Some((si, vi + 1));
    }

    pub(super) fn et_putus(&mut self) {
        let Some((si, vi)) = self.et.sel else { return };
        let s = self.et.s[si].clone();
        self.et_simpan_undo();
        if tertutup(&s) {
            // cincin dibuka di titik ini: titik ini menjadi kedua ujung
            let r = &s[..s.len() - 1];
            let n = r.len();
            let k = vi % n;
            let mut o: Vec<P3> = (0..=n).map(|i| r[(k + i) % n]).collect();
            o.dedup();
            self.et.s[si] = o;
        } else {
            if vi == 0 || vi + 1 >= s.len() {
                self.et.undo.pop();
                return;
            }
            self.et.s[si] = s[..=vi].to_vec();
            self.et.s.push(s[vi..].to_vec());
            let tp = self.et.t.get(si).cloned().unwrap_or_else(|| "old".into());
            self.et.t.push(tp);
        }
        self.et.sel = None;
    }

    pub(super) fn et_perbarui(&mut self) {
        let Some(pj) = self.pit.clone() else { return };
        if self.pf.jalan.is_some() {
            return;
        }
        let l: Vec<(String, Vec<P3>)> = self.et.s.iter().enumerate().map(|(i, p)| (self.et.t.get(i).cloned().unwrap_or_else(|| "old".into()), p.clone())).collect();
        let vol0 = self.pf.hasil.as_ref().map_or(0.0, |h| h.vol.tot);
        let k: pit_ui::Kerja = Arc::new(Mutex::new(None));
        let k2 = k.clone();
        std::thread::spawn(move || {
            let r = std::panic::catch_unwind(|| {
                ps_core::pit_final::dari_string(&pj, &l).map(|mut p| {
                    let dv = p.vol.tot - vol0;
                    p.hasil.info = vec![tr!("Edit titik: {} string · {}{} m³ vs sebelumnya", l.len(), if dv >= 0.0 { "+" } else { "" }, angka(dv, 0))];
                    p
                })
            })
            .unwrap_or_else(|_| Err(t("galat internal saat memperbarui permukaan").into()));
            if let Ok(mut g) = k2.lock() {
                *g = Some(r);
            }
        });
        self.pf.jalan = Some(k);
        self.pf.edit_jalan = true;
        self.pf.galat.clear();
        self.et.ubah = false;
        self.pesan = t("Memperbarui permukaan…").into();
    }

    /// String yang diedit, titik, dan titik terpilih di atas 3D.
    pub(super) fn et_overlay_3d(&self, ui: &egui::Ui, rect: egui::Rect, vp: Mat4) {
        if !self.et.aktif {
            return;
        }
        let ke = self.et_proyeksi(rect, vp);
        let p = ui.painter().with_clip_rect(rect);
        let st = Stroke::new(1.5, Color32::from_rgb(0x1c, 0x7e, 0xd6));
        for (si, s) in self.et.s.iter().enumerate() {
            let q: Vec<egui::Pos2> = s.iter().filter_map(|v| ke(*v)).collect();
            let terpilih = self.et.sel.is_some_and(|x| x.0 == si);
            p.add(egui::Shape::line(q.clone(), if terpilih { Stroke::new(2.5, Color32::from_rgb(0xe0, 0x31, 0x31)) } else { st }));
            if terpilih {
                for c in &q {
                    p.circle_filled(*c, 3.0, Color32::from_rgb(0xe0, 0x31, 0x31));
                }
            }
        }
        if let Some((si, vi)) = self.et.sel {
            if let Some(c) = self.et.s.get(si).and_then(|s| s.get(vi)).and_then(|v| ke(*v)) {
                p.circle_stroke(c, 7.0, Stroke::new(2.0, Color32::from_rgb(0xe8, 0x59, 0x0c)));
            }
        }
    }

    /// Bagian panel Edit pit.
    pub(super) fn et_panel(&mut self, ui: &mut egui::Ui) {
        ui.small(RichText::new(t("Edit titik: pindah / hapus / sisip titik dan putus string langsung di 3D, lalu perbarui permukaan.")).color(MUT));
        ui.horizontal_wrapped(|ui| {
            if !self.et.aktif {
                if ui.add_enabled(self.pf.hasil.is_some() && self.pf.jalan.is_none(), egui::Button::new(t("✎ Edit titik"))).clicked() {
                    self.et_mulai();
                }
            } else {
                let sel = self.et.sel.is_some();
                if ui.add_enabled(sel, egui::Button::new(t("Hapus titik"))).clicked() {
                    self.et_hapus();
                }
                if ui.add_enabled(sel, egui::Button::new(t("Sisip"))).clicked() {
                    self.et_sisip();
                }
                if ui.add_enabled(sel, egui::Button::new(t("Putus"))).clicked() {
                    self.et_putus();
                }
                if ui.add_enabled(!self.et.undo.is_empty(), egui::Button::new("↶")).clicked() {
                    if let Some(s) = self.et.undo.pop() {
                        {
                    let t0 = std::mem::replace(&mut self.et.t, s.1);
                    self.et.redo.push((std::mem::replace(&mut self.et.s, s.0), t0));
                }
                    }
                }
                if ui.add_enabled(!self.et.redo.is_empty(), egui::Button::new("↷")).clicked() {
                    if let Some(s) = self.et.redo.pop() {
                        {
                    let t0 = std::mem::replace(&mut self.et.t, s.1);
                    self.et.undo.push((std::mem::replace(&mut self.et.s, s.0), t0));
                }
                    }
                }
                if ui.add_enabled(self.et.ubah && self.pf.jalan.is_none(), egui::Button::new(t("Perbarui permukaan"))).clicked() {
                    self.et_perbarui();
                }
                if ui.button(t("Selesai")).clicked() {
                    self.et = EtUi::default();
                }
            }
        });
        if let Some((si, vi)) = self.et.sel {
            if let Some(v) = self.et.s.get(si).and_then(|s| s.get(vi)) {
                ui.small(RichText::new(tr!("Titik {} · string {} · E {} N {} RL {}", vi + 1, si + 1, angka(v[0], 2), angka(v[1], 2), angka(v[2], 1))).color(MUT));
            }
        }
    }
}
