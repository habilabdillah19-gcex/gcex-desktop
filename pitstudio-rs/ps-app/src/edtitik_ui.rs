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
    /// Sambung: ujung A menunggu klik ujung B
    pub smb: Option<(usize, usize)>,
    /// Sambung dengan celah > 50 m menunggu klik kedua di ujung yang sama (`confirm` a56)
    pub jauh: Option<(usize, usize)>,
    /// indeks string topografi untuk snap saat menyeret
    pub topo: Vec<ps_core::digit::IdxTopo>,
}

pub(crate) fn tertutup(s: &[P3]) -> bool {
    s.len() > 3 && s[0] == s[s.len() - 1]
}

/// `ekDo('snap')`: titik string lain terdekat (jarak datar < 15 m) dari titik `vi` string `si` → (titik, jarak)
pub(crate) fn snap_l(s: &[Vec<P3>], si: usize, vi: usize) -> Option<(P3, f64)> {
    let p = s[si][vi];
    let mut best: Option<P3> = None;
    let mut bd = 15.0f64;
    for (j, q) in s.iter().enumerate() {
        if j == si {
            continue;
        }
        for r in q {
            let d = (r[0] - p[0]).hypot(r[1] - p[1]);
            if d < bd {
                bd = d;
                best = Some(*r);
            }
        }
    }
    best.map(|b| (b, bd))
}

/// jarak datar dua titik (string, titik)
fn celah(s: &[Vec<P3>], a: (usize, usize), b: (usize, usize)) -> f64 {
    let (p, q) = (s[a.0][a.1], s[b.0][b.1]);
    (p[0] - q[0]).hypot(p[1] - q[1])
}
/// Sambung lewat celah > 50 m hampir pasti salah klik: minta klik kedua di ujung yang sama.
fn perlu_yakin(g: f64, a: (usize, usize), b: (usize, usize), sudah: Option<(usize, usize)>) -> bool {
    g > 50.0 && a != b && sudah != Some(b)
}

/// `smbJoin(a,b)` untuk dua string berbeda: ujung yang dipilih disambung (A berakhir di ujung a, B mulai di ujung b),
/// titik kembar (< 5 cm) dibuang, celah awal-akhir ≤ 1 m ditutup. String B dihapus. → (celah, ditutup)
pub(crate) fn sambung_l(s: &mut Vec<Vec<P3>>, a: (usize, usize), b: (usize, usize)) -> (f64, bool) {
    let mut pa = s[a.0].clone();
    let mut pb = s[b.0].clone();
    if a.1 == 0 {
        pa.reverse();
    }
    if b.1 != 0 {
        pb.reverse();
    }
    let gap = (pa[pa.len() - 1][0] - pb[0][0]).hypot(pa[pa.len() - 1][1] - pb[0][1]);
    if gap < 0.05 {
        pb.remove(0);
    }
    let mut j = pa;
    j.extend(pb);
    let n = j.len();
    let mut tutup = false;
    if n > 3 && (j[0][0] - j[n - 1][0]).hypot(j[0][1] - j[n - 1][1]) <= 1.0 {
        j[n - 1] = j[0];
        tutup = true;
    }
    s[a.0] = j;
    s.remove(b.0);
    (gap, tutup)
}

/// Indeks satu-satunya string bench (datar, tertutup, RL tetap) yang berubah dari `l` ke `s`.
fn satu_bench_berubah(l: &[Vec<P3>], s: &[Vec<P3>], bench: &[usize]) -> Result<usize, &'static str> {
    if l.len() != s.len() {
        return Err("String sudah diputus atau disambung: tekan Perbarui permukaan dulu, lalu seret titik satu string bench.");
    }
    let ubah: Vec<usize> = (0..l.len()).filter(|&i| l[i] != s[i]).collect();
    match ubah[..] {
        [] => Err("Seret titik pada satu string bench dulu."),
        [i] if bench.contains(&i) && tertutup(&s[i]) && s[i].iter().all(|p| (p[2] - s[i][0][2]).abs() < 0.25) => Ok(i),
        [_] => Err("Bangun ulang hanya untuk string crest / toe tertutup yang datar. Untuk string lain pakai Perbarui permukaan."),
        _ => Err("Lebih dari satu string berubah: bangun ulang satu string bench dalam satu langkah, atau pakai Perbarui permukaan."),
    }
}

