//! Tampilan 3D perangkat-lunak (proyeksi CPU, algoritme pelukis): topografi, pit, permukaan shell, sampel, blok.
use crate::tema::*;
use crate::*;
use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, Sense, Stroke, Vec2};
use pso_core::ekspor::permukaan_shell;

pub struct Cache3;

/// Rusuk wireframe: (GC?, pasangan titik [a,b,a,b,...]).
pub type Rusuk = std::sync::Arc<Vec<(bool, Vec<[f64; 3]>)>>;
/// Batas rusuk per jenis agar 3D tetap ringan (wireframe besar ditipiskan merata).
pub const RUSUK_MAKS: usize = 60_000;

/// Rusuk unik dari segitiga solid.
pub fn rusuk_solid(v: &[f64], t: &[u32]) -> Vec<[f64; 3]> {
    let mut lihat = std::collections::HashSet::new();
    let mut o = vec![];
    for tr in t.chunks_exact(3) {
        for (a, b) in [(tr[0], tr[1]), (tr[1], tr[2]), (tr[2], tr[0])] {
            let k = (a.min(b), a.max(b));
            if lihat.insert(k) { let (a, b) = (a as usize * 3, b as usize * 3); if b + 2 < v.len() && a + 2 < v.len() { o.push([v[a], v[a + 1], v[a + 2]]); o.push([v[b], v[b + 1], v[b + 2]]); } }
        }
    }
    o
}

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
    /// Rusuk wireframe GC / EXP dari berkas termuat (di-cache menurut nama & ukuran berkas).
    pub fn rusuk_wireframe(&self, ctx: &egui::Context) -> Rusuk {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        for id in ["wfGC", "wfEXP"] { if let Some(b) = self.s.berkas.get(id) { for f in &b.files { (id, &f.0, f.1.len()).hash(&mut h); } } }
        let kunci = h.finish();
        let id = egui::Id::unique("rusuk_wf");
        if let Some((k, r)) = ctx.data_mut(|d| d.get_temp::<(u64, Rusuk)>(id)) { if k == kunci { return r; } }
        let mut gc = vec![]; let mut ex = vec![];
        for (j, s) in self.s.wireframe() { let r = rusuk_solid(&s.v, &s.t); if j == "GC" { gc.extend(r); } else { ex.extend(r); } }
        let tipis = |v: Vec<[f64; 3]>| -> Vec<[f64; 3]> { let n = v.len() / 2; if n <= RUSUK_MAKS { return v; } let st = n.div_ceil(RUSUK_MAKS); v.chunks_exact(2).step_by(st).flatten().copied().collect() };
        let r: Rusuk = std::sync::Arc::new([(true, tipis(gc)), (false, tipis(ex))].into_iter().filter(|x| !x.1.is_empty()).collect());
        ctx.data_mut(|d| d.insert_temp(id, (kunci, r.clone())));
        r
    }

    pub fn tampil_3d(&mut self, ui: &mut egui::Ui, rect: Rect) {
        let kv_ = self.kv();
        ui.painter().rect_filled(rect, 0.0, kv_.latar);
        let Some(m) = self.s.model.clone() else { ui.painter().text(rect.center(), Align2::CENTER_CENTER, self.t("Belum ada block model."), FontId::proportional(14.0), kv_.teks2); return };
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
        let kol = |cc: usize| m.topo[cc];
        let langkah = ((m.nx.max(m.ny)) / 70).max(1);
        // bidang yang akan dilukis: (kedalaman, 4 titik, warna)
        let mut poli: Vec<(f64, [Pos2; 4], Color32)> = vec![];
        let (mut tlo, mut thi) = (f64::INFINITY, f64::NEG_INFINITY);
        for v in &m.topo { if v.is_finite() { tlo = tlo.min(*v); thi = thi.max(*v); } }
        let ada_shell = self.l3_shell && self.s.hasil.as_ref().is_some_and(|h| (self.s.shell_pilih as usize) < h.k.shell.len());
        let shell_perm = if ada_shell { Some(permukaan_shell(&m, &self.s.hasil.as_ref().unwrap().k.shell[self.s.shell_pilih as usize].mask)) } else { None };
        let mut i = 0;
        while i + langkah <= m.nx {
            let mut j = 0;
            while j + langkah <= m.ny {
                let idx = [(i, j), (i + langkah, j), (i + langkah, j + langkah), (i, j + langkah)];
                let ok = idx.iter().all(|&(a, b)| { let a = a.min(m.nx - 1); let b = b.min(m.ny - 1); kol(a + m.nx * b).is_finite() });
                if ok {
                    let zs = |f: &dyn Fn(usize) -> f64| -> Option<([Pos2; 4], f64, f64)> {
                        let mut ps = [Pos2::ZERO; 4]; let mut d = 0.0; let mut zr = 0.0;
                        for (n, &(a, b)) in idx.iter().enumerate() {
                            let (a, b) = (a.min(m.nx - 1), b.min(m.ny - 1));
                            let z = f(a + m.nx * b); if !z.is_finite() { return None; }
                            let (q, dd) = pdw(m.x0 + (a as f64 + 0.5) * m.dx, m.y0 + (b as f64 + 0.5) * m.dy, z);
                            ps[n] = q; d += dd; zr += z;
                        }
                        Some((ps, d / 4.0, zr / 4.0))
                    };
                    if self.l3_topo {
                        if let Some((ps, d, zr)) = zs(&|c| kol(c)) { let sh = 0.65 + 0.35 * (((zr - tlo) / (thi - tlo).max(1e-9)) as f32); let c = ramp_topo(&kv_, ((zr - tlo) / (thi - tlo).max(1e-9)).clamp(0.0, 1.0)); poli.push((d, ps, c.gamma_multiply(sh.min(1.0)))); }
                    }
                    if self.l3_pit {
                        if let Some(pit) = &m.pit { if let Some((ps, d, _)) = zs(&|c| pit[c]) { poli.push((d - 1e-3, ps, kv_.pit.gamma_multiply(0.6))); } }
                    }
                    if let Some(sp) = &shell_perm {
                        if let Some((ps, d, zr)) = zs(&|c| sp[c]) { poli.push((d - 2e-3, ps, ramp_shell(((thi - zr) / m.dz).max(0.0) as usize % 24, 24))); }
                    }
                }
                j += langkah;
            }
            i += langkah;
        }
        poli.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
        let mut mesh = egui::Mesh::default();
        for (_, ps, c) in &poli {
            let o = mesh.vertices.len() as u32;
            for q in ps { mesh.vertices.push(egui::epaint::Vertex { pos: *q, uv: egui::epaint::WHITE_UV, color: *c }); }
            mesh.indices.extend_from_slice(&[o, o + 1, o + 2, o, o + 2, o + 3]);
        }
        p.add(egui::Shape::mesh(mesh));
        // blok (titik berwarna kadar)
        if self.blok3 != Blok3::Tidak {
            let pil = self.s.shell_pilih.max(0) as usize;
            let sh = self.s.hasil.as_ref().and_then(|h| h.k.shell.get(pil));
            let c_all = m.nx * m.ny;
            let gmaks = self.kolom_ore_maks() as f64;
            let st = ((m.nx * m.ny * m.nz) as f64 / 6000.0).cbrt().ceil().max(1.0) as usize;
            let mut pts: Vec<(f64, Pos2, Color32)> = vec![];
            for kz in (0..m.nz).step_by(st) { for j in (0..m.ny).step_by(st) { for i in (0..m.nx).step_by(st) {
                let cc = i + m.nx * j; let q = cc + c_all * kz;
                let g = m.grade[q] as f64;
                if g <= 0.0 { continue; }
                let dalam = sh.is_some_and(|s| s.mask[q] != 0);
                if self.blok3 == Blok3::Shell && !dalam { continue; }
                let z = m.z0 + (kz as f64 + 0.5) * m.dz;
                if !(z <= m.topo[cc]) { continue; }
                let (pp, d) = pdw(m.x0 + (i as f64 + 0.5) * m.dx, m.y0 + (j as f64 + 0.5) * m.dy, z);
                pts.push((d, pp, ramp_kadar(g / gmaks)));
            } } }
            pts.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
            for (_, q, c) in pts { p.circle_filled(q, 2.2, c); }
        }
        // wireframe GC / EXP (rusuk segitiga, tanpa duplikat), digambar transparan di atas permukaan
        if self.l3_wf {
            for (gc, seg) in self.rusuk_wireframe(ui.ctx()).iter() {
                let c = if *gc { kv_.gc } else { kv_.exp }.gamma_multiply(0.55);
                for s in seg.chunks_exact(2) { p.line_segment([pdw(s[0][0], s[0][1], s[0][2]).0, pdw(s[1][0], s[1][1], s[1][2]).0], Stroke::new(0.8, c)); }
            }
        }
        // sampel bor (warna kadar) + collar
        if self.l3_sampel {
            let sm = &self.s.sampel;
            let n = sm.len() / 4;
            let st = (n / 12_000).max(1);
            let gm = (0..n).map(|i| sm[i * 4 + 3]).filter(|g| g.is_finite()).fold(0.0f64, f64::max).max(1e-9);
            for i in (0..n).step_by(st) { let (q, _) = pdw(sm[i * 4], sm[i * 4 + 1], sm[i * 4 + 2]); p.circle_filled(q, 1.6, ramp_kadar(sm[i * 4 + 3] / gm)); }
            for lb in &self.s.lubang { let (q, _) = pdw(lb.x, lb.y, lb.z); p.rect_filled(Rect::from_center_size(q, Vec2::splat(4.0)), 0.0, kv_.sampel); }
        }
        // kotak & sumbu
        let sudut = |x: f64, y: f64, z: f64| pdw(x, y, z).0;
        let (x1, y1, z1) = (m.x0 + lx, m.y0 + ly, m.z0 + lz);
        let st = Stroke::new(1.0, kv_.garis_p);
        for (a, b) in [((m.x0, m.y0), (x1, m.y0)), ((x1, m.y0), (x1, y1)), ((x1, y1), (m.x0, y1)), ((m.x0, y1), (m.x0, m.y0))] {
            p.line_segment([sudut(a.0, a.1, m.z0), sudut(b.0, b.1, m.z0)], st);
            p.line_segment([sudut(a.0, a.1, z1), sudut(b.0, b.1, z1)], st);
            p.line_segment([sudut(a.0, a.1, m.z0), sudut(a.0, a.1, z1)], st);
        }
        p.text(rect.left_top() + Vec2::new(8.0, 6.0), Align2::LEFT_TOP, format!("3D · VE ×{:.1}", ve), FontId::proportional(12.0), kv_.teks2);
        // kontrol
        let mut c2 = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_size(rect.right_top() + Vec2::new(-560.0, 4.0), Vec2::new(552.0, 22.0))));
        c2.horizontal(|ui| {
            let tl = [self.t("Topo"), self.t("Pit"), self.t("Shell"), self.t("Wireframe"), self.dwi("Bor", "Drillholes")]; ui.checkbox(&mut self.l3_topo, tl[0].as_str()); ui.checkbox(&mut self.l3_pit, tl[1].as_str()); ui.checkbox(&mut self.l3_shell, tl[2].as_str()); ui.checkbox(&mut self.l3_wf, tl[3].as_str()); ui.checkbox(&mut self.l3_sampel, tl[4].as_str());
            let nm = |b: Blok3| match b { Blok3::Shell => "Blok: shell", Blok3::Semua => "Blok: semua", Blok3::Tidak => "Blok: tidak" };
            egui::ComboBox::from_id_salt("blok3").selected_text(self.t(nm(self.blok3))).show_ui(ui, |ui| { for b in [Blok3::Tidak, Blok3::Shell, Blok3::Semua] { if ui.selectable_label(self.blok3 == b, self.t(nm(b))).clicked() { self.blok3 = b; } } });
            ui.add(egui::DragValue::new(&mut self.vex3).speed(0.1).range(1.0..=10.0).prefix("VE ×"));
        });
    }
}
