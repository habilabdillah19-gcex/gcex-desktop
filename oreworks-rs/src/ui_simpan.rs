//! Simpan / Simpan sebagai project `.owproj`, penanda perubahan belum disimpan, dan
//! konfirmasi sebelum project ditutup (buka project lain, muat ulang, keluar).
//!
//! Yang ikut tersimpan: centang tampil objek (permukaan, wireframe, dataset, ortofoto,
//! struktur, pemetaan, titik pick-up, tabel GIS), kampanye aktif, dan daftar penampang.
//! Isi lain berkas tidak diubah (lihat `oreworks::simpan`). Permukaan hasil impor ditambahkan ke
//! bagian `permukaan`; project baru dibuat dulu dari templat HTML (`buat_owproj`), lalu ditambal.

use crate::{App, Kunci};
use eframe::egui;
use oreworks::penampang::Sayatan;
use oreworks::simpan::{buat_owproj, json_permukaan, simpan_owproj, Tambal};
use serde_json::Value as J;
use std::collections::HashMap;
use std::path::PathBuf;

/// Objek hasil impor yang belum disimpan: centangnya ikut di objek barunya, bukan tambalan `on`.
fn baru(k: &Kunci, t: &Tersimpan) -> bool {
    match k {
        Kunci::Permukaan(i) => *i >= t.n_permukaan,
        Kunci::Dataset(i) => *i >= t.n_dataset,
        Kunci::Fitur(i) => *i >= t.n_fitur,
        Kunci::Orto(i) => *i >= t.orto.len(),
        Kunci::Wireframe(i) => *i >= t.wf.len(),
        _ => false,
    }
}

/// Keadaan seperti di berkas terakhir dibuka / disimpan.
#[derive(Default)]
pub struct Tersimpan {
    pub on: HashMap<Kunci, bool>,
    pub kp_on: Vec<bool>,
    pub pn: Vec<Sayatan>,
    /// jumlah permukaan di berkas; indeks >= ini = hasil impor yang belum disimpan
    pub n_permukaan: usize,
    /// jumlah dataset bor di berkas; indeks >= ini = hasil impor yang belum disimpan
    pub n_dataset: usize,
    /// jumlah fitur pemetaan di berkas; indeks >= ini = channel hasil impor yang belum disimpan
    pub n_fitur: usize,
    /// properti ortofoto yang bisa diubah (indeks >= panjangnya = impor yang belum disimpan)
    pub orto: Vec<SnapOrto>,
    /// properti wireframe yang bisa diubah (indeks >= panjangnya = impor yang belum disimpan)
    pub wf: Vec<SnapWf>,
    /// isian filter tersimpan (`filter`)
    pub fl: oreworks::saring::FilterBor,
    /// filter geologi / pit / poligon tersimpan (`filter2`)
    pub f2: oreworks::poligon::FilterPos,
    /// komposit tersimpan (`komposit`)
    pub km: oreworks::komposit::Komposit,
    /// plan bor tersimpan (`plan`)
    pub plan: Vec<oreworks::plan::Plan>,
    /// pemodelan tersimpan (`pemodelan`)
    pub ms: serde_json::Value,
    /// gaya lubang bor tersimpan (`ui.v` hshp/hrad/cshp/crad, `ui.c` htrj/hcol/hclb)
    pub gaya: oreworks::scene::GayaBor,
    pub origin: [f64; 3],
    /// lapisan (`ui.l`)
    pub lapis: HashMap<&'static str, bool>,
    /// titik struktur (`titikStruktur`) dan tampilannya (`ui.v` stpm…, `ui.c` stplab / stkg / stkv)
    pub stp: Vec<oreworks::struktur::Stp>,
    pub st_ui: Vec<String>,
    /// bagian `struktur` ({list, tolak, codes})
    pub str_j: J,
    /// bagian `pemetaan` (`fmSave`)
    pub fm_j: J,
    /// versi suntingan bagian `gis` saat disimpan
    pub gis_v: u64,
    pub geov_v: u64,
    /// pengaturan Layout peta tersimpan (`ui.fl`)
    pub ly: serde_json::Value,
    /// folder Project Tree tersimpan (bagian `pohon`)
    pub pf: Option<serde_json::Value>,
}

