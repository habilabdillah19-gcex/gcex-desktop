//! Ortofoto kualitas **Tajam (ber-tile)**: memilih tile yang dibutuhkan kamera (`orto_tile::pilih`), membaca
//! potongannya dari GeoTIFF asli di thread latar (maks 3 sekaligus), mengunggahnya ke GPU, dan menggambarnya di atas
//! tekstur dasar (kasar dulu, halus terakhir). Berkas GeoTIFF asli hanya diketahui selama sesi: sesudah project dibuka
//! ulang, sambungkan lagi lewat panel ortofoto.

use crate::{App, Kunci};
use eframe::egui;
use oreworks::orto_tile as ot;
use oreworks::render3d::{GpuMesh, Renderer};
use oreworks::scene::MeshCpu;
use oreworks::scene_lapangan::Gambar;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;

type Kt = (usize, u32, u32, u32);
type Muatan = (Kt, u64, anyhow::Result<(MeshCpu, Gambar)>);

pub struct StateTile {
    /// GeoTIFF asli per nama ortofoto (sesi ini)
    pub gt: HashMap<String, PathBuf>,
    /// per ortofoto: (tanda item, mesh dasar, rencana)
    ren: HashMap<usize, (u64, Arc<MeshCpu>, Arc<ot::Rencana>)>,
    tiles: HashMap<Kt, (GpuMesh, u64)>,
    gagal: HashMap<Kt, u8>,
    muat: HashSet<Kt>,
    /// tile terpilih (urut level kasar → halus)
    pub pilih: Vec<Kt>,
    bingkai: u64,
    kam: Option<[f32; 7]>,
    tx: Sender<Muatan>,
    rx: Receiver<Muatan>,
    pub dimuat: usize,
}

impl Default for StateTile {
    fn default() -> Self {
        let (tx, rx) = channel();
        StateTile { gt: HashMap::new(), ren: HashMap::new(), tiles: HashMap::new(), gagal: HashMap::new(), muat: HashSet::new(), pilih: Vec::new(), bingkai: 0, kam: None, tx, rx, dimuat: 0 }
    }
}

impl StateTile {
    /// buang semua tile satu ortofoto (mode / berkas berubah)
    pub fn buang(&mut self, i: usize) {
        self.ren.remove(&i);
        self.tiles.retain(|k, _| k.0 != i);
        self.gagal.retain(|k, _| k.0 != i);
        self.pilih.retain(|k| k.0 != i);
    }
    /// paksa pemilihan ulang di bingkai berikut
    pub fn kosongkan_kam(&mut self) {
        self.kam = None;
    }
    pub fn kosongkan(&mut self) {
        let gt = std::mem::take(&mut self.gt);
        *self = StateTile { gt, ..Default::default() };
    }
    /// mesh tile siap untuk digambar
    pub fn mesh(&self) -> impl Iterator<Item = &GpuMesh> {
        self.pilih.iter().filter_map(|k| self.tiles.get(k).map(|t| &t.0))
    }
}

/// kotak (lokal) terlihat di frustum: tidak seluruh sudutnya di luar satu bidang klip
fn tampak(vp: &glam::Mat4, ve: f32, a: glam::Vec3, b: glam::Vec3) -> bool {
    let c: Vec<glam::Vec4> = (0..8)
        .map(|k| {
            let p = glam::Vec3::new(if k & 1 == 0 { a.x } else { b.x }, if k & 2 == 0 { a.y } else { b.y }, (if k & 4 == 0 { a.z } else { b.z }) * ve);
            *vp * p.extend(1.0)
        })
        .collect();
    let luar = |f: &dyn Fn(&glam::Vec4) -> bool| c.iter().all(f);
    !(luar(&|q| q.x < -q.w) || luar(&|q| q.x > q.w) || luar(&|q| q.y < -q.w) || luar(&|q| q.y > q.w) || luar(&|q| q.z < 0.0) || luar(&|q| q.z > q.w))
}

