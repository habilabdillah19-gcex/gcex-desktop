//! Tampilan 3D perangkat-lunak: TIN ber-hillshade (topografi, pit, shell) + vein tembus pandang + blok kadar (`raster3d.rs`), sampel bor.
//! Topografi berlubang di tapak pit dan shell, sehingga galian terlihat dari atas. Peta denah memakai pemandangan yang sama dari atas.
use crate::raster3d::*;
use crate::tema::*;
use crate::*;
use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, Sense, Stroke, Vec2};
use pso_core::ekspor::permukaan_shell;
use pso_core::permukaan::{raster_permukaan, GridXY};
use std::hash::{Hash, Hasher};
use std::sync::Arc;

/// Geometri 3D siap lukis; dibangun ulang hanya bila data, shell atau pilihan bloknya berubah.
pub struct Cache3 { kunci_tetap: u64, kunci: u64, tetap: Arc<Tetap>, shell: Option<(Tin, Bidang)>, blok: Tin,
    /// (sampel berwarna kadar, collar), relatif origin model
    bor: [Vec<([f32; 3], [f32; 3])>; 2] }
/// Bagian yang hanya bergantung pada berkas masukan & model (membaca DTM besar butuh waktu).
struct Tetap { topo: Tin, pit: Option<(Tin, Bidang)>, wf: Tin, /** permukaan sekarang: pit bila ada, selain itu topografi */ dasar: Bidang }

/// collar eksplorasi (merah muda, tidak tenggelam di topografi hijau); collar GC putih
const COLLAR_EXP: [f32; 3] = [1.0, 0.25, 0.85];
pub struct Kamera { pub kanan: [f64; 3], pub atas: [f64; 3], pub maju: [f64; 3], pub pusat: [f64; 3], pub skala: f64, pub c: Pos2 }
impl Kamera {
    /// Titik dunia (sudah dinormalisasi) → (x layar, y layar, kedalaman).
    pub fn proy(&self, p: [f64; 3]) -> (Pos2, f64) {
        let d = [p[0] - self.pusat[0], p[1] - self.pusat[1], p[2] - self.pusat[2]];
        let dot = |a: [f64; 3]| a[0] * d[0] + a[1] * d[1] + a[2] * d[2];
        (Pos2::new(self.c.x + (dot(self.kanan) * self.skala) as f32, self.c.y - (dot(self.atas) * self.skala) as f32), dot(self.maju))
    }
}

pub fn buat_kamera(k: &Kam3, c: Pos2, ukuran: f32, skala_model: f64) -> Kamera {
    let (sy, cy, sp, cp) = (k.yaw.sin(), k.yaw.cos(), k.pitch.sin(), k.pitch.cos());
    let maju = [-sy * cp, cy * cp, -sp]; // arah pandang (dari kamera ke pusat)
    let kanan = [cy, sy, 0.0];
    let atas = [-sy * sp, cy * sp, cp];
    Kamera { kanan, atas, maju: [-maju[0], -maju[1], -maju[2]], pusat: k.t, skala: ukuran as f64 / (k.jarak * skala_model).max(1e-9), c }
}