/// Properti ortofoto yang disunting di panel (`tg`, `rl`, `op`, `shade`, `mode`) + tanda hapus.
#[derive(Clone, PartialEq)]
pub struct SnapOrto {
    pub tg: String,
    pub rl: u64,
    pub op: f32,
    pub shade: bool,
    pub mode: Option<String>,
    pub dihapus: bool,
}

impl SnapOrto {
    pub fn dari(o: &oreworks::lapangan::Ortofoto) -> Self {
        SnapOrto { tg: o.target.clone(), rl: o.rl.to_bits(), op: o.op, shade: o.shade, mode: o.mode.clone(), dihapus: o.dihapus }
    }
}

/// Properti wireframe yang disunting di panel + nama / ganti berkas + tanda hapus.
#[derive(Clone, PartialEq)]
pub struct SnapWf {
    pub nm: String,
    pub ubah: crate::ui_wireframe::UbahWf,
    pub ganti: u32,
}

impl SnapWf {
    pub fn dari(w: &oreworks::model::Wireframe) -> Self {
        SnapWf { nm: w.nm.clone(), ubah: crate::ui_wireframe::UbahWf::dari(w), ganti: w.ganti }
    }
}

/// Bagian filter yang ikut tersimpan di project (HTML: flid, flbe, flr0, flr1, fltp; `flkp` / `flore` / kadar tidak).
fn simpanan_filter(f: &oreworks::saring::FilterBor) -> oreworks::saring::FilterBor {
    oreworks::saring::FilterBor { id: f.id.clone(), bench: f.bench.clone(), rl0: f.rl0.clone(), rl1: f.rl1.clone(), topo: f.topo, ..Default::default() }
}

/// Aksi yang menunggu jawaban "simpan perubahan?".
#[derive(Clone)]
pub enum Tunda {
    DialogBuka,
    ProjectBaru,
    Buka(PathBuf),
    MuatUlang,
    Keluar,
}

impl App {
    pub(crate) fn catat_tersimpan(&mut self) {
        let (n_permukaan, n_dataset, n_fitur, origin) =
            self.proj.as_ref().map(|p| (p.permukaan.len(), p.dataset.len(), p.lap.pemetaan.fitur.len(), p.origin)).unwrap_or_default();
        let orto = self.proj.as_ref().map(|p| p.lap.orto.iter().map(SnapOrto::dari).collect()).unwrap_or_default();
        let wf = self.proj.as_ref().map(|p| p.wireframe.iter().map(SnapWf::dari).collect()).unwrap_or_default();
        self.tersimpan = Tersimpan { on: self.on.clone(), kp_on: self.kp_on.clone(), pn: self.pn.simpanan.clone(), n_permukaan, n_dataset, n_fitur, orto, wf, fl: simpanan_filter(&self.fl), f2: self.f2.clone(), km: self.km.clone(), plan: self.pl.list.clone(), ms: self.ms_json(), gaya: self.gaya, origin, lapis: self.lapis.clone(), stp: self.stp_list().to_vec(), st_ui: self.st_ui(), str_j: self.str_json(), fm_j: self.fm_json(), gis_v: self.gis.versi, geov_v: self.georef.versi, ly: self.ly.o.json(), pf: self.pf.json() };
        self.flt.kp_ubah = false;
        self.fm_tunda.clear();
        self.ds_ganti.clear();
    }