impl App {
    /// ortofoto yang memakai tile: mode Tajam, tampil, GeoTIFF asli tersambung, tidak tembus pandang
    fn ot_aktif(&self) -> Vec<usize> {
        let Some(p) = &self.proj else { return Vec::new() };
        (0..p.lap.orto.len())
            .filter(|&i| {
                let o = &p.lap.orto[i];
                o.mode.as_deref() == Some("tajam") && o.gt.is_some() && (o.op >= 0.999 || o.alpha) && !o.dihapus && self.tampil(Kunci::Orto(i)) && self.ot.gt.contains_key(&o.nm)
            })
            .collect()
    }

    /// dipanggil tiap bingkai viewport 3D sebelum menggambar
    pub(crate) fn ot_perbarui(&mut self, r: &Renderer, rs: &eframe::egui_wgpu::RenderState, ctx: &egui::Context, tinggi: f32, aspek: f32, jangkau: f32) {
        self.ot.bingkai += 1;
        // tile selesai dibaca
        while let Ok((k, sig, h)) = self.ot.rx.try_recv() {
            self.ot.muat.remove(&k);
            let cocok = self.ot.ren.get(&k.0).is_some_and(|x| x.0 == sig);
            match h {
                Ok((m, g)) if cocok => {
                    let bind = r.unggah_tekstur(&rs.device, &rs.queue, &g);
                    self.ot.tiles.insert(k, (r.unggah(&rs.device, &m, Some(&bind)), self.ot.bingkai));
                    self.ot.dimuat += 1;
                    self.kotor = true;
                }
                Ok(_) => {}
                Err(e) => {
                    *self.ot.gagal.entry(k).or_default() += 1;
                    self.pesan = format!("Tile ortofoto gagal dibaca: {e:#}");
                }
            }
        }
        let aktif = self.ot_aktif();
        if aktif.is_empty() {
            if !self.ot.pilih.is_empty() {
                self.ot.pilih.clear();
                self.kotor = true;
            }
            return;
        }
        let kam = [self.kam.target.x, self.kam.target.y, self.kam.target.z, self.kam.jarak, self.kam.azimut, self.kam.plunge, tinggi];
        let ada_baru = aktif.iter().any(|i| self.ot.ren.get(i).is_none_or(|x| Some(x.0) != self.item.get(&Kunci::Orto(*i)).map(|it| it.sig)));
        if self.ot.kam == Some(kam) && !ada_baru && self.ot.muat.is_empty() {
            return;
        }
        self.ot.kam = Some(kam);
        let (Some(p), Some(cache)) = (self.proj.clone(), self.cache.clone()) else { return };
        let maks = self.r.as_ref().map(|r| r.maks_tekstur).unwrap_or(8192);
        let vp = self.kam.view_proj(aspek, jangkau);
        let mata = self.kam.mata_data();
        let f = (tinggi / 2.0) / (self.kam.fov_deg.to_radians() * 0.5).tan();
        let mut butuh: Vec<(Kt, f32)> = Vec::new();
        for i in aktif {
            let Some(sig) = self.item.get(&Kunci::Orto(i)).filter(|it| matches!(it.status, crate::Status::Siap)).map(|it| it.sig) else { continue };
            if self.ot.ren.get(&i).is_none_or(|x| x.0 != sig) {
                self.ot.buang(i);
                let o = &p.lap.orto[i];
                let tg = p.permukaan.iter().position(|s| s.nm == o.target);
                let tin = match tg.map(|j| cache.tin(&p, j)) {
                    Some(Ok(t)) => Some(t),
                    _ => None,
                };
                let target = match (tg, tin.as_deref()) {
                    (Some(j), Some(t)) => Some((p.permukaan[j].nm.as_str(), t)),
                    _ => None,
                };
                let Ok((m, _)) = oreworks::scene_lapangan::mesh_orto(o, target, p.origin) else { continue };
                let (gw, gh) = o.gt.unwrap();
                let piks = oreworks::orto::piksel(&o.aff);
                let besar = o.w.max(o.h);
                let texw = if besar > maks { o.w as f64 * maks as f64 / besar as f64 } else { o.w as f64 };
                let rc = ot::rencana(&m, gw, gh, piks * o.w as f64 / gw as f64, piks * o.w as f64 / texw.max(1.0));
                self.ot.ren.insert(i, (sig, Arc::new(m), Arc::new(rc)));
            }
            let rc = self.ot.ren[&i].2.clone();
            let ve = self.kam.ve;
            for (l, a, b, d) in ot::pilih(&rc, mata, f, &|x, y| tampak(&vp, ve, x, y)) {
                butuh.push(((i, l, a, b), d));
            }
        }
        butuh.sort_by(|a, b| a.1.total_cmp(&b.1));
        butuh.truncate(ot::MAXT);
        let mut pilih: Vec<Kt> = butuh.iter().map(|x| x.0).collect();
        // muat yang belum ada, terdekat dulu, maks 3 bersamaan
        for k in &pilih {
            if self.ot.muat.len() >= 3 {
                break;
            }
            if self.ot.tiles.contains_key(k) || self.ot.muat.contains(k) || self.ot.gagal.get(k).copied().unwrap_or(0) >= 2 {
                continue;
            }
            let (sig, m, rc) = self.ot.ren[&k.0].clone();
            let Some(path) = self.ot.gt.get(&p.lap.orto[k.0].nm).cloned() else { continue };
            let (tx, ctx, k2) = (self.ot.tx.clone(), ctx.clone(), *k);
            self.ot.muat.insert(*k);
            std::thread::spawn(move || {
                let h = (|| {
                    let (g, win) = ot::mesh_tile(&m, &rc, k2.1, k2.2, k2.3).ok_or_else(|| anyhow::anyhow!("tile kosong"))?;
                    let (px, tw, th) = ot::jendela_piksel(&rc, k2.1, win);
                    let img = oreworks::orto::baca_jendela(&path, px, tw, th)?;
                    Ok((g, oreworks::scene_lapangan::gambar_dari(img)))
                })();
                let _ = tx.send((k2, sig, h));
                ctx.request_repaint();
            });
        }
        for k in &pilih {
            if let Some(t) = self.ot.tiles.get_mut(k) {
                t.1 = self.ot.bingkai;
            }
        }
        // lepas tekstur lama di luar pilihan (cache maks 96)
        let pil: HashSet<Kt> = pilih.iter().copied().collect();
        let mut lain: Vec<(Kt, u64)> = self.ot.tiles.iter().filter(|(k, _)| !pil.contains(k)).map(|(k, t)| (*k, t.1)).collect();
        if lain.len() > ot::MAXCACHE - ot::MAXT {
            lain.sort_by_key(|x| x.1);
            for (k, _) in &lain[..lain.len() - (ot::MAXCACHE - ot::MAXT)] {
                self.ot.tiles.remove(k);
            }
        }
        // kasar dulu, halus terakhir (yang halus menimpa di kedalaman yang sama)
        pilih.sort_by(|a, b| b.1.cmp(&a.1));
        if pilih != self.ot.pilih {
            self.ot.pilih = pilih;
            self.kotor = true;
        }
    }