impl App {
    pub(super) fn et_mulai(&mut self) {
        let Some(h) = &self.pf.hasil else { return };
        self.et = EtUi { aktif: true, s: h.hasil.s.iter().map(|q| q.pts.clone()).collect(), t: h.hasil.s.iter().map(|q| q.t.clone()).collect(), topo: self.idx_topo(), ..Default::default() };
        self.man_lepas();
        self.man.kuas = false;
        self.dig_batal();
        self.pesan = t("Edit titik: klik titik string · seret = pindah · Delete = hapus · I = sisip · B = putus · S = snap · J = sambung · Ctrl+Z / Ctrl+Y · Esc = lepas.").into();
    }

    pub(super) fn et_simpan_undo(&mut self) {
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
        if !self.et.aktif || self.dig.aktif.is_some() {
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
            // letak saat ditekan: seretan cepat sudah menjauh dari titik ketika egui mengenalinya sebagai seret
            if let (Some(m), Some(sel)) = (ui.input(|i| i.pointer.press_origin()).or(m), self.et.sel) {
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
                        let mut p = [q.x as f64 + o[0], q.y as f64 + o[1], z];
                        // snap ke string pit lain (a20 mvSnap), selain itu ke string topografi; Alt = tanpa snap
                        if self.man.snap != manual_ui::Snap::Mati && !ui.input(|i| i.modifiers.alt) {
                            let ke = self.et_proyeksi(rect, vp);
                            if let Some(c) = manual_ui::snap_seret(&self.et.s, (si, vi), m, self.man.snap, &ke) {
                                p = [c[0], c[1], if self.man.snap_rl { c[2] } else { z }];
                            } else if let Some(c) = self.dga.st.then(|| ps_core::digit::topo_snap(&self.et.topo, p[0], p[1], 3.0)).flatten() {
                                p = [c.0, c.1, z];
                            }
                        }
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
                let h = dekat(self, m);
                let tambah = ui.input(|i| i.modifiers.shift || i.modifiers.command);
                if self.et.smb.is_none() {
                    let ruas = manual_ui::ruas_terdekat(&self.et.s, m, 10.0, &self.et_proyeksi(rect, vp), None);
                    if self.man_klik(resp.double_clicked(), tambah, h, ruas) {
                        return true;
                    }
                }
                if let (Some(a), Some(b)) = (self.et.smb, h) {
                    let g = celah(&self.et.s, a, b);
                    if perlu_yakin(g, a, b, self.et.jauh) {
                        self.et.jauh = Some(b);
                        self.pesan = tr!("Kedua ujung berjarak {} m, kemungkinan salah klik. Klik ujung itu sekali lagi untuk tetap menyambung, Esc = batal.", angka(g, 1));
                        return true;
                    }
                    self.et.smb = None;
                    self.et.jauh = None;
                    self.et_sambung(a, b);
                } else {
                    self.et.sel = h;
                }
            }
            return true;
        }
        false
    }

    /// Batalkan (`false`) / ulangi (`true`) satu langkah.
    pub(super) fn et_urung(&mut self, ulang: bool) {
        let Some(l) = (if ulang { self.et.redo.pop() } else { self.et.undo.pop() }) else { return };
        let kini = (std::mem::replace(&mut self.et.s, l.0), std::mem::replace(&mut self.et.t, l.1));
        if ulang { self.et.undo.push(kini) } else { self.et.redo.push(kini) }
        self.et.sel = None;
        self.et.ubah = true;
        self.man_lepas();
    }