    /// Perubahan dibanding berkas, sebagai tambalan bagian `.owproj`.
    pub(crate) fn tambalan(&self) -> Vec<Tambal> {
        let Some(p) = &self.proj else { return Vec::new() };
        let mut t = Vec::new();
        let n0 = self.tersimpan.n_permukaan;
        if p.origin != self.tersimpan.origin {
            let o = serde_json::json!(p.origin.map(|x| x as i64));
            t.push(Tambal::Ganti { bagian: "origin", nilai: o.clone() });
            t.push(Tambal::Info { k: "origin", v: o.to_string() });
        }
        for (i, s) in p.permukaan.iter().enumerate().skip(n0) {
            let on = self.on.get(&Kunci::Permukaan(i)).copied().unwrap_or(true);
            t.push(Tambal::Tambah { bagian: "permukaan", nilai: json_permukaan(s, on) });
        }
        let nd = self.tersimpan.n_dataset;
        for (i, d) in p.dataset.iter().enumerate().skip(nd) {
            if let Some(b) = &d.baru {
                let mut j = (**b).clone();
                j["on"] = serde_json::json!(self.on.get(&Kunci::Dataset(i)).copied().unwrap_or(true));
                t.push(Tambal::Tambah { bagian: "dataset", nilai: j });
            }
        }
        // dataset tersimpan yang dibangun ulang dari editor tabel
        for &i in self.ds_ganti.iter().filter(|&&i| i < nd) {
            if let Some(b) = p.dataset.get(i).and_then(|d| d.baru.as_ref()) {
                let mut j = (**b).clone();
                j["on"] = serde_json::json!(self.on.get(&Kunci::Dataset(i)).copied().unwrap_or(p.dataset[i].on));
                t.push(Tambal::GantiItem { bagian: "dataset", i, nilai: j });
            }
        }
        let mut k: Vec<_> = self
            .on
            .iter()
            .filter(|(k, _)| !baru(k, &self.tersimpan))
            .filter(|(k, v)| self.tersimpan.on.get(k) != Some(v))
            .map(|(k, v)| (*k, *v))
            .collect();
        k.sort_by_key(|(k, _)| format!("{k:?}"));
        for (k, nilai) in k {
            let (bagian, jalur, i): (&'static str, &'static [&'static str], usize) = match k {
                Kunci::Permukaan(i) => ("permukaan", &[], i),
                Kunci::Wireframe(i) => ("wireframe", &[], i),
                Kunci::Dataset(i) => ("dataset", &[], i),
                Kunci::Orto(i) => ("orto", &[], p.lap.orto[i].asal),
                // bidang struktur: bagian `struktur` ditulis utuh (di bawah)
                Kunci::Struktur(_) => continue,
                // pemetaan: bagian ditulis utuh (di bawah)
                Kunci::Fitur(_) | Kunci::Titik(_) => continue,
                // GIS disunting: bagian ditulis utuh (di bawah)
                Kunci::Gis(_) if self.gis.versi != self.tersimpan.gis_v => continue,
                Kunci::Gis(i) => ("gis", &["t"], i),
                Kunci::Stp | Kunci::GeoV(_) | Kunci::Analisis(_) => continue,
            };
            t.push(Tambal::On { bagian, jalur, i, nilai });
        }
        // kampanye disunting (kelola kampanye / warna collar / jadikan kampanye): bagian ditulis utuh
        let nk = self.tersimpan.kp_on.len();
        let kl = &p.lap.kampanye.list;
        if self.flt.kp_ubah {
            t.push(Tambal::Ganti { bagian: "kampanye", nilai: p.lap.kampanye.json(&self.kp_on) });
        } else if kl.len() > nk {
            let list = kl
                .iter()
                .enumerate()
                .skip(nk)
                .map(|(i, c)| {
                    let col = format!("#{:02x}{:02x}{:02x}", c.col[0], c.col[1], c.col[2]);
                    serde_json::json!({"id": c.id, "nm": c.nm, "jenis": c.jenis, "col": col, "on": self.kp_on.get(i).copied().unwrap_or(true)})
                })
                .collect();
            t.push(Tambal::KampanyeBaru { list, n: p.lap.kampanye.n });
        }
        for (i, v) in self.kp_on.iter().enumerate().take(if self.flt.kp_ubah { 0 } else { nk }) {
            if self.tersimpan.kp_on.get(i) != Some(v) {
                t.push(Tambal::On { bagian: "kampanye", jalur: &["list"], i, nilai: *v });
            }
        }
        // ortofoto: properti yang disunting (Setel), impor baru (Tambah); hapus dikirim paling akhir
        let no = self.tersimpan.orto.len();
        let mut hapus = Vec::new();
        for (i, o) in p.lap.orto.iter().enumerate() {
            if i >= no {
                if !o.dihapus {
                    let mut j = oreworks::orto::json_orto(o);
                    j["on"] = serde_json::json!(self.on.get(&Kunci::Orto(i)).copied().unwrap_or(true));
                    t.push(Tambal::Tambah { bagian: "orto", nilai: j });
                }
                continue;
            }
            if o.dihapus {
                hapus.push(o.asal);
                continue;
            }
            let (l, a) = (&self.tersimpan.orto[i], SnapOrto::dari(o));
            let mut setel = |kunci: &'static str, nilai: serde_json::Value| t.push(Tambal::Setel { bagian: "orto", jalur: &[], i: o.asal, kunci, nilai });
            if a.tg != l.tg {
                setel("tg", serde_json::json!(o.target));
            }
            if a.rl != l.rl && o.rl.is_finite() {
                setel("rl", serde_json::json!(o.rl));
            }
            if a.op != l.op {
                setel("op", serde_json::json!(oreworks::orto::tetap(o.op)));
            }
            if a.shade != l.shade {
                setel("shade", serde_json::json!(o.shade));
            }
            if a.mode != l.mode {
                setel("mode", serde_json::json!(o.mode));
            }
        }
        hapus.sort_unstable_by(|a, b| b.cmp(a));
        let mut hapus: Vec<Tambal> = hapus.into_iter().map(|i| Tambal::Hapus { bagian: "orto", jalur: &[], i }).collect();
        // wireframe: impor baru (Tambah), suntingan panel / ganti berkas (Setel), hapus (paling akhir)
        let nw = self.tersimpan.wf.len();
        let mut hapus_wf = Vec::new();
        for (i, w) in p.wireframe.iter().enumerate() {
            if i >= nw {
                if !w.dihapus {
                    let mut j = oreworks::wireframe::json_wireframe(w);
                    j["on"] = serde_json::json!(self.on.get(&Kunci::Wireframe(i)).copied().unwrap_or(true));
                    t.push(Tambal::Tambah { bagian: "wireframe", nilai: j });
                }
                continue;
            }
            if w.dihapus {
                hapus_wf.push(i);
                continue;
            }
            let (l, a) = (&self.tersimpan.wf[i], SnapWf::dari(w));
            if a == *l {
                continue;
            }
            let j = oreworks::wireframe::json_wireframe(w);
            let mut setel = |kunci: &'static str, nilai: serde_json::Value| t.push(Tambal::Setel { bagian: "wireframe", jalur: &[], i, kunci, nilai });
            if a.ubah.warna != l.ubah.warna {
                setel("col", j["col"].clone());
            }
            if a.ubah.op != l.ubah.op {
                setel("op", j["op"].clone());
            }
            if a.ubah.dom != l.ubah.dom {
                setel("dom", serde_json::json!(w.dom));
            }
            if a.ubah.use_dom != l.ubah.use_dom {
                setel("useDom", serde_json::json!(w.use_dom));
            }
            if a.nm != l.nm {
                setel("nm", j["nm"].clone());
            }
            if a.ganti != l.ganti {
                setel("v", j["v"].clone());
                setel("t", j["t"].clone());
            }
        }
        hapus_wf.sort_unstable_by(|a, b| b.cmp(a));
        hapus.extend(hapus_wf.into_iter().map(|i| Tambal::Hapus { bagian: "wireframe", jalur: &[], i }));
        // channel / trench hasil impor → pemetaan.F (+ dataset "Channel sampling (pemetaan)")
        for (fitur, els) in &self.fm_tunda {
            t.push(Tambal::Kanal { fitur: fitur.clone(), els: els.clone() });
        }
        if simpanan_filter(&self.fl) != self.tersimpan.fl {
            t.push(Tambal::Ganti { bagian: "filter", nilai: self.fl.json() });
        }
        if self.km != self.tersimpan.km {
            t.push(Tambal::Ganti { bagian: "komposit", nilai: self.km.json() });
        }
        if self.pl.list != self.tersimpan.plan {
            t.push(Tambal::Ganti { bagian: "plan", nilai: oreworks::plan::daftar_json(&self.pl.list) });
        }
        if self.ms_json() != self.tersimpan.ms {
            t.push(Tambal::Ganti { bagian: "pemodelan", nilai: self.ms_json() });
        }
        if self.stp_list() != self.tersimpan.stp.as_slice() {
            t.push(Tambal::Ganti { bagian: "titikStruktur", nilai: oreworks::struktur::daftar_json(self.stp_list()) });
        }
        let fj = self.fm_json();
        if fj != self.tersimpan.fm_j && !fj.is_null() {
            t.push(Tambal::Ganti { bagian: "pemetaan", nilai: fj });
        }
        let geov_on = self.on.iter().any(|(k, v)| matches!(k, Kunci::GeoV(_)) && self.tersimpan.on.get(k) != Some(v));
        if self.georef.versi != self.tersimpan.geov_v || geov_on {
            t.push(Tambal::Ganti { bagian: "geov", nilai: self.geov_json() });
        }
        if self.gis.versi != self.tersimpan.gis_v {
            t.push(Tambal::Ganti { bagian: "gis", nilai: self.gis_json() });
        }
        let sj = self.str_json();
        if sj != self.tersimpan.str_j {
            t.push(Tambal::Ganti { bagian: "struktur", nilai: sj });
        }
        let su = self.st_ui();
        const ST_UI: [(&str, &str); 17] = [("v", "stpm"), ("v", "stpsz"), ("v", "stppl"), ("v", "stpph"), ("v", "stppm"), ("v", "stppo"), ("v", "stdip"), ("v", "sth"), ("c", "stplab"), ("c", "stkg"), ("c", "stkv"), ("c", "stlab"), ("v", "fmk"), ("v", "fmgrp"), ("c", "fmgrd"), ("c", "fmsid"), ("c", "fmlab")];
        for (k, (g, nm)) in ST_UI.iter().enumerate() {
            if self.tersimpan.st_ui.get(k) != Some(&su[k]) {
                let nilai = if *g == "c" { J::Bool(su[k] == "true") } else { J::from(su[k].clone()) };
                t.push(Tambal::Ui { grup: g, k: nm, nilai });
            }
        }
        let mut lk: Vec<&&'static str> = self.lapis.keys().collect();
        lk.sort();
        for k in lk {
            if self.tersimpan.lapis.get(*k) != self.lapis.get(*k) {
                t.push(Tambal::Ui { grup: "l", k, nilai: J::Bool(self.lapis[*k]) });
            }
        }
        let (g, g0) = (self.gaya, self.tersimpan.gaya);
        if g.garis != g0.garis {
            t.push(Tambal::Ui { grup: "v", k: "hshp", nilai: (if g.garis { "line" } else { "cyl" }).into() });
        }
        if g.r_lubang != g0.r_lubang {
            t.push(Tambal::Ui { grup: "v", k: "hrad", nilai: g.r_lubang.to_string().into() });
        }
        if g.collar_titik != g0.collar_titik {
            t.push(Tambal::Ui { grup: "v", k: "cshp", nilai: (if g.collar_titik { "pt" } else { "sph" }).into() });
        }
        if g.r_collar != g0.r_collar {
            t.push(Tambal::Ui { grup: "v", k: "crad", nilai: g.r_collar.to_string().into() });
        }
        for (k, a, b) in [("htrj", g.trj, g0.trj), ("hcol", g.col, g0.col), ("hclb", g.label, g0.label)] {
            if a != b {
                t.push(Tambal::Ui { grup: "c", k, nilai: a.into() });
            }
        }
        let lj = self.ly.o.json();
        if lj != self.tersimpan.ly {
            t.push(Tambal::UiKunci { k: "fl", nilai: lj });
        }
        let pj = self.pf.json();
        if pj != self.tersimpan.pf {
            t.push(Tambal::Ganti { bagian: "pohon", nilai: pj.unwrap_or_else(|| serde_json::json!({"f": [], "m": {}, "n": 1})) });
        }
        if self.f2 != self.tersimpan.f2 {
            t.push(Tambal::Ganti { bagian: "filter2", nilai: self.f2.json() });
        }
        if self.pn.simpanan != self.tersimpan.pn {
            t.push(Tambal::Penampang(self.pn.simpanan.clone()));
        }
        t.extend(hapus);
        t
    }

    /// Jumlah perubahan (murah: dipanggil tiap frame; JSON permukaan baru dibangun hanya saat menyimpan).
    pub(crate) fn jumlah_perubahan(&self) -> usize {
        let Some(p) = &self.proj else { return 0 };
        let n0 = self.tersimpan.n_permukaan;
        let nd = self.tersimpan.n_dataset;
        let on = self.on.iter().filter(|(k, _)| !baru(k, &self.tersimpan)).filter(|(k, v)| self.tersimpan.on.get(k) != Some(v)).count();
        // kampanye baru tidak ada di tersimpan.kp_on → terhitung satu per kampanye
        let kp = self.kp_on.iter().enumerate().filter(|(i, v)| self.tersimpan.kp_on.get(*i) != Some(v)).count();
        on + kp
            + (self.pn.simpanan != self.tersimpan.pn) as usize
            + self.flt.kp_ubah as usize
            + (simpanan_filter(&self.fl) != self.tersimpan.fl) as usize
            + (self.pf.json() != self.tersimpan.pf) as usize
            + (self.f2 != self.tersimpan.f2) as usize
            + (self.km != self.tersimpan.km) as usize
            + (self.pl.list != self.tersimpan.plan) as usize
            + (self.stp_list() != self.tersimpan.stp.as_slice()) as usize
            + (self.st_ui() != self.tersimpan.st_ui) as usize
            + (self.lapis != self.tersimpan.lapis) as usize
            + (self.gaya != self.tersimpan.gaya) as usize
            + (self.ly.o.json() != self.tersimpan.ly) as usize
            + p.permukaan.len().saturating_sub(n0)
            + p.dataset.len().saturating_sub(nd)
            + self.ds_ganti.iter().filter(|&&i| i < nd).count()
            + (p.origin != self.tersimpan.origin) as usize
            + self.fm_tunda.len()
            + p.lap.orto.iter().enumerate().filter(|(i, o)| match self.tersimpan.orto.get(*i) {
                Some(l) => *l != SnapOrto::dari(o),
                None => !o.dihapus,
            }).count()
            + p.wireframe.iter().enumerate().filter(|(i, w)| match self.tersimpan.wf.get(*i) {
                Some(l) => *l != SnapWf::dari(w),
                None => !w.dihapus,
            }).count()
            + (self.path.is_none() && p.permukaan.len() + p.dataset.len() + p.wireframe.len() > 0) as usize
    }

    pub(crate) fn belum_disimpan(&self) -> bool {
        self.jumlah_perubahan() > 0
    }

    /// Simpan ke `tujuan` (None = berkas yang sedang dibuka). `true` bila berhasil.
    pub(crate) fn simpan(&mut self, tujuan: Option<PathBuf>) -> bool {
        if self.proj.is_none() {
            return false;
        }
        let asal = match (self.path.clone(), tujuan.clone()) {
            (Some(a), _) => a,
            (None, None) => return self.dialog_simpan_sebagai(),
            (None, Some(_)) if self.asal_sementara.is_some() => {
                // .gcv.json yang dibuka: tambal salinan .owproj hasil konversinya
                self.asal_sementara.clone().unwrap()
            }
            (None, Some(t)) => {
                // project baru: tulis berkas kosong seperti HTML, lalu tambal isinya
                let nama = t.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "Project baru".into());
                let dibuat = self.proj.as_ref().map(|p| p.dibuat.clone()).unwrap_or_default();
                if let Err(e) = buat_owproj(&t, &nama, [0.0; 3], &dibuat, &format!("Ore Works (Rust) {}", env!("CARGO_PKG_VERSION"))) {
                    self.pesan = format!("Gagal membuat project: {e:#}");
                    rfd::MessageDialog::new().set_level(rfd::MessageLevel::Error).set_title("Gagal menyimpan project").set_description(format!("{e:#}")).show();
                    return false;
                }
                if let Some(p) = self.proj.as_mut() {
                    std::sync::Arc::make_mut(p).nama = nama;
                }
                self.tersimpan.origin = [0.0; 3];
                t.clone()
            }
        };
        let tujuan = tujuan.unwrap_or_else(|| asal.clone());
        let t = self.tambalan();
        // channel mengubah urutan dataset; ortofoto baru / dihapus mengubah indeks `orto` berkas: buka ulang
        let ada_kanal = t.iter().any(|x| matches!(x, Tambal::Kanal { .. } | Tambal::Hapus { .. } | Tambal::Tambah { bagian: "orto", .. }));
        match simpan_owproj(&asal, &tujuan, &t) {
            Ok(n) => {
                if ada_kanal {
                    // urutan dataset di berkas (channel sebelum dataset baru) berbeda dari memori: buka ulang
                    self.buka_ulang = Some(tujuan.clone());
                }
                self.pesan = format!(
                    "Tersimpan: {} · {}",
                    tujuan.file_name().map(|s| s.to_string_lossy()).unwrap_or_default(),
                    if n == 0 { "tanpa perubahan".to_string() } else { format!("{n} perubahan") }
                );
                self.path = Some(tujuan);
                self.asal_sementara = None;
                self.catat_tersimpan();
                true
            }
            Err(e) => {
                self.pesan = format!("Gagal menyimpan: {e:#}");
                rfd::MessageDialog::new().set_level(rfd::MessageLevel::Error).set_title("Gagal menyimpan project").set_description(format!("{e:#}")).show();
                false
            }
        }
    }