impl App {
    pub fn tampil_3d(&mut self, ui: &mut egui::Ui, rect: Rect) {
        let kv_ = self.kv();
        ui.painter().rect_filled(rect, 0.0, kv_.latar);
        let Some(m) = self.model_tampil() else { return }; // tanpa data: jendela kosong
        let resp = ui.interact(rect, egui::Id::unique("v3d"), Sense::click_and_drag());
        if resp.dragged_by(egui::PointerButton::Primary) { let d = resp.drag_delta(); self.kam3.yaw -= d.x as f64 * 0.008; self.kam3.pitch = (self.kam3.pitch + d.y as f64 * 0.008).clamp(-1.5, 1.5); }
        let (lx, ly, lz) = (m.nx as f64 * m.dx, m.ny as f64 * m.dy, m.nz as f64 * m.dz);
        let ukuran = lx.max(ly).max(lz * self.vex3);
        if resp.dragged_by(egui::PointerButton::Secondary) || resp.dragged_by(egui::PointerButton::Middle) {
            let d = resp.drag_delta();
            let kam = buat_kamera(&self.kam3, rect.center(), rect.height().min(rect.width()), ukuran);
            for i in 0..3 { self.kam3.t[i] -= (kam.kanan[i] * d.x as f64 - kam.atas[i] * d.y as f64) / kam.skala; }
        }
        if resp.hovered() { let sk = ui.input(|i| i.smooth_scroll_delta.y); if sk != 0.0 { self.kam3.jarak = (self.kam3.jarak * (1.0 - sk as f64 * 0.0015)).clamp(0.2, 8.0); } }
        if resp.double_clicked() { self.kam3 = Kam3 { ..KAM3_AWAL }; }
        let ve = self.vex3;
        let pusat = [m.x0 + lx / 2.0 + self.kam3.t[0], m.y0 + ly / 2.0 + self.kam3.t[1], (m.z0 + lz / 2.0) * ve + self.kam3.t[2]];
        let mut kk = Kam3 { yaw: self.kam3.yaw, pitch: self.kam3.pitch, jarak: self.kam3.jarak, t: pusat };
        kk.t = pusat;
        let kam = buat_kamera(&kk, rect.center(), rect.height().min(rect.width()), ukuran);
        let p = ui.painter().with_clip_rect(rect);
        let pdw = |x: f64, y: f64, z: f64| kam.proy([x, y, z * ve]);
        self.siapkan_3d(&m);
        let ppp = ui.ctx().pixels_per_point();
        // pemandangan dilukis ulang bila berubah; selama bergerak 1×, begitu diam 2× (halus). Rekaman selalu 2×.
        let kunci = |ss: usize| { let mut h = std::collections::hash_map::DefaultHasher::new(); (self.cache3.as_ref().map(|c| c.kunci), ss, self.l3_topo, self.l3_pit, self.l3_shell, self.l3_wf, self.l3_sampel, self.latar as u8, self.tema as u8).hash(&mut h);
            for v in [kk.yaw, kk.pitch, kk.jarak, pusat[0], pusat[1], pusat[2], ve, rect.left() as f64, rect.top() as f64, rect.width() as f64, rect.height() as f64, ppp as f64] { v.to_bits().hash(&mut h); } h.finish() };
        let id = egui::Id::unique("tin3d");
        let lalu = ui.ctx().data_mut(|d| d.get_temp::<(u64, egui::TextureHandle)>(id));
        let halus = kunci(2);
        let tex = match lalu {
            Some((k, t)) if k == halus => t,
            l => {
                let ss = if self.rekam_halus() || l.as_ref().is_some_and(|l| l.0 == kunci(1)) { 2 } else { ui.ctx().request_repaint(); 1 };
                let f = (ppp * ss as f32) as f64;
                let (w, h) = ((rect.width() * ppp).ceil() as usize * ss, (rect.height() * ppp).ceil() as usize * ss);
                let baris = |v: [f64; 3], s: f64, g: f64| -> [f32; 4] {
                    let g0 = v[0] * (m.x0 - pusat[0]) + v[1] * (m.y0 - pusat[1]) + v[2] * (m.z0 * ve - pusat[2]);
                    [(v[0] * s) as f32, (v[1] * s) as f32, (v[2] * ve * s) as f32, (g0 * s + g) as f32]
                };
                let c = rect.center() - rect.min;
                let mx = [baris(kam.kanan, kam.skala * f, c.x as f64 * f - 0.5), baris(kam.atas, -kam.skala * f, c.y as f64 * f - 0.5), baris(kam.maju, 1.0, 0.0)];
                let t = ui.ctx().load_texture("tin3d", self.pemandangan(&m, &mx, w, h, true).gambar(ss), egui::TextureOptions::LINEAR);
                ui.ctx().data_mut(|d| d.insert_temp(id, (kunci(ss), t.clone())));
                t
            }
        };
        p.image(tex.id(), rect, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
        // kotak & sumbu
        let sudut = |x: f64, y: f64, z: f64| pdw(x, y, z).0;
        let (x1, y1, z1) = (m.x0 + lx, m.y0 + ly, m.z0 + lz);
        let st = Stroke::new(1.0, kv_.garis_p.gamma_multiply(0.35));
        for (a, b) in [((m.x0, m.y0), (x1, m.y0)), ((x1, m.y0), (x1, y1)), ((x1, y1), (m.x0, y1)), ((m.x0, y1), (m.x0, m.y0))] {
            p.line_segment([sudut(a.0, a.1, m.z0), sudut(b.0, b.1, m.z0)], st);
            p.line_segment([sudut(a.0, a.1, z1), sudut(b.0, b.1, z1)], st);
            p.line_segment([sudut(a.0, a.1, m.z0), sudut(a.0, a.1, z1)], st);
        }
        if !self.presentasi { p.text(rect.left_top() + Vec2::new(8.0, 6.0), Align2::LEFT_TOP, format!("3D · VE ×{:.1}", ve), FontId::proportional(12.0), kv_.teks2); }
        if self.presentasi { return; }
        // kontrol, di atas alas tembus pandang supaya terbaca di permukaan terang
        let w = self.w();
        p.rect_filled(Rect::from_min_size(rect.right_top() + Vec2::new(-566.0, 2.0), Vec2::new(562.0, 25.0)), 4.0, w.panel.gamma_multiply(0.82));
        let mut c2 = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_size(rect.right_top() + Vec2::new(-560.0, 4.0), Vec2::new(552.0, 22.0))));
        c2.horizontal(|ui| {
            let tl = [self.t("Topo"), self.t("Pit"), self.t("Shell"), self.t("Wireframe"), self.dwi("Bor", "Drillholes")]; ui.checkbox(&mut self.l3_topo, tl[0].as_str()); ui.checkbox(&mut self.l3_pit, tl[1].as_str()); ui.checkbox(&mut self.l3_shell, tl[2].as_str()); ui.checkbox(&mut self.l3_wf, tl[3].as_str()); ui.checkbox(&mut self.l3_sampel, tl[4].as_str());
            let nm = |b: Blok3| match b { Blok3::Shell => "Blok: shell", Blok3::Semua => "Blok: semua", Blok3::Tidak => "Blok: tidak" };
            egui::ComboBox::from_id_salt("blok3").selected_text(self.t(nm(self.blok3))).show_ui(ui, |ui| { for b in [Blok3::Tidak, Blok3::Shell, Blok3::Semua] { if ui.selectable_label(self.blok3 == b, self.t(nm(b))).clicked() { self.blok3 = b; } } });
            ui.add(egui::DragValue::new(&mut self.vex3).speed(0.1).range(1.0..=10.0).prefix("VE ×"));
        });
    }

    /// Bangun geometri 3D bila perlu (`cache3`).
    pub fn siapkan_3d(&mut self, m: &pso_core::model::Grid) {
        let mut h = std::collections::hash_map::DefaultHasher::new();
        for id in ["wfGC", "wfEXP", "dtmTopo", "dtmPit"] { if let Some(b) = self.s.berkas.get(id) { for f in &b.files { (id, &f.0, f.1.len()).hash(&mut h); } } }
        (m.nx, m.ny, m.nz, self.s.s("modeTopo"), self.s.s("modePit"), self.tema as u8, self.latar as u8).hash(&mut h);
        for v in [m.x0, m.y0, m.z0, m.dx, m.dy, m.dz].iter().chain(m.topo.iter().step_by((m.topo.len() / 64).max(1))) { v.to_bits().hash(&mut h); }
        if let Some(p) = &m.pit { for v in p.iter().step_by((p.len() / 64).max(1)) { v.to_bits().hash(&mut h); } }
        let kunci_tetap = h.finish();
        let pil = self.s.shell_pilih.max(0) as usize;
        let sh = self.s.hasil.as_ref().and_then(|x| x.k.shell.get(pil));
        (pil, self.s.hasil.as_ref().map(|x| x.detik.to_bits()), sh.map(|s| s.st.tot.to_bits()), self.blok3 as u8, self.s.sampel.len(), self.s.lubang.len()).hash(&mut h);
        for v in self.s.sampel.iter().step_by((self.s.sampel.len() / 256).max(1)) { v.to_bits().hash(&mut h); }
        let kunci = h.finish();
        if self.cache3.as_ref().is_some_and(|c| c.kunci == kunci) { return; }
        let o = [m.x0, m.y0, m.z0];
        let (lx, ly) = (m.nx as f64 * m.dx, m.ny as f64 * m.dy);
        // kisi pusat kolom → TIN (dipakai bila permukaannya bukan DTM)
        let kisi = |f: &dyn Fn(usize) -> f64, warna: &dyn Fn(f64) -> [f32; 3]| {
            let v: Vec<f64> = (0..m.nx * m.ny).flat_map(|c| [m.x0 + ((c % m.nx) as f64 + 0.5) * m.dx, m.y0 + ((c / m.nx) as f64 + 0.5) * m.dy, f(c)]).collect();
            let t: Vec<u32> = (0..m.ny.saturating_sub(1)).flat_map(|j| (0..m.nx.saturating_sub(1)).flat_map(move |i| { let a = (i + m.nx * j) as u32; let n = m.nx as u32; [a, a + 1, a + n + 1, a, a + n + 1, a + n] })).collect();
            Tin::dari(&v, &t, o, |_, _| true, warna)
        };
        let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
        for v in &m.topo { if v.is_finite() { lo = lo.min(*v); hi = hi.max(*v); } }
        let ada_shell = sh.is_some();
        let tetap = match self.cache3.take() { Some(c) if c.kunci_tetap == kunci_tetap => c.tetap, _ => {
            let dtm = |id: &str, mode: &str| if self.s.s(mode) == "dtm" { self.s.permukaan(id) } else { vec![] };
            let dari = |ss: &[pso_core::strdtm::Solid], warna: &dyn Fn(f64) -> [f32; 3]| { let mut r = Tin::default(); for s in ss { let q = Tin::dari(&s.v, &s.t, o, |x, y| x >= 0.0 && y >= 0.0 && x <= lx && y <= ly, warna); r.p.extend(q.p); r.w.extend(q.w); } r };
            let wt = |z: f64| elevasi((z - lo) / (hi - lo).max(1e-9));
            let wp = |z: f64| { let t = ((hi - z) / (hi - lo).max(1.0)).clamp(0.0, 1.0) as f32; [0.80 - 0.16 * t, 0.77 - 0.13 * t, 0.72 - 0.06 * t] };
            let st = dtm("dtmTopo", "modeTopo");
            let topo = if st.is_empty() { kisi(&|c| m.topo[c], &wt) } else { dari(&st, &wt) };
            let pit = m.pit.as_ref().map(|p| {
                let sp = dtm("dtmPit", "modePit");
                if sp.is_empty() { return (kisi(&|c| if p[c] < m.topo[c] - 0.05 { p[c] } else { f64::NAN }, &wp), Bidang { nx: m.nx, ny: m.ny, dx: m.dx as f32, dy: m.dy as f32, v: p.iter().map(|z| (z - m.z0) as f32).collect() }); }
                let g = GridXY { nx: m.nx * 2, ny: m.ny * 2, x0: m.x0, y0: m.y0, dx: m.dx / 2.0, dy: m.dy / 2.0 };
                let r = raster_permukaan(&g, &sp.iter().map(|s| (&s.v[..], &s.t[..])).collect::<Vec<_>>());
                (dari(&sp, &wp), Bidang { nx: g.nx, ny: g.ny, dx: g.dx as f32, dy: g.dy as f32, v: r.iter().map(|z| (z - m.z0) as f32).collect() })
            });
            let mut wf = Tin::default();
            for (j, s) in self.s.wireframe() { let c = if j == "GC" { [0.84, 0.24, 0.30] } else { [0.22, 0.78, 0.42] }; let q = Tin::dari(&s.v, &s.t, o, |_, _| true, |_| c); wf.p.extend(q.p); wf.w.extend(q.w); }
            let dasar = Bidang { nx: m.nx, ny: m.ny, dx: m.dx as f32, dy: m.dy as f32, v: m.pit.as_ref().unwrap_or(&m.topo).iter().map(|z| (z - m.z0) as f32).collect() };
            Arc::new(Tetap { topo, pit, wf, dasar })
        } };
        let mut blok = Tin::default();
        if self.blok3 != Blok3::Tidak {
            let (gm, ca) = (self.kolom_ore_maks() as f64, m.nx * m.ny);
            let co = if self.s.s("modeCutoff") == "manual" { self.s.f("cutoff").max(0.0) } else { 0.0 };
            for (q, g) in m.grade.iter().enumerate() {
                let (cc, kz) = (q % ca, q / ca);
                if *g as f64 <= co || (self.blok3 == Blok3::Shell && !sh.is_some_and(|s| s.mask[q] != 0)) { continue; }
                let z = (kz as f64 + 0.5) * m.dz;
                if m.z0 + z > m.pit.as_ref().map_or(m.topo[cc], |p| p[cc]) { continue; }
                blok.kubus([((cc % m.nx) as f64 + 0.5) * m.dx, ((cc / m.nx) as f64 + 0.5) * m.dy, z], [m.dx * 0.46, m.dy * 0.46, m.dz * 0.46], rgbf(ramp_kadar(*g as f64 / gm)));
            }
        }
        let shell = sh.filter(|_| ada_shell).map(|s| {
            let z = permukaan_shell(m, &s.mask);
            let d: Vec<f32> = (0..z.len()).map(|c| { let b = m.pit.as_ref().map_or(m.topo[c], |p| p[c]); let v = (b - z[c]) as f32; if v.is_finite() { v } else { 0.0 } }).collect();
            let zmin = z.iter().zip(&d).filter(|x| *x.1 > 0.0).map(|x| *x.0).fold(f64::INFINITY, f64::min);
            (kisi(&|c| z[c], &|r| rgbf(ramp_shell((((hi - r) / (hi - zmin).max(1.0)).clamp(0.0, 1.0) * 23.0) as usize, 24))), Bidang { nx: m.nx, ny: m.ny, dx: m.dx as f32, dy: m.dy as f32, v: d })
        });
        // bor: semua interval assay yang belum tergali (sama dengan vein: di atas pit eksisting tidak digambar); warna menurut kadar sampai persentil 98 (satu bonanza tidak membuat yang lain tampak sama)
        let mut g: Vec<f64> = self.s.sampel.chunks_exact(4).map(|s| s[3]).filter(|g| g.is_finite()).collect();
        g.sort_by(f64::total_cmp);
        let gm = g.get(g.len() * 98 / 100).copied().unwrap_or(1.0).max(1e-9);
        let di = |x: f64, y: f64, z: f64| { let p = [x - o[0], y - o[1], z - o[2]]; let q = p.map(|v| v as f32); (p[0] >= 0.0 && p[1] >= 0.0 && p[0] <= lx && p[1] <= ly && !(q[2] > tetap.dasar.di(q[0], q[1]) + 5.0)).then_some(q) };
        let bor = [
            self.s.sampel.chunks_exact(4).filter_map(|s| Some((di(s[0], s[1], s[2])?, rgbf(ramp_kadar(if s[3].is_finite() { s[3] / gm } else { 0.0 }))))).collect(),
            self.s.lubang.iter().filter_map(|l| Some((di(l.x, l.y, l.z)?, if l.exp { COLLAR_EXP } else { [0.97, 0.97, 0.94] }))).collect(),
        ];
        self.cache3 = Some(Cache3 { kunci_tetap, kunci, tetap, shell, blok, bor });
    }

    #[cfg(test)]
    pub fn segitiga_vein(&self) -> usize { self.cache3.as_ref().map_or(0, |c| c.tetap.wf.p.len() / 3) }

    /// Collar yang digambar (di dalam model, belum tergali): (posisi relatif origin model, eksplorasi?)
    pub fn collar_tampil(&self) -> impl Iterator<Item = ([f32; 3], bool)> + '_ { self.cache3.iter().flat_map(|c| c.bor[1].iter().map(|t| (t.0, t.1 == COLLAR_EXP))) }
    pub fn kunci_3d(&self) -> u64 { self.cache3.as_ref().map_or(0, |c| c.kunci) }
    /// (interval assay, collar GC, collar eksplorasi) yang digambar
    #[cfg(test)]
    pub fn titik_bor(&self) -> (usize, usize, usize) { self.cache3.as_ref().map_or((0, 0, 0), |c| { let e = self.collar_tampil().filter(|t| t.1).count(); (c.bor[0].len(), c.bor[1].len() - e, e) }) }

    /// Lukis seluruh pemandangan menurut proyeksi `mx`. `tiga_d` = vein & blok ikut (peta denah hanya permukaan).
    pub fn pemandangan(&self, m: &pso_core::model::Grid, mx: &Proy, w: usize, h: usize, tiga_d: bool) -> Kanvas {
        let mut k = Kanvas::baru(w, h, rgbf(self.kv().latar));
        let Some(c) = &self.cache3 else { return k };
        let (lx, ly) = ((m.nx as f64 * m.dx) as f32, (m.ny as f64 * m.dy) as f32);
        let (topo, pit) = (!tiga_d || self.l3_topo, !tiga_d || self.l3_pit);
        let shell = c.shell.as_ref().filter(|_| if tiga_d { self.l3_shell } else { self.lap == Lapisan::Shell });
        let ambang = m.dz as f32 * 0.5;
        let galian = |x: f32, y: f32| shell.is_some_and(|s| s.1.di(x, y) > ambang);
        let dalam = |x: f32, y: f32| x >= 0.0 && y >= 0.0 && x <= lx && y <= ly;
        let bp = c.tetap.pit.as_ref().filter(|_| pit).map(|p| &p.1);
        if topo { k.lukis(mx, &c.tetap.topo, 0.0, Some(&|x, y, z| dalam(x, y) && !galian(x, y) && !bp.is_some_and(|b| b.di(x, y) < z - 0.05))); }
        if let (Some(p), true) = (&c.tetap.pit, pit) { k.lukis(mx, &p.0, 0.0, Some(&|x, y, _| dalam(x, y) && !galian(x, y))); }
        // tepi shell dilebihkan sedikit di belakang permukaan supaya tidak ada celah di garis crest
        if let Some(s) = shell { k.lukis(mx, &s.0, -1.5, Some(&|x, y, _| s.1.di(x, y) > 0.05)); }
        if tiga_d {
            k.lukis(mx, &c.blok, 0.0, None);
            if self.l3_wf && !c.tetap.wf.p.is_empty() { let mut v = Kanvas::baru(w, h, [0.0; 3]); v.lukis(mx, &c.tetap.wf, 0.0, Some(&|x, y, z| !(z > c.tetap.dasar.di(x, y)))); k.tumpuk(&v, 0.3); }
            if self.l3_sampel && !c.bor[0].is_empty() { let mut v = Kanvas::baru(w, h, [0.0; 3]); let r = w as f32 / 1300.0; v.titik(mx, &c.bor[0], r * 1.1); let (gc, exp): (Vec<_>, Vec<_>) = c.bor[1].iter().partition(|t| t.1 != COLLAR_EXP); v.titik(mx, &gc, r * 1.8); v.titik(mx, &exp, r * 3.0); k.tumpuk(&v, 0.55); }
        }
        k
    }
    /// Rekaman video selalu dilukis halus.
    pub fn rekam_halus(&self) -> bool { self.naskah.as_ref().is_some_and(|n| !n.langsung) }
}