    pub(super) fn et_kunci(&mut self, ctx: &egui::Context) {
        if !self.et.aktif || self.dig.aktif.is_some() || ctx.egui_wants_keyboard_input() {
            return;
        }
        let (del, ins, brk, z, y, esc, sn, jn) = ctx.input(|i| {
            let c = i.modifiers.command;
            (
                i.key_pressed(egui::Key::Delete),
                i.key_pressed(egui::Key::I),
                i.key_pressed(egui::Key::B),
                c && i.key_pressed(egui::Key::Z),
                c && i.key_pressed(egui::Key::Y),
                i.key_pressed(egui::Key::Escape),
                i.key_pressed(egui::Key::S),
                i.key_pressed(egui::Key::J),
            )
        });
        if esc {
            self.et.sel = None;
            self.et.smb = None;
            self.et.jauh = None;
            self.man_lepas();
        }
        if sn {
            self.et_snap();
        }
        if jn {
            self.et_sambung_mulai();
        }
        if z {
            self.et_urung(false);
        }
        if y {
            self.et_urung(true);
        }
        if del && !self.man_delete() {
            self.et_hapus();
        }
        if ins {
            self.et_sisip();
        }
        if brk {
            self.et_putus();
        }
    }

    /// `ekDo('snap')`: titik terpilih ke titik string lain terdekat (≤ 15 m, jarak datar)
    pub(super) fn et_snap(&mut self) {
        let Some((si, vi)) = self.et.sel else { return };
        let Some((b, bd)) = snap_l(&self.et.s, si, vi) else {
            self.pesan = t("Tidak ada titik string lain dalam 15 m.").into();
            return;
        };
        self.et_simpan_undo();
        let s = &mut self.et.s[si];
        let n = s.len();
        let tutup = tertutup(s);
        s[vi] = b;
        if tutup && vi == 0 {
            s[n - 1] = b;
        } else if tutup && vi == n - 1 {
            s[0] = b;
        }
        self.pesan = tr!("Snap titik {} ({} m).", vi + 1, angka(bd, 1));
    }

    pub(super) fn et_sambung_mulai(&mut self) {
        let Some((si, vi)) = self.et.sel else {
            self.pesan = t("Pilih ujung string A dulu.").into();
            return;
        };
        let s = &self.et.s[si];
        if tertutup(s) {
            self.pesan = t("String itu poligon tertutup — tidak punya ujung. Putus dulu.").into();
            return;
        }
        if vi != 0 && vi + 1 != s.len() {
            self.pesan = t("Pilih titik UJUNG string.").into();
            return;
        }
        self.et.smb = Some((si, vi));
        self.et.jauh = None;
        self.pesan = t("Sambung: klik ujung string B (ujung lain string yang sama = tutup menjadi poligon).").into();
    }