    /// "Simpan sebagai .gcv.json (format lama)": isi project sekarang (berkas + perubahan belum disimpan)
    /// sebagai satu objek JSON `prjState`. Berkas yang sedang dibuka tidak diubah.
    pub(crate) fn simpan_gcv(&mut self) {
        let Some(p) = self.proj.clone() else { return };
        let tmp = std::env::temp_dir().join(format!("oreworks_ekspor_gcv_{}.owproj", std::process::id()));
        let hasil = (|| -> anyhow::Result<serde_json::Value> {
            let asal = match self.path.clone().or_else(|| self.asal_sementara.clone()) {
                Some(a) => a,
                None => {
                    let b = std::env::temp_dir().join(format!("oreworks_ekspor_gcv_dasar_{}.owproj", std::process::id()));
                    buat_owproj(&b, &p.nama, self.tersimpan.origin, &p.dibuat, &format!("Ore Works (Rust) {}", env!("CARGO_PKG_VERSION")))?;
                    b
                }
            };
            simpan_owproj(&asal, &tmp, &self.tambalan())?;
            let mut st = oreworks::gcv::gcv_dari_owproj(&tmp)?;
            st["dibuat"] = serde_json::json!(crate::ui_impor::waktu_iso());
            Ok(st)
        })();
        let _ = std::fs::remove_file(&tmp);
        let st = match hasil {
            Ok(s) => s,
            Err(e) => {
                self.pesan = format!("Gagal menyusun .gcv.json: {e:#}");
                return;
            }
        };
        let w = crate::ui_impor::waktu_iso();
        let a = |i: std::ops::Range<usize>| w.get(i).and_then(|x| x.parse::<u32>().ok()).unwrap_or(0);
        let nama = oreworks::gcv::nama_berkas(&p.nama, (a(0..4) as i32, a(5..7), a(8..10), a(11..13), a(14..16)));
        let tujuan = match std::env::var_os("OW_UJI_EKSPOR") {
            Some(d) => Some(PathBuf::from(d).join(&nama)),
            None => rfd::FileDialog::new().set_title("Simpan sebagai .gcv.json (format lama)").set_file_name(&nama).add_filter("Project lama (.gcv.json)", &["json"]).save_file(),
        };
        let Some(t) = tujuan else { return };
        let teks = serde_json::to_vec(&st).unwrap_or_default();
        self.pesan = match std::fs::write(&t, &teks) {
            Ok(()) => format!("Tersimpan: {} ({} MB)", t.file_name().map(|s| s.to_string_lossy()).unwrap_or_default(), oreworks::komposit::angka_id(teks.len() as f64 / 1e6, 1)),
            Err(e) => format!("Gagal menulis {}: {e}", t.display()),
        };
    }