    /// "Sambungkan GeoTIFF asli" untuk ortofoto i
    pub(crate) fn ot_sambung(&mut self, i: usize) {
        let Some(o) = self.proj.as_ref().and_then(|p| p.lap.orto.get(i)).cloned() else { return };
        let Some(f) = rfd::FileDialog::new().set_title("GeoTIFF asli ortofoto").add_filter("GeoTIFF", &["tif", "tiff"]).pick_file() else { return };
        match oreworks::orto::ukuran_tiff(&f) {
            Ok((w, h)) => {
                let (ow, oh) = (o.w.max(1) as f64, o.h.max(1) as f64);
                if ((w as f64 / h as f64) - ow / oh).abs() > 0.01 * (ow / oh) || o.gt.is_some_and(|g| g != (w, h)) {
                    self.pesan = "Gagal menyambungkan: ukuran tidak cocok dengan ortofoto ini".into();
                    return;
                }
                self.ot.gt.insert(o.nm.clone(), f);
                self.ot.buang(i);
                self.ot.kam = None;
                self.kotor = true;
                self.pesan = format!("GeoTIFF asli \"{}\" tersambung — tile Tajam aktif.", o.nm);
            }
            Err(e) => self.pesan = format!("Gagal menyambungkan: {e:#}"),
        }
    }
}