    /// `smbJoin(a,b)`: ujung yang diklik disambung; kedua ujung string sama → poligon; celah ≤ 1 m → ditutup
    pub(super) fn et_sambung(&mut self, a: (usize, usize), b: (usize, usize)) {
        let ujung = |s: &Vec<P3>, v: usize| !tertutup(s) && (v == 0 || v + 1 == s.len());
        if !ujung(&self.et.s[b.0], b.1) {
            self.pesan = t("Klik lebih dekat ke ujung string.").into();
            return;
        }
        if a.0 == b.0 {
            let s = &self.et.s[a.0];
            if s.len() < 3 {
                self.pesan = t("String terlalu pendek untuk ditutup.").into();
                return;
            }
            self.et_simpan_undo();
            let s = &mut self.et.s[a.0];
            let p0 = s[0];
            s.push(p0);
            self.pesan = t("Kedua ujung disambung → poligon.").into();
            self.et.sel = None;
            return;
        }
        self.et_simpan_undo();
        let (gap, tutup) = sambung_l(&mut self.et.s, a, b);
        if b.0 < self.et.t.len() {
            self.et.t.remove(b.0);
        }
        self.et.sel = None;
        self.pesan = if tutup {
            tr!("Sambung 2 string (celah {} m) dan ditutup menjadi poligon.", angka(gap, 1))
        } else {
            tr!("Sambung 2 string (celah {} m).", angka(gap, 1))
        };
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
        let Some(pj) = self.pit_edit() else { return };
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

    /// Edit titik → bangun ulang bench dari string yang diseret (a6 runEdit dengan titik bebas).
    pub(super) fn et_bangun_ulang(&mut self) {
        let Some(h) = self.pf.hasil.clone() else { return };
        let l: Vec<Vec<P3>> = h.hasil.s.iter().map(|q| q.pts.clone()).collect();
        let bench: Vec<usize> = ps_core::desain::edit::daftar_bench(&l).iter().map(|x| x.0).collect();
        match satu_bench_berubah(&l, &self.et.s, &bench) {
            Ok(i) => {
                let q = self.et.s[i].clone();
                self.bentuk_ulang_dari(i, Some(q));
                self.et.ubah = false;
            }
            Err(e) => self.pesan = t(e).into(),
        }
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
        ui.small(RichText::new(t("Edit titik: pindah / hapus / sisip titik dan putus string langsung di 3D, lalu perbarui permukaan.")).color(redup()));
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
                if ui.add_enabled(sel, egui::Button::new(t("Snap"))).on_hover_text(t("ke titik string lain terdekat (≤ 15 m) · S")).clicked() {
                    self.et_snap();
                }
                if ui.add_enabled(sel, egui::Button::new(t("Sambung"))).on_hover_text(t("pilih ujung A, lalu klik ujung B · J")).clicked() {
                    self.et_sambung_mulai();
                }
                if ui.add_enabled(sel, egui::Button::new(t("Putus"))).clicked() {
                    self.et_putus();
                }
                if ui.add_enabled(!self.et.undo.is_empty(), egui::Button::new("↶")).clicked() {
                    self.et_urung(false);
                }
                if ui.add_enabled(!self.et.redo.is_empty(), egui::Button::new("↷")).clicked() {
                    self.et_urung(true);
                }
                if ui.add_enabled(self.et.ubah && self.pf.jalan.is_none(), egui::Button::new(t("Perbarui permukaan"))).clicked() {
                    self.et_perbarui();
                }
                if ui
                    .add_enabled(self.et.ubah && self.pf.jalan.is_none(), egui::Button::new(t("Bangun ulang bench")))
                    .on_hover_text(t("Bentuk baru satu string bench tertutup diteruskan ke bench di bawahnya sampai lantai; jalan lama diteruskan"))
                    .clicked()
                {
                    self.et_bangun_ulang();
                }
                if ui.button(t("Selesai")).clicked() {
                    self.et = EtUi::default();
                    self.man_lepas();
                }
            }
        });
        if let Some((si, vi)) = self.et.sel {
            if let Some(v) = self.et.s.get(si).and_then(|s| s.get(vi)) {
                ui.small(RichText::new(tr!("Titik {} · string {} · E {} N {} RL {}", vi + 1, si + 1, angka(v[0], 2), angka(v[1], 2), angka(v[2], 1))).color(redup()));
            }
        }
        self.man_panel(ui);
    }
}

#[cfg(test)]
mod uji {
    use super::*;

    #[test]
    fn snap_ke_titik_terdekat_string_lain() {
        let s = vec![vec![[0.0, 0.0, 10.0], [10.0, 0.0, 10.0]], vec![[12.0, 3.0, 5.0], [30.0, 0.0, 5.0]], vec![[0.0, 0.0, 0.0]]];
        // titik string sendiri tidak dihitung; string 2 (0,0,0) berjarak 0 dari titik 0 → menang
        assert_eq!(snap_l(&s, 0, 0), Some(([0.0, 0.0, 0.0], 0.0)));
        // titik (10,0): terdekat (12,3) ≈ 3,61 m, RL ikut titik target
        let (p, d) = snap_l(&s, 0, 1).unwrap();
        assert_eq!(p, [12.0, 3.0, 5.0]);
        assert!((d - 13f64.sqrt()).abs() < 1e-12);
        // > 15 m → tidak ada
        assert_eq!(snap_l(&[vec![[0.0, 0.0, 0.0]], vec![[20.0, 0.0, 0.0]]], 0, 0), None);
    }