    pub(crate) fn dialog_simpan_sebagai(&mut self) -> bool {
        if self.proj.is_none() {
            return false;
        }
        let asal = self.path.clone();
        let nama = match &asal {
            Some(a) => a.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "project.owproj".into()),
            None => format!("{}.owproj", self.proj.as_ref().map(|p| p.nama.clone()).unwrap_or_default()),
        };
        let mut d = rfd::FileDialog::new().set_title("Simpan project sebagai").add_filter("Project Ore Works", &["owproj"]).set_file_name(nama);
        if let Some(dir) = asal.as_ref().and_then(|a| a.parent()) {
            d = d.set_directory(dir);
        }
        // OW_UJI_SIMPAN_KE: jalur tujuan tanpa dialog (hanya untuk uji GUI otomatis)
        let uji = std::env::var_os("OW_UJI_SIMPAN_KE").map(std::path::PathBuf::from);
        match uji.or_else(|| d.save_file()) {
            Some(mut p) => {
                if p.extension().is_none() {
                    p.set_extension("owproj");
                }
                self.simpan(Some(p))
            }
            None => false,
        }
    }

    /// Jalankan aksi, atau tanyakan dulu bila ada perubahan belum disimpan.
    pub(crate) fn minta(&mut self, a: Tunda, ctx: &egui::Context) {
        if self.belum_disimpan() {
            self.tanya = Some(a);
        } else {
            self.jalankan(a, ctx);
        }
    }

    fn jalankan(&mut self, a: Tunda, ctx: &egui::Context) {
        // aksi yang mengganti project membatalkan buka-ulang berkas yang baru disimpan
        if !matches!(a, Tunda::DialogBuka | Tunda::Keluar) {
            self.buka_ulang = None;
        }
        match a {
            Tunda::DialogBuka => {
                if let Some(p) = rfd::FileDialog::new().set_title("Buka project Ore Works").add_filter("Project Ore Works", &["owproj", "json"]).pick_file() {
                    self.buka_ulang = None;
                    self.buka(p, ctx);
                }
            }
            Tunda::Buka(p) => self.buka(p, ctx),
            Tunda::MuatUlang => {
                if let Some(p) = self.path.clone() {
                    self.buka(p, ctx);
                }
            }
            Tunda::ProjectBaru => self.project_baru(),
            Tunda::Keluar => {
                self.boleh_tutup = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
    }

    /// Pintasan Ctrl+S / Ctrl+Shift+S, cegat tombol tutup jendela, dialog konfirmasi.
    pub(crate) fn kendali_simpan(&mut self, ctx: &egui::Context) {
        if self.proj.is_some() {
            if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND | egui::Modifiers::SHIFT, egui::Key::S)) {
                self.dialog_simpan_sebagai();
            } else if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::S)) {
                self.simpan(None);
            }
            // F8: buka / tutup Studio Pemetaan
            if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::F8)) {
                let on = self.tab_vp != crate::TabVp::Peta;
                self.sp_buka(on);
            }
            // F9: buka / tutup Studio Pemodelan
            if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::F9)) {
                if self.tab_vp == crate::TabVp::Studio {
                    self.tab_vp = crate::TabVp::Penampang;
                    self.ms.drw = None;
                } else {
                    self.tab_vp = crate::TabVp::Studio;
                }
            }
        }
        if ctx.input(|i| i.viewport().close_requested()) && !self.boleh_tutup && self.belum_disimpan() {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.tanya = Some(Tunda::Keluar);
        }
        let Some(a) = self.tanya.clone() else { return };
        let n = self.jumlah_perubahan();
        let mut jawab = None;
        egui::Modal::new(egui::Id::unique("tanya_simpan")).show(ctx, |ui| {
            ui.set_width(380.0);
            ui.heading("Simpan perubahan?");
            ui.add_space(4.0);
            ui.label(format!(
                "Project \"{}\" punya {n} perubahan yang belum disimpan (objek baru, tampilan objek, kampanye, penampang).",
                self.proj.as_ref().map(|p| p.nama.as_str()).unwrap_or("")
            ));
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                if ui.button("Simpan").clicked() {
                    jawab = Some(1);
                }
                if ui.button("Jangan simpan").clicked() {
                    jawab = Some(2);
                }
                if ui.button("Batal").clicked() || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                    jawab = Some(0);
                }
            });
        });
        match jawab {
            Some(0) => self.tanya = None,
            Some(1) => {
                self.tanya = None;
                if self.simpan(None) {
                    self.jalankan(a, ctx);
                }
            }
            Some(2) => {
                self.tanya = None;
                self.jalankan(a, ctx);
            }
            _ => {}
        }
    }
}