    #[test]
    fn bangun_ulang_hanya_satu_string_bench() {
        let r = |z: f64, a: f64| vec![[0.0, 0.0, z], [a, 0.0, z], [a, a, z], [0.0, a, z], [0.0, 0.0, z]];
        let l = vec![r(100.0, 50.0), r(110.0, 60.0), vec![[0.0, 0.0, 100.0], [5.0, 0.0, 110.0]]];
        let b = [0, 1];
        assert!(satu_bench_berubah(&l, &l, &b).is_err());
        let mut s = l.clone();
        s[1][1][0] = 72.0;
        assert_eq!(satu_bench_berubah(&l, &s, &b), Ok(1));
        s[0][1][0] = 55.0;
        assert!(satu_bench_berubah(&l, &s, &b).is_err(), "dua string");
        let mut s = l.clone();
        s[2][1][0] = 9.0;
        assert!(satu_bench_berubah(&l, &s, &b).is_err(), "string jalan");
        s.pop();
        assert!(satu_bench_berubah(&l, &s, &b).is_err(), "jumlah string berubah");
    }

    #[test]
    fn celah_jauh_minta_konfirmasi() {
        let s = vec![vec![[0.0, 0.0, 1.0], [5.0, 0.0, 1.0]], vec![[56.0, 0.0, 1.0], [54.0, 0.0, 1.0]]];
        let g = |b| celah(&s, (0, 1), (1, b));
        assert_eq!((g(0), g(1)), (51.0, 49.0));
        assert!(perlu_yakin(g(0), (0, 1), (1, 0), None));
        assert!(!perlu_yakin(g(0), (0, 1), (1, 0), Some((1, 0))), "klik kedua di ujung yang sama = lanjut");
        assert!(perlu_yakin(g(0), (0, 1), (1, 0), Some((1, 1))));
        assert!(!perlu_yakin(g(1), (0, 1), (1, 1), None));
    }

    #[test]
    fn sambung_ujung_yang_dipilih() {
        // A ujung awal (0) disambung ke B ujung akhir: A dibalik, B dibalik → urutan A..., B...
        let mut s = vec![vec![[0.0, 0.0, 1.0], [5.0, 0.0, 1.0]], vec![[20.0, 0.0, 1.0], [-3.0, 0.0, 1.0]]];
        let (g, tt) = sambung_l(&mut s, (0, 0), (1, 1));
        assert_eq!(s.len(), 1);
        assert_eq!(s[0], vec![[5.0, 0.0, 1.0], [0.0, 0.0, 1.0], [-3.0, 0.0, 1.0], [20.0, 0.0, 1.0]]);
        assert!((g - 3.0).abs() < 1e-12 && !tt);
        // titik kembar dibuang & celah awal-akhir ≤ 1 m ditutup menjadi poligon
        let mut s = vec![
            vec![[0.0, 0.0, 0.0], [10.0, 0.0, 0.0], [10.0, 10.0, 0.0]],
            vec![[10.0, 10.0, 0.0], [0.0, 10.0, 0.0], [0.5, 0.5, 0.0]],
            vec![[99.0, 99.0, 0.0]],
        ];
        let (g, tt) = sambung_l(&mut s, (0, 2), (1, 0));
        assert!(g < 0.05 && tt);
        assert_eq!(s.len(), 2);
        assert_eq!(s[0], vec![[0.0, 0.0, 0.0], [10.0, 0.0, 0.0], [10.0, 10.0, 0.0], [0.0, 10.0, 0.0], [0.0, 0.0, 0.0]]);
        assert_eq!(s[1], vec![[99.0, 99.0, 0.0]]);
    }
}
