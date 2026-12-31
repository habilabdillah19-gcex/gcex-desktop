//! Pemodelan string penampang (HTML `MS`): digit poligon batas vein di tiap Penampang 2D, string disambung menjadi solid
//! (wireframe `ms`), cabang disatukan ke induk (boolean), potong topografi / bidang struktur, ekspor, simpan `pemodelan`.

use crate::{fmt_angka, App, Kunci};
use eframe::egui::{self, Color32, Pos2, RichText, Stroke};
use oreworks::model::Wireframe;
use oreworks::pemodelan::{self as pm, ModelS, Pemodelan, StrM};
use oreworks::penampang::{Kumpulan, Sayatan};
use std::collections::HashMap;
use std::sync::Arc;

/// ringkasan solid (`M.res`)
#[derive(Clone, Debug, Default)]
pub struct Res {
    pub vol: f64,
    pub open: usize,
    pub nm: usize,
    pub nt: usize,
    pub ns: usize,
    /// hasil boolean (jumlah bagian)
    pub nb: Option<usize>,
}

#[derive(Default)]
pub struct StateMs {
    pub buka: bool,
    pub data: Pemodelan,
    /// mode digit di penampang
    pub dig: bool,
    /// string yang sedang digambar (koordinat kanvas)
    pub drw: Option<Vec<[f64; 2]>>,
    /// verteks yang sedang diseret (string, titik)
    pub drag: Option<(usize, usize)>,
    pub hov: Option<(usize, usize)>,
    pub snap_mati: bool,
    /// tumpukan urung: (id model, string lama)
    pub undo: Vec<(i64, Vec<StrM>)>,
    pub res: HashMap<i64, Res>,
    /// keterangan boolean (`M.bst`) & cabang yang terpisah (`bpisah`)
    pub bst: HashMap<i64, (String, Vec<String>)>,
    /// kursor (kanvas) & titik snap
    pub mouse: Option<([f64; 2], Option<[f64; 2]>)>,
    pub pesan: String,
    // ---- Studio (tab penuh gaya CAD)
    pub alat: Alat,
    pub sn: Snap,
    pub redo: Vec<(i64, Vec<StrM>)>,
    /// titik ukur
    pub mz: Vec<[f64; 2]>,
    /// arah langkah terakhir (salin string dari penampang sebelumnya)
    pub arah: f64,
    /// Intip 3D besar / disembunyikan
    pub besar3: bool,
    pub pip_min: bool,
    pub cari: String,
    pub di_sini: bool,
    pub buka_cabang: std::collections::HashSet<i64>,
    /// ujung yang disorot (`MS.hiE`): (id solid, sisi)
    pub hi_e: Option<(i64, usize)>,
    /// sumber snap "Kontak bor" (`SG.src`): "" / "assay" = batas sampel, "geo:<kolom>" = kontak log geologi, "komp" = komposit aktif
    pub sg: String,
    /// cache titik sumber snap: (kunci, titik penampang)
    pub sg_cache: std::cell::RefCell<Option<(String, Vec<[f64; 2]>)>>,
    /// tanda data bor saat setelan awal otomatis terakhir (`sig`)
    pub awal_sig: Option<String>,
    /// posisi Intip 3D yang diseret: geser dari pojok kiri bawah kanvas
    pub pip_geser: Option<egui::Vec2>,
    /// rect kanvas Studio & Intip 3D + kepalanya (bingkai lalu; kursor demo menghindari klik di Intip 3D)
    pub r_cv: Option<egui::Rect>,
    pub r_pip: Option<egui::Rect>,
    /// offset Intip 3D saat seret dimulai
    pub pip_mulai: Option<egui::Vec2>,
    /// panel "☰ Lapisan" di Studio
    pub lapis: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum Alat {
    Pilih,
    #[default]
    Digit,
    Sisip,
    Hapus,
    Ikat,
    Cabang,
    Salin,
    Ukur,
}

pub const ALAT: [(Alat, &str, &str, egui::Key); 8] = [
    (Alat::Pilih, "Pilih / geser titik", "V", egui::Key::V),
    (Alat::Digit, "Digit string", "D", egui::Key::D),
    (Alat::Sisip, "Sisip titik pada ruas", "I", egui::Key::I),
    (Alat::Hapus, "Hapus titik", "X", egui::Key::X),
    (Alat::Ikat, "Titik ikat (awal sambungan ke penampang tetangga)", "T", egui::Key::T),
    (Alat::Cabang, "Cabang baru: string berikutnya menjadi solid cabang (union ke induk)", "B", egui::Key::B),
    (Alat::Salin, "Salin string dari penampang sebelumnya", "C", egui::Key::C),
    (Alat::Ukur, "Ukur jarak / sudut", "M", egui::Key::M),
];

/// snap Studio (`ow.stsnap`)
#[derive(Clone, Copy, Debug)]
pub struct Snap {
    pub bor: bool,
    pub titik: bool,
    pub grid: bool,
    pub ortho: bool,
    pub gs: f64,
}
impl Default for Snap {
    fn default() -> Self {
        Snap { bor: true, titik: true, grid: false, ortho: false, gs: 1.0 }
    }
}

const MAGENTA: Color32 = Color32::from_rgb(0xd8, 0x1b, 0x60);

fn c32(hex: &str) -> Color32 {
    let c = oreworks::lapangan::hex_rgb(hex).unwrap_or([0xd8, 0x1b, 0x60]);
    Color32::from_rgb(c[0], c[1], c[2])
}
fn r3(v: f64) -> f64 {
    (v * 1000.0).round() / 1000.0
}

impl StateMs {
    pub fn cur(&self) -> Option<&ModelS> {
        self.data.cur.and_then(|id| self.data.cari(id))
    }
    fn idx(&self, id: i64) -> Option<usize> {
        self.data.l.iter().position(|m| m.id == id)
    }
    fn cur_i(&self) -> Option<usize> {
        self.data.cur.and_then(|id| self.idx(id))
    }
    fn snap_u(&mut self, i: usize) {
        let m = &self.data.l[i];
        self.redo.clear();
        self.undo.push((m.id, m.s.clone()));
        if self.undo.len() > 200 {
            self.undo.remove(0);
        }
    }
}

impl App {
    /// muat dari project (`msRestore`)
    pub(crate) fn ms_muat(&mut self, d: Pemodelan) {
        let buka = self.ms.buka;
        self.ms = StateMs { buka, data: d, ..Default::default() };
        if self.ms.data.cur.is_none_or(|c| self.ms.data.cari(c).is_none()) {
            self.ms.data.cur = self.ms.data.l.first().map(|m| m.id);
        }
        let ids: Vec<i64> = self.ms.data.l.iter().map(|m| m.id).collect();
        for id in &ids {
            self.ms_res(*id);
        }
        // hasil boolean dihitung ulang untuk keterangan (geometri wireframe dari berkas tetap)
        for id in ids {
            if let Some(i) = self.ms.idx(id) {
                if pm::bool_perlu(&self.ms.data.l[i], &self.ms.data.l) {
                    if let Some(h) = self.ms_bool(id) {
                        self.ms_bool_info(id, &h);
                    }
                }
            }
        }
    }

    /// bagian `pemodelan` project
    pub(crate) fn ms_json(&self) -> serde_json::Value {
        // blok `implisit` (Studio Implisit) ditulis dari state-nya; posisi kunci lama dipertahankan
        let mut d = self.ms.data.clone();
        match self.im.data.json() {
            Some(j) => {
                d.lain.insert("implisit".into(), j);
            }
            None => {
                d.lain.shift_remove("implisit");
            }
        }
        // blok `strata` (Stratified / Laterit)
        match self.sl_json() {
            Some(j) => {
                d.lain.insert("strata".into(), j);
            }
            None => {
                d.lain.shift_remove("strata");
            }
        }
        d.json().unwrap_or(serde_json::Value::Null)
    }

    fn ms_induk(&self, i: usize) -> Option<ModelS> {
        let m = &self.ms.data.l[i];
        m.par.and_then(|p| self.ms.data.l.iter().find(|x| x.id == p && x.id != m.id)).cloned()
    }

    /// solid model (ujung otomatis cabang diterapkan ke model)
    fn ms_solid(&mut self, i: usize) -> Option<pm::Solid> {
        let induk = self.ms_induk(i);
        pm::solid(&mut self.ms.data.l[i], induk.as_ref())
    }

    fn ms_res(&mut self, id: i64) -> Option<pm::Solid> {
        let i = self.ms.idx(id)?;
        let r = self.ms_solid(i);
        match &r {
            Some(r) => {
                self.ms.res.insert(id, Res { vol: r.vol, open: r.open, nm: r.nm, nt: r.nt(), ns: r.ns, nb: None });
            }
            None => {
                self.ms.res.remove(&id);
            }
        }
        r
    }

    fn ms_wf(&self, id: i64) -> Option<usize> {
        self.proj.as_ref()?.wireframe.iter().position(|w| w.ms == Some(id) && !w.dihapus)
    }

    fn ms_wf_hapus(&mut self, id: i64) {
        let Some(i) = self.ms_wf(id) else { return };
        let Some(p) = self.proj.as_mut() else { return };
        let w = &mut Arc::make_mut(p).wireframe[i];
        w.dihapus = true;
        w.on = false;
        self.on.insert(Kunci::Wireframe(i), false);
        self.item.remove(&Kunci::Wireframe(i));
    }

    fn ms_wf_pasang(&mut self, id: i64, v: Vec<f64>, t: Vec<u32>) {
        let Some(m) = self.ms.data.cari(id).cloned() else { return };
        let warna = oreworks::lapangan::hex_rgb(&m.col).unwrap_or([0xd8, 0x1b, 0x60]);
        let ada = self.ms_wf(id);
        let Some(p) = self.proj.as_mut() else { return };
        let p = Arc::make_mut(p);
        match ada {
            Some(i) => {
                let w = &mut p.wireframe[i];
                w.v = v;
                w.t = t;
                w.nm = m.nm.clone();
                w.warna = warna;
                w.ganti += 1;
                self.item.remove(&Kunci::Wireframe(i));
            }
            None => {
                p.wireframe.push(Wireframe { nm: m.nm.clone(), on: true, warna, opasitas: 0.55, v, t, dom: Some(m.nm.clone()), use_dom: None, dihapus: false, ganti: 0, ms: Some(id), im: None });
                let i = p.wireframe.len() - 1;
                self.on.insert(Kunci::Wireframe(i), m.on);
            }
        }
        self.an.pt.c = None;
    }

    /// boolean induk (`run(M)`): union cabang, potong topografi / bidang struktur
    fn ms_bool(&mut self, id: i64) -> Option<pm::HasilBool> {
        let i = self.ms.idx(id)?;
        let induk = self.ms_solid(i)?;
        let kid_ids: Vec<i64> = self.ms.data.l.iter().filter(|k| k.par == Some(id) && k.id != id && !k.s.is_empty()).map(|k| k.id).collect();
        let mut kids = Vec::new();
        for k in kid_ids {
            let j = self.ms.idx(k)?;
            if let Some(s) = self.ms_solid(j) {
                kids.push((self.ms.data.l[j].nm.clone(), s));
            }
        }
        let m = self.ms.data.l[i].clone();
        let topo = if m.clip_topo { self.ms_topo() } else { None };
        let sid = m.clip_pl.as_ref().and_then(|c| c.get("sid")).map(|s| match s {
            serde_json::Value::String(s) => s.clone(),
            x => x.to_string(),
        });
        let bidang = sid.and_then(|sid| self.str_list().iter().find(|s| s.id.to_string() == sid).and_then(|s| pm::bidang_potong(&s.quad(), [s.e, s.n, s.z], &s.nm)));
        Some(pm::bool_run(&m, &induk, &kids, topo.as_deref(), bidang))
    }

    fn ms_bool_info(&mut self, id: i64, h: &pm::HasilBool) {
        self.ms.bst.insert(id, (h.bst.clone(), h.pisah.clone()));
        if h.nb > 0 {
            let r = self.ms.res.entry(id).or_default();
            r.vol = h.vol;
            r.open = 0;
            r.nm = 0;
            r.nt = h.t.len();
            r.nb = Some(h.nb);
        }
    }

    /// topografi aktif pertama
    fn ms_topo(&self) -> Option<Arc<oreworks::tin::Tin>> {
        let p = self.proj.as_ref()?;
        let cache = self.cache.as_ref()?;
        (0..p.permukaan.len())
            .filter(|&i| self.tampil(Kunci::Permukaan(i)) && p.permukaan[i].jenis == oreworks::model::JenisPermukaan::Topo)
            .find_map(|i| cache.tin(p, i).ok())
    }

    /// `build(M)`: solid → wireframe; cabang membangun induknya
    pub(crate) fn ms_bangun(&mut self, id: i64, diam: bool) {
        let Some(i) = self.ms.idx(id) else { return };
        self.kotor = true;
        if let Some(par) = self.ms_induk(i) {
            self.ms_wf_hapus(id);
            self.ms_res(id);
            self.ms.bst.remove(&id);
            self.ms_bangun(par.id, diam);
            return;
        }
        let r = self.ms_res(id);
        self.ms.bst.remove(&id);
        let Some(r) = r else {
            self.ms_wf_hapus(id);
            return;
        };
        let m = self.ms.data.l[i].clone();
        let (mut v, mut t): (Vec<f64>, Vec<u32>) = (r.v.iter().flatten().copied().collect(), r.t.iter().flatten().copied().collect());
        if pm::bool_perlu(&m, &self.ms.data.l) {
            // cabang tidak punya wireframe sendiri
            for k in self.ms.data.l.iter().filter(|k| k.par == Some(id)).map(|k| k.id).collect::<Vec<_>>() {
                self.ms_wf_hapus(k);
            }
            if let Some(h) = self.ms_bool(id) {
                self.ms_bool_info(id, &h);
                if h.nb == 0 {
                    self.ms_wf_hapus(id);
                    return;
                }
                v = h.v.iter().flatten().copied().collect();
                t = h.t.iter().flatten().copied().collect();
            }
        }
        self.ms_wf_pasang(id, v, t);
        if !diam && (r.open > 0 || r.nm > 0) {
            self.pesan = format!("Solid \"{}\" belum tertutup sempurna ({} sisi terbuka, {} sisi ganda): cek string yang saling silang.", m.nm, r.open, r.nm);
        }
    }

    fn ms_urung(&mut self) {
        let Some((id, s)) = self.ms.undo.pop() else {
            self.pesan = "Tidak ada perubahan string untuk dibatalkan.".into();
            return;
        };
        let Some(i) = self.ms.idx(id) else { return };
        let kini = std::mem::replace(&mut self.ms.data.l[i].s, s);
        self.ms.redo.push((id, kini));
        if self.ms.data.l[i].s.is_empty() {
            self.ms.data.l[i].m = None;
        }
        self.ms_bangun(id, true);
        self.pesan = "Perubahan string dibatalkan.".into();
    }

    pub(crate) fn ms_baru(&mut self, nm: Option<String>) -> i64 {
        let m = pm::model_baru(&self.ms.data, nm);
        let id = m.id;
        self.ms.data.l.push(m);
        self.ms.data.cur = Some(id);
        self.kotor = true;
        id
    }

    pub(crate) fn ms_hapus(&mut self, id: i64) {
        let Some(i) = self.ms.idx(id) else { return };
        let kids: Vec<i64> = self.ms.data.l.iter().filter(|k| k.par == Some(id)).map(|k| k.id).collect();
        self.ms_wf_hapus(id);
        self.ms.data.l.remove(i);
        self.ms.res.remove(&id);
        self.ms.bst.remove(&id);
        self.ms.data.cur = self.ms.data.l.first().map(|m| m.id);
        // cabang dari induk yang dihapus menjadi solid sendiri
        for k in kids {
            if let Some(j) = self.ms.idx(k) {
                self.ms.data.l[j].par = None;
                self.ms_bangun(k, true);
            }
        }
        self.kotor = true;
    }

    fn ms_tak_sejajar(&mut self, m: &ModelS) {
        let arah = if m.m.as_deref() == Some("h") { "level".to_string() } else { format!("az {}°", fmt_angka(m.az, 1)) };
        self.pesan = format!("Penampang ini tidak sejajar dengan \"{}\" ({arah}). Kembalikan arah sayatan, atau buat solid baru.", m.nm);
    }

    /// `finish`: string digambar → model
    pub(crate) fn ms_selesai(&mut self, q: &Sayatan) {
        let p = self.ms.drw.take().unwrap_or_default();
        if p.len() < 3 {
            self.pesan = "String butuh minimal 3 titik.".into();
            return;
        }
        let i = match self.ms.cur_i() {
            Some(i) => i,
            None => {
                let id = self.ms_baru(None);
                self.ms.idx(id).unwrap()
            }
        };
        if !pm::sama_kerangka(&self.ms.data.l[i], q) {
            let m = self.ms.data.l[i].clone();
            self.ms_tak_sejajar(&m);
            return;
        }
        if self.ms.data.l[i].s.is_empty() {
            pm::pasang_kerangka(&mut self.ms.data.l[i], q);
        }
        self.ms.snap_u(i);
        let m = &mut self.ms.data.l[i];
        let oc = r3(pm::cur_o(m, q));
        let sh = pm::a_sh(m, q);
        let si = pm::str_di(m, q);
        let pts: Vec<[f64; 2]> = p.iter().map(|a| [r3(a[0] + sh), r3(a[1])]).collect();
        let silang = pm::self_x(&pts);
        match si {
            Some(si) => {
                let o = m.s[si].o;
                m.s[si] = StrM { o, pts, ..Default::default() };
            }
            None => m.s.push(StrM { o: oc, pts, ..Default::default() }),
        }
        let id = m.id;
        self.ms_bangun(id, false);
        if silang {
            self.pesan = "String ini memotong dirinya sendiri: geser titiknya agar solid tidak terpuntir.".into();
        } else if si.is_some() {
            self.pesan = "String di penampang ini diganti · Ctrl+Z untuk membatalkan".into();
        }
    }

    fn ms_set_dig(&mut self, on: bool) {
        self.ms.dig = on;
        self.ms.drw = None;
        self.ms.hov = None;
        self.ms.drag = None;
        if on {
            self.tab_vp = crate::TabVp::Penampang;
        }
    }

    // ------------------------------------------------------------------ kanvas penampang

    /// titik snap (`snapPts`): kontak segmen bor, string solid di penampang ini & bayangannya, titik yang sedang digambar
    /// kolom log geologi dari dataset menyala (`kolom()`)
    pub(crate) fn sg_kolom(&self) -> Vec<String> {
        let mut k: Vec<String> = Vec::new();
        if let Some(p) = &self.proj {
            for (i, d) in p.dataset.iter().enumerate() {
                if !self.tampil(Kunci::Dataset(i)) {
                    continue;
                }
                for c in &d.gcols {
                    if !k.contains(c) {
                        k.push(c.clone());
                    }
                }
            }
        }
        k
    }

    /// `SG.aktif()`
    pub(crate) fn sg_aktif(&self) -> bool {
        match self.ms.sg.as_str() {
            "komp" => self.km.aktif().is_some(),
            s => s.strip_prefix("geo:").is_some_and(|c| self.sg_kolom().iter().any(|x| x == c)),
        }
    }

    /// `SG.pts(q)`: titik kontak log geologi / batas ore komposit di penampang (lubang tampil)
    pub(crate) fn sg_pts(&self, q: &Sayatan, g: &Kumpulan) -> Vec<[f64; 2]> {
        if !self.sg_aktif() {
            return vec![];
        }
        let Some(p) = self.proj.as_ref() else { return vec![] };
        let km = self.km.aktif();
        let kunci = format!("{}|{q:?}|{}|{}|{}", self.ms.sg, g.segs.len(), g.slab.len(), km.map(|k| format!("{}:{}", k.id, k.rows.len())).unwrap_or_default());
        if let Some((k, v)) = &*self.ms.sg_cache.borrow() {
            if *k == kunci {
                return v.clone();
            }
        }
        let (gc, pdh) = (self.lp("gc"), self.lp("pdh"));
        let ds_on: Vec<bool> = (0..p.dataset.len()).map(|i| self.tampil(Kunci::Dataset(i))).collect();
        let geo = self.ms.sg.strip_prefix("geo:").map(|kol| (kol, oreworks::ekspor::interval_aktif(p, &|i| ds_on[i], |d| &d.geo)));
        let mut out = Vec::new();
        let mut sudah = std::collections::HashSet::new();
        for (di, d) in p.dataset.iter().enumerate() {
            if !ds_on[di] || d.pemetaan {
                continue;
            }
            for h in &d.lubang {
                if !((if h.src == "EKS" { pdh } else { gc }) && p.lap.kampanye.tampil(h, &self.kp_on)) || !sudah.insert(h.id.as_str()) || h.p.len() < 2 {
                    continue;
                }
                let dd = match (&geo, km) {
                    (Some((kol, ga)), _) => match ga.iter().find(|x| x.0 == h.id) {
                        Some((_, iv)) => oreworks::penampang::kontak_geo(iv, kol),
                        None => continue,
                    },
                    (None, Some(k)) => match k.rows.iter().find(|x| x.0 == h.id) {
                        Some((_, r)) => oreworks::penampang::kontak_komp(r, h.kedalaman()),
                        None => continue,
                    },
                    _ => continue,
                };
                out.extend(oreworks::penampang::titik_kedalaman(q, &h.p, p.origin, &dd));
            }
        }
        *self.ms.sg_cache.borrow_mut() = Some((kunci, out.clone()));
        out
    }

    /// pemilih sumber snap "Kontak bor" (`snapsrc`)
    pub(crate) fn sg_pilih(&mut self, ui: &mut egui::Ui) {
        let kol = self.sg_kolom();
        let komp = self.km.aktif().is_some();
        let cur = if self.sg_aktif() { self.ms.sg.clone() } else { "assay".to_string() };
        let nama = |v: &str| match v {
            "komp" => "komposit sampel".to_string(),
            v => v.strip_prefix("geo:").map(|c| format!("log geologi · {c}")).unwrap_or_else(|| "sampel assay".into()),
        };
        let mut v = cur.clone();
        let teks = if cur == "assay" { RichText::new(nama(&cur)) } else { RichText::new(nama(&cur)).strong().color(crate::tema::jelas(Color32::from_rgb(0x1e, 0x6b, 0x34))) };
        egui::ComboBox::from_id_salt(ui.make_persistent_id("sg-src")).selected_text(teks).width(150.0).show_ui(ui, |ui| {
            ui.selectable_value(&mut v, "assay".to_string(), nama("assay"));
            for c in &kol {
                let k = format!("geo:{c}");
                ui.selectable_value(&mut v, k.clone(), nama(&k));
            }
            if komp {
                ui.selectable_value(&mut v, "komp".to_string(), nama("komp"));
            }
        })
        .response
        .on_hover_text("Sumber titik snap \"Kontak bor\": batas sampel assay (bawaan), kontak log geologi pada kolom yang dipilih, atau batas interval ore Komposit sampel (bila ada set aktif)");
        if v != cur {
            self.ms.sg = v.clone();
            *self.ms.sg_cache.borrow_mut() = None;
            self.pesan = match v.as_str() {
                "assay" => "Snap kontak bor: batas sampel assay / interval tampil (bawaan).".into(),
                "komp" => "Snap kontak bor: batas interval ore set Komposit sampel yang aktif.".into(),
                v => format!("Snap kontak bor: kontak log geologi kolom {} (batas tempat nilainya berganti).", &v[4..]),
            };
        }
    }

    fn ms_snap_pts(&self, q: &Sayatan, g: &Kumpulan, bor: bool, titik: bool) -> Vec<[f64; 2]> {
        let mut o: Vec<[f64; 2]> = if !bor {
            Vec::new()
        } else if self.sg_aktif() {
            self.sg_pts(q, g)
        } else {
            g.segs.iter().flat_map(|s| [s.0, s.1]).collect()
        };
        for m in &self.ms.data.l {
            if !titik || !pm::sama_kerangka(m, q) || m.s.is_empty() {
                continue;
            }
            let sh = pm::a_sh(m, q);
            let mut l: Vec<usize> = pm::str_di(m, q).into_iter().collect();
            l.extend(pm::bayangan(m, q));
            for si in l {
                o.extend(m.s[si].pts.iter().map(|p| [p[0] - sh, p[1]]));
            }
        }
        if let Some(d) = &self.ms.drw {
            o.extend(d.iter().copied());
        }
        o
    }

    /// verteks string solid aktif di dekat kursor (`hitV`)
    fn ms_hit_v(&self, q: &Sayatan, pos: Pos2, pt: &dyn Fn([f64; 2]) -> Pos2) -> Option<(usize, usize)> {
        let m = self.ms.cur()?;
        let si = pm::str_di(m, q)?;
        let sh = pm::a_sh(m, q);
        let mut best = None;
        let mut bd = 81.0;
        for (k, p) in m.s[si].pts.iter().enumerate() {
            let d = pt([p[0] - sh, p[1]]).distance_sq(pos);
            if d < bd {
                bd = d;
                best = Some((si, k));
            }
        }
        best
    }

    /// sisi string aktif di dekat kursor (`hitE`): (string, sisi, t)
    fn ms_hit_e(&self, q: &Sayatan, pos: Pos2, pt: &dyn Fn([f64; 2]) -> Pos2) -> Option<(usize, usize, f64)> {
        let m = self.ms.cur()?;
        let si = pm::str_di(m, q)?;
        let sh = pm::a_sh(m, q);
        let s = &m.s[si];
        let n = s.pts.len();
        let mut best = None;
        let mut bd = 8.0f32;
        for k in 0..n {
            let a = pt([s.pts[k][0] - sh, s.pts[k][1]]);
            let b = pt([s.pts[(k + 1) % n][0] - sh, s.pts[(k + 1) % n][1]]);
            let l2 = (b - a).length_sq();
            if l2 < 1.0 {
                continue;
            }
            let t = ((pos - a).dot(b - a) / l2).clamp(0.0, 1.0);
            let d = (a + (b - a) * t).distance(pos);
            if d < bd {
                bd = d;
                best = Some((si, k, t as f64));
            }
        }
        best
    }

    /// `snapAt`: titik terdekat (≤ 12 px), lalu grid, lalu ortho terhadap titik terakhir (Studio)
    fn ms_snap_at(&self, ui: &egui::Ui, q: &Sayatan, g: &Kumpulan, pos: Pos2, pt: &dyn Fn([f64; 2]) -> Pos2, inv: &dyn Fn(Pos2) -> [f64; 2]) -> Option<[f64; 2]> {
        let (alt, shift) = ui.input(|i| (i.modifiers.alt, i.modifiers.shift));
        let studio = self.tab_vp == crate::TabVp::Studio;
        let sn = if studio { self.ms.sn } else { Snap::default() };
        let mut best = None;
        if !alt && !self.ms.snap_mati {
            let mut bd = 144.0;
            for p in self.ms_snap_pts(q, g, sn.bor, sn.titik) {
                let d = pt(p).distance_sq(pos);
                if d < bd {
                    bd = d;
                    best = Some(p);
                }
            }
        }
        if studio && !alt && best.is_none() && sn.grid {
            let p = inv(pos);
            let s = if sn.gs > 0.0 { sn.gs } else { 1.0 };
            best = Some([(p[0] / s).round() * s, (p[1] / s).round() * s]);
        }
        if studio && (sn.ortho || shift) {
            if let Some(l) = self.ms.drw.as_ref().and_then(|d| d.last()) {
                let p = best.unwrap_or_else(|| inv(pos));
                best = Some(if (p[0] - l[0]).abs() >= (p[1] - l[1]).abs() { [p[0], l[1]] } else { [l[0], p[1]] });
            }
        }
        best
    }

    /// `cabangBaru`: solid cabang dari solid aktif (atau induknya)
    fn ms_cabang_baru(&mut self) -> Option<i64> {
        let p = self.ms.cur()?.clone();
        let root = p.par.and_then(|r| self.ms.data.cari(r)).cloned().unwrap_or(p);
        let nm = pm::nama_cabang(&self.ms.data.l, &root);
        let id = self.ms_baru(Some(nm.clone()));
        let i = self.ms.idx(id)?;
        let m = &mut self.ms.data.l[i];
        m.par = Some(root.id);
        m.cap = root.cap.clone();
        m.den = root.den;
        self.pesan = format!("Solid cabang \"{nm}\" dibuat (union ke \"{}\"). Lanjutkan digit di penampang berikutnya.", root.nm);
        Some(id)
    }

    /// `salin`: string penampang tetangga (arah langkah terakhir) ke penampang ini
    pub(crate) fn ms_salin(&mut self) {
        let q = self.pn.q.clone();
        let Some(i) = self.ms.cur_i() else {
            self.pesan = "Solid aktif belum punya string untuk disalin.".into();
            return;
        };
        let m = &self.ms.data.l[i];
        if m.s.is_empty() {
            self.pesan = "Solid aktif belum punya string untuk disalin.".into();
            return;
        }
        if !pm::sama_kerangka(m, &q) {
            self.pesan = format!("Arah sayatan berbeda dengan solid \"{}\".", m.nm);
            return;
        }
        let oc = pm::cur_o(m, &q);
        let Some(pilih) = pm::pilih_salin(m, &q, self.ms.arah) else {
            self.pesan = "Tidak ada string di penampang tetangga.".into();
            return;
        };
        let src = m.s[pilih].clone();
        let si = pm::str_di(m, &q);
        if si.is_some()
            && rfd::MessageDialog::new().set_title("Studio").set_description(format!("Sudah ada string \"{}\" di penampang ini. Ganti dengan salinan?", m.nm)).set_buttons(rfd::MessageButtons::OkCancel).show() != rfd::MessageDialogResult::Ok
        {
            return;
        }
        self.ms.snap_u(i);
        let n = StrM { o: r3(oc), pts: src.pts.clone(), ..Default::default() };
        let m = &mut self.ms.data.l[i];
        match si {
            Some(si) => m.s[si] = n,
            None => m.s.push(n),
        }
        let (id, h) = (m.id, m.m.as_deref() == Some("h"));
        self.ms_bangun(id, true);
        self.ms.alat = Alat::Pilih;
        self.pesan = format!("String disalin dari {}{} m — geser titiknya (V) agar pas dengan kontak bor.", if h { "RL " } else { "geser " }, fmt_angka((src.o * 100.0).round() / 100.0, 2));
    }

    pub(crate) fn ms_ulang(&mut self) {
        let Some((id, s)) = self.ms.redo.pop() else {
            self.pesan = "Tidak ada yang bisa diulang.".into();
            return;
        };
        let Some(i) = self.ms.idx(id) else { return };
        let lama = std::mem::replace(&mut self.ms.data.l[i].s, s);
        self.ms.undo.push((id, lama));
        self.ms_bangun(id, true);
        self.pesan = "Perubahan diulang.".into();
    }

    /// interaksi digit di kanvas penampang; `true` = masukan dipakai (geser / menu kanvas dilewati).
    /// Di Studio, alat aktif mengubah arti klik (`ST.tool`); di Penampang biasa alat = Digit (+ Shift / Ctrl).
    pub(crate) fn ms_interaksi(&mut self, ui: &egui::Ui, resp: &egui::Response, q: &Sayatan, g: &Kumpulan, pt: &dyn Fn([f64; 2]) -> Pos2, inv: &dyn Fn(Pos2) -> [f64; 2]) -> bool {
        let fokus_teks = ui.ctx().egui_wants_keyboard_input();
        let studio = self.tab_vp == crate::TabVp::Studio;
        if !studio && (resp.hovered() || self.ms.dig) && !fokus_teks && ui.input(|i| i.key_pressed(egui::Key::D) && !i.modifiers.command && !i.modifiers.alt) {
            let on = !self.ms.dig;
            self.ms_set_dig(on);
        }
        if studio {
            self.ms.dig = true;
        }
        if !self.ms.dig {
            return false;
        }
        let alat = if studio { self.ms.alat } else { Alat::Digit };
        let (shift, ctrl) = ui.input(|i| (i.modifiers.shift, i.modifiers.command));
        let hover = resp.hover_pos();
        // seret verteks
        if let Some((si, k)) = self.ms.drag {
            if let (Some(pos), Some(i)) = (ui.input(|i| i.pointer.interact_pos()), self.ms.cur_i()) {
                let sn = self.ms_snap_at(ui, q, g, pos, pt, inv);
                let p = sn.unwrap_or_else(|| inv(pos));
                let m = &mut self.ms.data.l[i];
                let sh = pm::a_sh(m, q);
                if let Some(s) = m.s.get_mut(si) {
                    if k < s.pts.len() {
                        s.pts[k] = [r3(p[0] + sh), r3(p[1])];
                    }
                }
                self.ms.mouse = Some((p, sn));
            }
            if !ui.input(|i| i.pointer.primary_down()) {
                self.ms.drag = None;
                if let Some(id) = self.ms.data.cur {
                    self.ms_bangun(id, true);
                }
            }
            return true;
        }
        match hover {
            Some(pos) => {
                let sn = self.ms_snap_at(ui, q, g, pos, pt, inv);
                self.ms.mouse = Some((sn.unwrap_or_else(|| inv(pos)), sn));
                self.ms.hov = if self.ms.drw.is_some() { None } else { self.ms_hit_v(q, pos, pt) };
            }
            None => self.ms.mouse = None,
        }
        // mulai seret verteks (alat Pilih / Digit; di Penampang biasa: tanpa Shift)
        if resp.drag_started_by(egui::PointerButton::Primary) && self.ms.drw.is_none() && matches!(alat, Alat::Pilih | Alat::Digit) && !(shift && !studio) {
            if let Some(pos) = resp.interact_pointer_pos() {
                if let (Some(hv), Some(i)) = (self.ms_hit_v(q, pos, pt), self.ms.cur_i()) {
                    self.ms.snap_u(i);
                    self.ms.drag = Some(hv);
                    return true;
                }
            }
        }
        if resp.clicked() {
            let Some(pos) = resp.interact_pointer_pos() else { return true };
            let hv = self.ms_hit_v(q, pos, pt);
            let ikat = (alat == Alat::Ikat) || (!studio && shift && self.ms.drw.is_none());
            let sisip = (alat == Alat::Sisip) || (!studio && ctrl && self.ms.drw.is_none());
            match alat {
                Alat::Pilih => return true,
                Alat::Hapus => {
                    if let (Some((si, k)), Some(i)) = (hv, self.ms.cur_i()) {
                        self.ms_hapus_v(i, si, k, true);
                    }
                    return true;
                }
                Alat::Ukur => {
                    let p = self.ms_snap_at(ui, q, g, pos, pt, inv).unwrap_or_else(|| inv(pos));
                    if self.ms.mz.len() >= 3 {
                        self.ms.mz.clear();
                    }
                    self.ms.mz.push(p);
                    return true;
                }
                _ => {}
            }
            if ikat {
                if let (Some((si, k)), Some(i)) = (hv, self.ms.cur_i()) {
                    self.ms.snap_u(i);
                    let s = &mut self.ms.data.l[i].s[si];
                    s.a = if s.a == Some(k) { None } else { Some(k) };
                    let ada = s.a.is_some();
                    let id = self.ms.data.l[i].id;
                    self.ms_bangun(id, true);
                    self.pesan = if ada { "Titik ikat dipasang: sambungan ke penampang tetangga dimulai dari titik ini." } else { "Titik ikat dilepas." }.into();
                }
                if studio {
                    return true;
                }
            }
            if sisip {
                if let (Some((si, k, t)), Some(i)) = (self.ms_hit_e(q, pos, pt), self.ms.cur_i()) {
                    self.ms.snap_u(i);
                    let s = &mut self.ms.data.l[i].s[si];
                    let (a, b) = (s.pts[k], s.pts[(k + 1) % s.pts.len()]);
                    s.pts.insert(k + 1, [r3(a[0] + (b[0] - a[0]) * t), r3(a[1] + (b[1] - a[1]) * t)]);
                    let id = self.ms.data.l[i].id;
                    self.ms_bangun(id, true);
                    return true;
                }
                if studio {
                    return true;
                }
            }
            if alat == Alat::Cabang && self.ms.drw.is_none() {
                if self.ms_cabang_baru().is_some() {
                    self.ms.alat = Alat::Digit;
                }
            }
            let sn = self.ms_snap_at(ui, q, g, pos, pt, inv);
            let p = sn.unwrap_or_else(|| inv(pos));
            if self.ms.drw.is_none() {
                if let Some(m) = self.ms.cur() {
                    if !pm::sama_kerangka(m, q) {
                        let m = m.clone();
                        self.ms_tak_sejajar(&m);
                        return true;
                    }
                }
                self.ms.drw = Some(Vec::new());
            }
            let d = self.ms.drw.as_mut().unwrap();
            if d.len() >= 3 && pt(d[0]).distance(pos) < 8.0 {
                self.ms_selesai(q);
                return true;
            }
            d.push(p);
            return true;
        }
        if resp.double_clicked() {
            if let Some(d) = &mut self.ms.drw {
                let n = d.len();
                if n > 1 && pt(d[n - 1]).distance(pt(d[n - 2])) < 4.0 {
                    d.pop();
                }
                self.ms_selesai(q);
            }
            return true;
        }
        if resp.secondary_clicked() {
            if let Some(d) = &mut self.ms.drw {
                d.pop();
                if d.is_empty() {
                    self.ms.drw = None;
                }
            } else if let (Some(pos), Some(i)) = (resp.interact_pointer_pos(), self.ms.cur_i()) {
                if let Some((si, k)) = self.ms_hit_v(q, pos, pt) {
                    self.ms_hapus_v(i, si, k, true);
                }
            }
            return true;
        }
        // papan ketik
        if !fokus_teks {
            let (z, y, enter, esc, bksp, del) = ui.input(|i| {
                (
                    crate::ui_implisit::tekan_cmd(i, egui::Key::Z, false),
                    crate::ui_implisit::tekan_cmd(i, egui::Key::Y, false) || crate::ui_implisit::tekan_cmd(i, egui::Key::Z, true),
                    i.key_pressed(egui::Key::Enter),
                    i.key_pressed(egui::Key::Escape),
                    i.key_pressed(egui::Key::Backspace),
                    i.key_pressed(egui::Key::Delete),
                )
            });
            if y {
                self.ms_ulang();
            } else if z {
                if let Some(d) = &mut self.ms.drw {
                    d.pop();
                    if d.is_empty() {
                        self.ms.drw = None;
                    }
                } else {
                    self.ms_urung();
                }
            } else if enter && self.ms.drw.is_some() {
                self.ms_selesai(q);
            } else if esc {
                if self.ms.drw.is_some() {
                    self.ms.drw = None;
                } else if studio {
                    if alat == Alat::Ukur && !self.ms.mz.is_empty() {
                        self.ms.mz.clear();
                    } else {
                        self.ms.alat = Alat::Pilih;
                    }
                } else {
                    self.ms_set_dig(false);
                }
            } else if bksp && self.ms.drw.is_some() {
                let d = self.ms.drw.as_mut().unwrap();
                d.pop();
                if d.is_empty() {
                    self.ms.drw = None;
                }
            } else if (del || bksp) && self.ms.hov.is_some() {
                let (si, k) = self.ms.hov.take().unwrap();
                if let Some(i) = self.ms.cur_i() {
                    self.ms_hapus_v(i, si, k, false);
                }
            }
        }
        resp.dragged() && self.ms.drag.is_some()
    }

    /// hapus verteks; string ≤ 3 titik dihapus seluruhnya
    fn ms_hapus_v(&mut self, i: usize, si: usize, k: usize, tanya: bool) {
        let n = self.ms.data.l[i].s.get(si).map(|s| s.pts.len()).unwrap_or(0);
        if n == 0 {
            return;
        }
        if n <= 3
            && tanya
            && rfd::MessageDialog::new().set_title("Pemodelan").set_description("String tinggal 3 titik. Hapus seluruh string di penampang ini?").set_buttons(rfd::MessageButtons::OkCancel).show() != rfd::MessageDialogResult::Ok
        {
            return;
        }
        self.ms.snap_u(i);
        let m = &mut self.ms.data.l[i];
        if n <= 3 {
            m.s.remove(si);
        } else {
            m.s[si].pts.remove(k);
        }
        let id = m.id;
        self.ms_bangun(id, true);
    }

    /// lapisan string di kanvas penampang (`overlay`)
    pub(crate) fn ms_overlay(&self, p: &egui::Painter, q: &Sayatan, g: &Kumpulan, pt: &dyn Fn([f64; 2]) -> Pos2) {
        let rect = p.clip_rect();
        let poly = |pts: &[[f64; 2]], sh: f64| -> Vec<Pos2> { pts.iter().map(|a| pt([a[0] - sh, a[1]])).collect() };
        let isi = |pts: &[Pos2], c: Color32| {
            // isian poligon (boleh cekung): segitiga earcut
            let flat: Vec<f64> = pts.iter().flat_map(|p| [p.x as f64, p.y as f64]).collect();
            if let Ok(tri) = earcutr::earcut(&flat, &[], 2) {
                let mut mesh = egui::Mesh::default();
                for q in pts {
                    mesh.colored_vertex(*q, c);
                }
                for t in tri.chunks(3) {
                    mesh.add_triangle(t[0] as u32, t[1] as u32, t[2] as u32);
                }
                p.add(mesh);
            }
        };
        for m in &self.ms.data.l {
            if !m.on || m.s.is_empty() || !pm::sama_kerangka(m, q) {
                continue;
            }
            let sh = pm::a_sh(m, q);
            let cur = self.ms.data.cur == Some(m.id);
            let col = c32(&m.col);
            for si in pm::bayangan(m, q) {
                let s = &m.s[si];
                let pp = poly(&s.pts, sh);
                isi(&pp, col.gamma_multiply(0.07));
                let mut tutup = pp.clone();
                tutup.push(pp[0]);
                p.extend(egui::Shape::dashed_line(&tutup, Stroke::new(1.0, col.gamma_multiply(0.3)), 4.0, 4.0));
                if let Some(a) = s.a.and_then(|a| pp.get(a)) {
                    p.rect_filled(egui::Rect::from_center_size(*a, egui::vec2(8.0, 8.0)), 0.0, Color32::from_rgb(0xff, 0xab, 0x00));
                }
            }
            if let Some(si) = pm::str_di(m, q) {
                let s = &m.s[si];
                let pp = poly(&s.pts, sh);
                isi(&pp, col.gamma_multiply(0.16));
                p.add(egui::Shape::closed_line(pp.clone(), Stroke::new(if cur { 2.4 } else { 1.6 }, col)));
                if cur && self.ms.dig {
                    if let Some(a) = s.a.and_then(|a| pp.get(a)) {
                        let d = 8.0;
                        p.add(egui::Shape::convex_polygon(vec![*a + egui::vec2(0.0, -d), *a + egui::vec2(d, 0.0), *a + egui::vec2(0.0, d), *a + egui::vec2(-d, 0.0)], Color32::from_rgb(0xff, 0xab, 0x00), Stroke::new(1.0, Color32::from_rgb(0x5d, 0x40, 0x37))));
                    }
                    for (k, a) in pp.iter().enumerate() {
                        let h = self.ms.hov.is_some_and(|x| x.1 == k);
                        let r = egui::Rect::from_center_size(*a, egui::vec2(7.0, 7.0));
                        p.rect_filled(r, 0.0, if h { Color32::from_rgb(0xff, 0xeb, 0x3b) } else { Color32::WHITE });
                        p.rect_stroke(r, 0.0, Stroke::new(1.5, col), egui::StrokeKind::Middle);
                    }
                }
                let c = pm::cent(&s.pts);
                crate::tema::teks_halo(p, pt([c[0] - sh, c[1]]), egui::Align2::CENTER_CENTER, &m.nm, egui::FontId::proportional(11.0), col);
            }
        }
        if let Some(d) = &self.ms.drw {
            let col = self.ms.cur().map(|m| c32(&m.col)).unwrap_or(MAGENTA);
            let mut pp: Vec<Pos2> = d.iter().map(|a| pt(*a)).collect();
            if let Some((mp, _)) = self.ms.mouse {
                pp.push(pt(mp));
                if d.len() > 1 {
                    p.extend(egui::Shape::dashed_line(&[pt(mp), pt(d[0])], Stroke::new(2.0, col), 4.0, 4.0));
                }
            }
            p.add(egui::Shape::line(pp, Stroke::new(2.0, col)));
            for a in d {
                let r = egui::Rect::from_center_size(pt(*a), egui::vec2(6.0, 6.0));
                p.rect_filled(r, 0.0, Color32::WHITE);
                p.rect_stroke(r, 0.0, Stroke::new(1.0, col), egui::StrokeKind::Middle);
            }
        }
        // sorot string ujung yang sedang disetel (`hiE`)
        if let Some((hid, e)) = self.ms.hi_e {
            if let Some(m) = self.ms.data.cari(hid).filter(|m| pm::sama_kerangka(m, q)) {
                let mut s: Vec<&StrM> = m.s.iter().filter(|s| s.pts.len() >= 3).collect();
                s.sort_by(|a, b| a.o.partial_cmp(&b.o).unwrap_or(std::cmp::Ordering::Equal));
                let uj = if e == 1 { s.last() } else { s.first() };
                if let (Some(uj), Some(si)) = (uj, pm::str_di(m, q)) {
                    if std::ptr::eq(*uj, &m.s[si]) {
                        let sh = pm::a_sh(m, q);
                        let mut pp = poly(&uj.pts, sh);
                        pp.push(pp[0]);
                        p.add(egui::Shape::line(pp, Stroke::new(6.0, Color32::from_rgba_unmultiplied(0xff, 0xc4, 0x00, 190))));
                    }
                }
            }
        }
        // penanda kontak geologi / komposit (belah ketupat) saat digit
        let studio = self.tab_vp == crate::TabVp::Studio;
        if (self.ms.dig || studio) && !self.ms.snap_mati && (!studio || self.ms.sn.bor) && self.sg_aktif() {
            let c = if self.ms.sg == "komp" { Color32::from_rgb(0xe8, 0x59, 0x3c) } else { Color32::from_rgb(0x2e, 0x7d, 0x32) };
            for a in self.sg_pts(q, g) {
                let c0 = pt(a);
                let d = 4.5;
                p.add(egui::Shape::convex_polygon(vec![c0 + egui::vec2(0.0, -d), c0 + egui::vec2(d, 0.0), c0 + egui::vec2(0.0, d), c0 + egui::vec2(-d, 0.0)], c, Stroke::new(1.0, Color32::WHITE)));
            }
        }
        // intercept miring (`msOverlayX`): hanya saat digit / Studio
        if self.ms.dig || self.tab_vp == crate::TabVp::Studio {
            let lm = self.ms.cur().map(|m| pm::miring(m, q, &g.seg3)).unwrap_or_default();
            if !lm.is_empty() {
                let f = egui::FontId::proportional(10.5);
                for x in &lm {
                    p.line_segment([pt(x.a), pt(x.b)], Stroke::new(11.0, Color32::from_rgba_unmultiplied(255, 193, 7, 128)));
                }
                let mut dipakai: Vec<egui::Rect> = Vec::new();
                for x in &lm {
                    let a = if pt(x.a).y < pt(x.b).y { pt(x.a) } else { pt(x.b) };
                    let t = format!("×{}", fmt_angka(x.f, 1));
                    let gl = p.layout_no_wrap(t.clone(), f.clone(), Color32::BLACK);
                    let mut ok = None;
                    for dx in [9.0, -gl.size().x - 15.0] {
                        let r = egui::Align2::LEFT_BOTTOM.anchor_size(a + egui::vec2(dx, -4.0), gl.size());
                        if !dipakai.iter().any(|d| d.intersects(r)) {
                            ok = Some(r);
                            break;
                        }
                    }
                    let Some(r) = ok else { continue };
                    dipakai.push(r);
                    crate::tema::teks_halo(p, r.left_bottom(), egui::Align2::LEFT_BOTTOM, &t, f.clone(), Color32::from_rgb(0x7a, 0x52, 0x00));
                }
                let (lo, hi) = lm.iter().fold((f64::INFINITY, 0.0f64), |a, x| (a.0.min(x.f), a.1.max(x.f)));
                let t = format!(
                    "⚠ {} lubang memotong vein miring · lebar tampak ×{}{} tebal sebenarnya",
                    lm.len(),
                    fmt_angka(lo, 1),
                    if hi - lo >= 0.1 { format!("–{}", fmt_angka(hi, 1)) } else { String::new() }
                );
                let f2 = egui::FontId::proportional(11.5);
                let gl = p.layout_no_wrap(t, f2, Color32::from_rgb(0x3a, 0x2a, 0x00));
                let r = egui::Rect::from_center_size(Pos2::new(rect.center().x, rect.bottom() - 64.0), gl.size() + egui::vec2(18.0, 6.0));
                p.rect_filled(r, 12.0, Color32::from_rgb(0xff, 0xc1, 0x07));
                p.galley(r.min + egui::vec2(9.0, 3.0), gl, Color32::from_rgb(0x3a, 0x2a, 0x00));
            }
        }
        if self.ms.dig {
            if let Some((_, Some(s))) = self.ms.mouse {
                p.circle_stroke(pt(s), 7.0, Stroke::new(2.0, Color32::from_rgb(0xff, 0x6d, 0x00)));
            }
            if self.tab_vp == crate::TabVp::Studio {
                return;
            }
            let nm = self.ms.cur().map(|m| m.nm.clone()).unwrap_or_else(|| "solid baru".into());
            let t = format!(
                "DIGIT · {nm}{}{}",
                self.ms.drw.as_ref().map(|d| format!(" · {} titik, Enter / klik ganda = tutup", d.len())).unwrap_or_default(),
                if self.ms.snap_mati { " · snap mati" } else { " · snap (Alt = bebas)" }
            );
            let f = egui::FontId::proportional(11.0);
            let gl = p.layout_no_wrap(t, f, Color32::WHITE);
            let r = egui::Rect::from_center_size(Pos2::new(rect.center().x, rect.top() + 34.0), gl.size() + egui::vec2(16.0, 6.0));
            p.rect_filled(r, 2.0, Color32::from_rgba_unmultiplied(216, 27, 96, 235));
            p.galley(r.min + egui::vec2(8.0, 3.0), gl, Color32::WHITE);
        }
    }

    /// bilah pemodelan di jendela penampang (`msbar`)
    pub(crate) fn ms_bilah(&mut self, ui: &mut egui::Ui) {
        let q = self.pn.q.clone();
        ui.horizontal_centered(|ui| {
            ui.spacing_mut().item_spacing.x = 5.0;
            let t = if self.ms.dig { "■ Selesai digit" } else { "✎ Digit string" };
            let b = egui::Button::new(RichText::new(t).color(if self.ms.dig { Color32::WHITE } else { crate::tema::teks() })).fill(if self.ms.dig { MAGENTA } else { ui.visuals().widgets.inactive.weak_bg_fill });
            if ui.add(b).on_hover_text("Digit poligon batas vein di penampang ini (D)").clicked() {
                let on = !self.ms.dig;
                self.ms_set_dig(on);
            }
            let nm = self.ms.cur().map(|m| m.nm.clone()).unwrap_or_else(|| "(solid baru)".into());
            let mut cur = self.ms.data.cur;
            egui::ComboBox::from_id_salt("ms-bsel").selected_text(nm).width(140.0).show_ui(ui, |ui| {
                for m in &self.ms.data.l {
                    ui.selectable_value(&mut cur, Some(m.id), &m.nm);
                }
            });
            if cur != self.ms.data.cur {
                self.ms.data.cur = cur;
                self.ms.drw = None;
            }
            if ui.button("+ Solid").on_hover_text("Solid baru").clicked() {
                self.ms_baru(None);
                if !self.ms.dig {
                    self.ms_set_dig(true);
                }
            }
            let mut snap = !self.ms.snap_mati;
            ui.checkbox(&mut snap, "Snap").on_hover_text("Titik menempel ke kontak interval bor, sampel dan string lain. Tahan Alt untuk bebas.");
            self.ms.snap_mati = !snap;
            self.sg_pilih(ui);
            if ui.button("Hapus string ini").on_hover_text("Hapus string solid aktif di penampang ini").clicked() {
                if let Some(i) = self.ms.cur_i() {
                    match pm::str_di(&self.ms.data.l[i], &q) {
                        None => self.pesan = format!("Tidak ada string \"{}\" di penampang ini.", self.ms.data.l[i].nm),
                        Some(si) => {
                            self.ms.snap_u(i);
                            self.ms.data.l[i].s.remove(si);
                            let id = self.ms.data.l[i].id;
                            self.ms_bangun(id, true);
                            self.pesan = "String dihapus · Ctrl+Z untuk membatalkan".into();
                        }
                    }
                }
            }
            if ui.button("↶").on_hover_text("Batalkan perubahan string (Ctrl+Z)").clicked() {
                self.ms_urung();
            }
            let t = match self.ms.cur() {
                None => "Klik ✎ lalu klik titik-titik batas vein; klik titik awal / Enter = tutup.".to_string(),
                Some(m) if m.s.is_empty() => "belum ada string".into(),
                Some(m) => format!(
                    "{} string{}{}{}",
                    m.s.len(),
                    self.ms.res.get(&m.id).map(|r| format!(" · {} m³", fmt_angka(r.vol.round(), 0))).unwrap_or_default(),
                    if pm::str_di(m, &q).is_some() { " · ada di penampang ini" } else { "" },
                    if pm::sama_kerangka(m, &q) { "" } else { " · arah sayatan berbeda" }
                ),
            };
            if ui.button("Panel…").on_hover_text("Panel pemodelan: ujung, cabang, potong, ekspor").clicked() {
                self.ms.buka = true;
            }
            ui.label(RichText::new(t).size(11.5).color(crate::tema::redup()));
        });
    }

    // ------------------------------------------------------------------ 3D

    /// string solid sebagai garis tertutup di 3D (`draw3D`)
    pub(crate) fn ms_di_3d(&self, p: &egui::Painter, rect: egui::Rect, jangkau: f32) {
        if self.ms.data.l.iter().all(|m| !m.on || m.s.is_empty()) {
            return;
        }
        let ke = self.pl_layar(rect, jangkau);
        for m in &self.ms.data.l {
            if !m.on {
                continue;
            }
            let col = c32(&m.col);
            for s in &m.s {
                if s.pts.len() < 2 {
                    continue;
                }
                let pts: Option<Vec<Pos2>> = s.pts.iter().map(|a| {
                    let w = pm::w3(m, s.o, *a);
                    ke(w[0], w[1], w[2])
                }).collect();
                if let Some(pts) = pts {
                    p.add(egui::Shape::closed_line(pts, Stroke::new(1.4, col)));
                }
            }
        }
    }

    // ------------------------------------------------------------------ panel

    /// jendela panel pemodelan (`#mspnl`)
    pub(crate) fn jendela_ms(&mut self, ctx: &egui::Context) {
        if !self.ms.buka || self.proj.is_none() {
            return;
        }
        let mut buka = true;
        let mut aksi: Vec<Aksi> = Vec::new();
        let strs: Vec<(String, String)> = self.str_list().iter().filter(|s| !s.usulan).map(|s| (s.id.to_string(), s.nm.clone())).collect();
        egui::Window::new("Pemodelan string (penampang)").open(&mut buka).resizable(true).default_width(380.0).default_height(560.0).show(ctx, |ui| {
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                self.ms_panel_isi(ui, &mut aksi, &strs);
            });
        });
        if !buka {
            self.ms.buka = false;
        }
        for a in aksi {
            self.ms_aksi(a);
        }
    }

    /// isi panel pemodelan (jendela & panel kanan Studio)
    pub(crate) fn ms_panel_isi(&mut self, ui: &mut egui::Ui, aksi: &mut Vec<Aksi>, strs: &[(String, String)]) {
        ui.label(RichText::new("Gaya Micromine: digit poligon batas vein di tiap Penampang 2D, lalu string disambung menjadi solid. Snap ke kontak interval bor nyala (tahan Alt untuk bebas).").small().color(crate::tema::redup()));
        ui.horizontal(|ui| {
            let nm = self.ms.cur().map(|m| m.nm.clone()).unwrap_or_else(|| "Belum ada solid".into());
            let mut cur = self.ms.data.cur;
            egui::ComboBox::from_id_salt("ms-sel").selected_text(nm).width(200.0).show_ui(ui, |ui| {
                for m in &self.ms.data.l {
                    ui.selectable_value(&mut cur, Some(m.id), &m.nm);
                }
            });
            if cur != self.ms.data.cur {
                aksi.push(Aksi::Pilih(cur));
            }
            if ui.button("+ Solid").clicked() {
                aksi.push(Aksi::Baru);
            }
            if ui.add_enabled(self.ms.cur().is_some(), egui::Button::new("✕")).on_hover_text("Hapus solid & stringnya").clicked() {
                aksi.push(Aksi::Hapus);
            }
        });
        let Some(m) = self.ms.cur().cloned() else { return };
        let id = m.id;
        ui.horizontal_wrapped(|ui| {
            ui.label("Nama");
            let mut nm = m.nm.clone();
            let r = ui.add(egui::TextEdit::singleline(&mut nm).desired_width(110.0));
            if r.changed() && !nm.trim().is_empty() {
                aksi.push(Aksi::Ubah(Box::new(move |m| m.nm = nm.trim().to_string()), false));
            }
            let mut c = oreworks::lapangan::hex_rgb(&m.col).unwrap_or([0xd8, 0x1b, 0x60]);
            if ui.color_edit_button_srgb(&mut c).changed() {
                let h = format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2]);
                aksi.push(Aksi::Ubah(Box::new(move |m| m.col = h), false));
            }
            let mut on = m.on;
            if ui.checkbox(&mut on, "tampil").changed() {
                aksi.push(Aksi::Ubah(Box::new(move |m| m.on = on), false));
            }
        });
        let mut sorot: Option<usize> = None;
        for e in 0..2 {
            let (sing, ket) = pm::nama_ujung(&m, e);
            let au = m.par.is_some() && !m.cap_m && m.cap_auto.as_ref().is_some_and(|a| a.e == e as i32);
            let baris = ui.horizontal(|ui| {
                let mut ket = ket.clone();
                if au {
                    ket += &format!(" — otomatis diteruskan {} m sampai menembus induk", fmt_angka(m.cap_auto.as_ref().unwrap().d, 1));
                }
                ui.add_sized([70.0, 20.0], egui::Label::new(format!("Ujung {sing}"))).on_hover_text(ket);
                let c = m.cap_of(e).to_string();
                let terus = if au && m.cap_auto.as_ref().is_some_and(|a| a.c == "terus") { "terus ke induk" } else { "diteruskan" };
                let nama = |k: &str| match k {
                    "datar" => "datar",
                    "terus" => terus,
                    _ => "runcing",
                };
                let mut cc = c.clone();
                egui::ComboBox::from_id_salt(("ms-cap", e)).selected_text(nama(&c)).width(110.0).show_ui(ui, |ui| {
                    for k in ["titik", "datar", "terus"] {
                        ui.selectable_value(&mut cc, k.to_string(), nama(k));
                    }
                });
                if cc != c {
                    aksi.push(Aksi::Ubah(Box::new(move |m| {
                        m.cap_e[e] = Some(cc);
                        if m.par.is_some() {
                            m.cap_m = true;
                        }
                    }), true));
                }
                let d0 = m.capd_e[e].or((m.capd != 0.0).then_some(m.capd));
                let mut s = d0.map(|d| fmt_angka(d, 2).replace('.', "")).unwrap_or_default();
                let r = ui.add_enabled(c != "datar", egui::TextEdit::singleline(&mut s).desired_width(60.0).hint_text(if c == "datar" { "—" } else { "½ spasi" })).on_hover_text("Jarak ujung dari string terakhir (m); kosong = ½ spasi penampang");
                ui.label("m");
                if r.has_focus() {
                    sorot = Some(e);
                }
                if r.lost_focus() {
                    let v = if s.trim().is_empty() { None } else { Some(oreworks::saring::js_angka(&s.replace(',', ".")).max(0.0)) };
                    let v = v.map(|x| if x.is_nan() { 0.0 } else { x });
                    if v != d0 {
                        aksi.push(Aksi::Ubah(Box::new(move |m| {
                            m.capd_e[e] = v;
                            if m.par.is_some() {
                                m.cap_m = true;
                            }
                        }), true));
                    }
                }
            });
            if baris.response.contains_pointer() || ui.rect_contains_pointer(baris.response.rect) {
                sorot = Some(e);
            }
        }
        let hi_baru = sorot.map(|e| (id, e));
        if hi_baru != self.ms.hi_e {
            aksi.push(Aksi::SorotUjung(sorot));
        }
        if m.par.is_some() && m.cap_m {
            ui.horizontal(|ui| {
                ui.label(RichText::new("Ujung cabang diatur sendiri.").small().color(crate::tema::redup()));
                if ui.button("↺ otomatis").on_hover_text("Kembalikan ujung cabang otomatis (dekat induk = diteruskan, lainnya runcing)").clicked() {
                    aksi.push(Aksi::Ubah(Box::new(|m| m.cap_m = false), true));
                }
            });
        }
        ui.horizontal(|ui| {
            ui.label("Densitas");
            let mut d = m.den;
            if ui.add(egui::DragValue::new(&mut d).speed(0.01).range(0.01..=30.0).max_decimals(3)).changed() {
                aksi.push(Aksi::Ubah(Box::new(move |m| m.den = d), false));
            }
            ui.label("t/m³");
        });
        ui.horizontal(|ui| {
            ui.label("Cabang dari").on_hover_text("Cabang disatukan dengan induknya (boolean union) menjadi satu solid");
            let lain: Vec<(i64, String)> = self.ms.data.l.iter().filter(|x| x.id != id && x.par.is_none()).map(|x| (x.id, x.nm.clone())).collect();
            let mut par = m.par;
            let t = par.and_then(|p| lain.iter().find(|x| x.0 == p)).map(|x| x.1.clone()).unwrap_or_else(|| "(solid sendiri)".into());
            egui::ComboBox::from_id_salt("ms-par").selected_text(t).width(170.0).show_ui(ui, |ui| {
                ui.selectable_value(&mut par, None, "(solid sendiri)");
                for (k, n) in &lain {
                    ui.selectable_value(&mut par, Some(*k), n);
                }
            });
            if par != m.par {
                aksi.push(Aksi::Induk(par));
            }
        });
        let anak = m.par.is_some();
        ui.add_enabled_ui(!anak, |ui| {
            let mut ct = m.clip_topo;
            if ui.checkbox(&mut ct, "Potong di bawah topografi").on_hover_text("Bagian solid di atas topografi dibuang").changed() {
                aksi.push(Aksi::Ubah(Box::new(move |m| m.clip_topo = ct), true));
            }
            ui.horizontal_wrapped(|ui| {
                ui.label("Potong bidang").on_hover_text("Bagian solid di satu sisi bidang struktur dibuang");
                let sid = m.clip_pl.as_ref().and_then(|c| c.get("sid")).map(|s| match s {
                    serde_json::Value::String(s) => s.clone(),
                    x => x.to_string(),
                });
                let side = m.clip_pl.as_ref().and_then(|c| c.get("side")).and_then(|s| s.as_str()).unwrap_or("bawah").to_string();
                let mut s2 = sid.clone();
                let t = s2.as_ref().and_then(|s| strs.iter().find(|x| &x.0 == s)).map(|x| x.1.clone()).unwrap_or_else(|| "(tidak)".into());
                egui::ComboBox::from_id_salt("ms-cpl").selected_text(t).width(120.0).show_ui(ui, |ui| {
                    ui.selectable_value(&mut s2, None, "(tidak)");
                    for (k, n) in strs {
                        ui.selectable_value(&mut s2, Some(k.clone()), n);
                    }
                });
                let mut sd = side.clone();
                ui.end_row();
                ui.add_enabled_ui(s2.is_some(), |ui| {
                    egui::ComboBox::from_id_salt("ms-cps").selected_text(if sd == "atas" { "simpan sisi atas (HW)" } else { "simpan sisi bawah (FW)" }).width(150.0).show_ui(ui, |ui| {
                        ui.selectable_value(&mut sd, "bawah".to_string(), "simpan sisi bawah (FW)");
                        ui.selectable_value(&mut sd, "atas".to_string(), "simpan sisi atas (HW)");
                    });
                });
                if s2 != sid || sd != side {
                    aksi.push(Aksi::Ubah(Box::new(move |m| m.clip_pl = s2.map(|s| serde_json::json!({"sid": s, "side": sd}))), true));
                }
            });
        });
        // info
        if let Some(r) = self.ms.res.get(&id) {
            let tutup = if r.open > 0 || r.nm > 0 { RichText::new(format!("belum tertutup ({} sisi terbuka)", r.open)).color(crate::tema::jelas(Color32::from_rgb(0xc6, 0x28, 0x28))) } else { RichText::new("tertutup").color(crate::tema::jelas(Color32::from_rgb(0x2e, 0x7d, 0x32))) };
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(format!("{} m³", fmt_angka(r.vol.round(), 0))).strong());
                ui.label(format!("· {} t · {} string · {} segitiga ·", fmt_angka((r.vol * m.den).round(), 0), r.ns, fmt_angka(r.nt as f64, 0)));
                ui.label(tutup);
            });
            if let Some(k) = &m.m {
                ui.label(RichText::new(if k == "h" { "Level horizontal".to_string() } else { format!("Penampang vertikal az {}°", fmt_angka(m.az, 1)) }).small().color(crate::tema::redup()));
            }
        }
        if let Some(p) = m.par.and_then(|p| self.ms.data.cari(p)) {
            ui.label(RichText::new(format!("Cabang dari {}: solid ini disatukan ke induknya (lihat volume di induk).", p.nm)).small());
        } else {
            let kk: Vec<String> = self.ms.data.l.iter().filter(|k| k.par == Some(id)).map(|k| k.nm.clone()).collect();
            let bst = self.ms.bst.get(&id);
            if !kk.is_empty() || bst.is_some() {
                let mut t = if kk.is_empty() { String::new() } else { format!("Cabang: {} · ", kk.join(", ")) };
                if let Some((b, pisah)) = bst {
                    t += b;
                    if !pisah.is_empty() {
                        t += &format!(" · terpisah dari induk: {}", pisah.join(", "));
                    }
                }
                ui.label(RichText::new(t).small());
            }
        }
        self.ms_info_x(ui, &m, aksi);
        // daftar string
        let mut s: Vec<(usize, &StrM)> = m.s.iter().enumerate().collect();
        s.sort_by(|a, b| a.1.o.partial_cmp(&b.1.o).unwrap_or(std::cmp::Ordering::Equal));
        for (i, st) in s {
            ui.horizontal(|ui| {
                let o = if m.m.as_deref() == Some("h") { format!("RL {}", fmt_angka(r3(st.o), 2)) } else { format!("Geser {}{}", if st.o >= 0.0 { "+" } else { "" }, fmt_angka((st.o * 100.0).round() / 100.0, 2)) };
                ui.label(format!("{o} m · {} titik", st.pts.len()));
                if pm::self_x(&st.pts) {
                    ui.label(RichText::new("silang").color(crate::tema::jelas(Color32::from_rgb(0xc6, 0x28, 0x28))));
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button("✕").on_hover_text("Hapus string").clicked() {
                        aksi.push(Aksi::HapusStr(i));
                    }
                    if ui.small_button("↗").on_hover_text("Buka penampang ini").clicked() {
                        aksi.push(Aksi::Ke(i));
                    }
                });
            });
        }
        ui.horizontal(|ui| {
            if ui.button(RichText::new("✎ Digit di penampang").strong()).clicked() {
                aksi.push(Aksi::Digit);
            }
            if ui.button("Bangun solid").on_hover_text("Bangun ulang solid dari string").clicked() {
                aksi.push(Aksi::Bangun);
            }
        });
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new("Ekspor solid").small().color(crate::tema::redup()));
            for (k, t, tip) in [("obj", "OBJ", ""), ("dxf", "DXF", ""), ("str", "STR+DTM", "Surpac .str + .dtm"), ("sdxf", "String DXF", "String penampang sebagai polyline 3D (DXF)")] {
                let r = ui.button(t);
                let r = if tip.is_empty() { r } else { r.on_hover_text(tip) };
                if r.clicked() {
                    aksi.push(Aksi::Ekspor(k));
                }
            }
        });
        if !self.ms.pesan.is_empty() {
            ui.label(RichText::new(&self.ms.pesan).small().color(crate::tema::redup()));
        }
    }

    /// `msInfoX`: kerapatan string, saran mode Level, union terpisah dari induk
    fn ms_info_x(&self, ui: &mut egui::Ui, m: &ModelS, aksi: &mut Vec<Aksi>) {
        let kuning = Color32::from_rgb(0x7a, 0x52, 0x00);
        if let Some((sp, tb)) = pm::kerapatan(m).filter(|k| k.1 > 0.0) {
            let r = sp / tb;
            let ok = r <= 8.0;
            let (bg, fg) = if ok { (Color32::from_rgb(0xe6, 0xf4, 0xea), Color32::from_rgb(0x1e, 0x6b, 0x34)) } else { (Color32::from_rgb(0xff, 0xf4, 0xc2), kuning) };
            let tip = if ok { "Spasi penampang cukup rapat terhadap tebal vein.".to_string() } else { format!("Spasi antar-string {}× tebal vein. Bentuk di antara penampang hanya ditarik lurus: tambah penampang di tengah bila vein berbelok, menipis, atau bercabang.", fmt_angka(r, 0)) };
            egui::Frame::new().fill(bg).corner_radius(10.0).inner_margin(egui::Margin::symmetric(7, 1)).show(ui, |ui| {
                ui.label(RichText::new(format!("● spasi {} m · tebal ±{} m", fmt_angka(sp, 1), fmt_angka(tb, 1))).color(fg).strong().small());
            }).response.on_hover_text(tip);
        }
        let saran_box = |ui: &mut egui::Ui, isi: &mut dyn FnMut(&mut egui::Ui)| {
            egui::Frame::new().fill(Color32::from_rgb(0xff, 0xf8, 0xe1)).stroke(Stroke::new(1.0, Color32::from_rgb(0xf0, 0xc0, 0x40))).corner_radius(4.0).inner_margin(6).show(ui, |ui| {
                crate::tema::mode_kertas(ui);
                isi(ui)
            });
        };
        if m.m.as_deref() == Some("v") && m.s.len() == 1 && (m.par.is_some() || !self.ms.dig) {
            saran_box(ui, &mut |ui| {
                ui.label(RichText::new("Baru 1 string penampang. Tubuh pendek atau miring di antara penampang (mis. jog) lebih pas didigit di mode Level (RL).").small());
                if ui.button("Solid baru mode Level").clicked() {
                    aksi.push(Aksi::KeLevel);
                }
            });
        }
        let pid = m.par.unwrap_or(m.id);
        let pisah = self.ms.bst.get(&pid).map(|b| b.1.clone()).unwrap_or_default();
        if !pisah.is_empty() && (m.par.is_none() || pisah.contains(&m.nm)) {
            let induk = self.ms.data.cari(pid).map(|p| p.nm.clone()).unwrap_or_default();
            let nb = self.ms.res.get(&pid).and_then(|r| r.nb).unwrap_or(pisah.len() + 1);
            saran_box(ui, &mut |ui| {
                ui.label(RichText::new(format!("⚠ Union jadi {nb} bagian: {} tidak menyentuh {induk}. Teruskan ujung cabang yang dekat induk, atau tambah string di celahnya.", pisah.join(", "))).small().color(kuning));
                if ui.button("Perpanjang ujung ke induk +5 m").clicked() {
                    aksi.push(Aksi::Perpanjang(pid, pisah.clone()));
                }
            });
        } else if m.par.is_none() {
            if let Some(nb) = self.ms.res.get(&m.id).and_then(|r| r.nb).filter(|n| *n > 1) {
                saran_box(ui, &mut |ui| {
                    ui.label(RichText::new(format!("⚠ Solid terdiri dari {nb} bagian (terpotong topografi / bidang, atau string tidak bersambung).")).small().color(kuning));
                });
            }
        }
    }

    fn ms_aksi(&mut self, a: Aksi) {
        match a {
            Aksi::Pilih(c) => {
                self.ms.data.cur = c;
                self.ms.drw = None;
            }
            Aksi::Baru => {
                self.ms_baru(None);
            }
            Aksi::Hapus => {
                let Some(m) = self.ms.cur().cloned() else { return };
                let ya = rfd::MessageDialog::new().set_title("Pemodelan").set_description(format!("Hapus solid \"{}\" beserta {} string-nya?", m.nm, m.s.len())).set_buttons(rfd::MessageButtons::OkCancel).show() == rfd::MessageDialogResult::Ok;
                if ya {
                    self.ms_hapus(m.id);
                }
            }
            Aksi::Ubah(f, bangun) => {
                let Some(i) = self.ms.cur_i() else { return };
                let lama = self.ms.data.l[i].clone();
                f(&mut self.ms.data.l[i]);
                let m = self.ms.data.l[i].clone();
                self.kotor = true;
                if bangun {
                    self.ms_bangun(m.id, true);
                } else if m.nm != lama.nm || m.col != lama.col || m.on != lama.on {
                    // nama / warna / tampil mengikuti wireframe
                    if let Some(w) = self.ms_wf(m.par.unwrap_or(m.id)) {
                        let warna = oreworks::lapangan::hex_rgb(&m.col).unwrap_or([0xd8, 0x1b, 0x60]);
                        if m.on != lama.on {
                            self.on.insert(Kunci::Wireframe(w), m.on);
                        }
                        if m.par.is_none() {
                            if let Some(p) = self.proj.as_mut() {
                                let ww = &mut Arc::make_mut(p).wireframe[w];
                                ww.nm = m.nm.clone();
                                if m.nm != lama.nm {
                                    ww.dom = Some(m.nm.clone());
                                }
                                ww.warna = warna;
                            }
                        }
                    }
                }
            }
            Aksi::Induk(par) => {
                let Some(i) = self.ms.cur_i() else { return };
                let lama = self.ms.data.l[i].par;
                if let Some(p) = par.and_then(|p| self.ms.data.cari(p)) {
                    if p.par.is_some() {
                        self.pesan = "Induk tidak boleh berupa cabang.".into();
                        return;
                    }
                }
                self.ms.data.l[i].par = par;
                let id = self.ms.data.l[i].id;
                if let Some(o) = lama.filter(|o| Some(*o) != par) {
                    self.ms_bangun(o, true);
                }
                self.ms_bangun(id, true);
            }
            Aksi::HapusStr(si) => {
                let Some(i) = self.ms.cur_i() else { return };
                self.ms.snap_u(i);
                self.ms.data.l[i].s.remove(si);
                let id = self.ms.data.l[i].id;
                self.ms_bangun(id, true);
            }
            Aksi::Ke(si) => {
                let Some(m) = self.ms.cur().cloned() else { return };
                let Some(s) = m.s.get(si) else { return };
                self.pn.q = pm::sayatan_string(&m, s, &self.pn.q);
                self.pn.v = None;
                self.tab_vp = crate::TabVp::Penampang;
            }
            Aksi::Digit => {
                self.ms_set_dig(true);
                if let Some(m) = self.ms.cur().cloned() {
                    if !m.s.is_empty() && !pm::sama_kerangka(&m, &self.pn.q) {
                        self.pn.q = pm::sayatan_string(&m, &m.s[0], &self.pn.q);
                        self.pn.v = None;
                    }
                }
            }
            Aksi::Bangun => {
                if let Some(id) = self.ms.data.cur {
                    self.ms_bangun(id, false);
                }
            }
            Aksi::Ekspor(k) => self.ms_ekspor(k),
            Aksi::KeLevel => {
                let Some(m) = self.ms.cur().cloned() else { return };
                let id = self.ms_baru(Some(format!("{}-RL", m.nm)));
                if let Some(i) = self.ms.idx(id) {
                    let c = &mut self.ms.data.l[i];
                    c.par = m.par;
                    c.cap = m.cap.clone();
                    c.den = m.den;
                    c.col = m.col.clone();
                }
                self.pn.q.m = oreworks::penampang::Mode::Level;
                self.pn.v = None;
                self.pesan = format!("Solid \"{}-RL\" dibuat di mode Level: digit poligon tubuhnya di beberapa RL (mis. tiap 10 m). Hapus solid 1-string lama bila sudah terwakili.", m.nm);
            }
            Aksi::Perpanjang(induk, pisah) => {
                let nm = pm::perpanjang(&mut self.ms.data.l, induk, &pisah);
                if !nm.is_empty() {
                    self.kotor = true;
                    self.ms_bangun(induk, true);
                    self.pesan = format!("Ujung {} diperpanjang 5 m ke arah induk.", nm.iter().map(|n| format!("\"{n}\"")).collect::<Vec<_>>().join(", "));
                }
            }
            Aksi::SorotUjung(e) => {
                self.ms.hi_e = e.and_then(|e| self.ms.data.cur.map(|id| (id, e)));
            }
        }
    }

    pub(crate) fn ms_ekspor(&mut self, k: &str) {
        let Some(i) = self.ms.cur_i() else {
            self.ms.pesan = "Belum ada solid. Buat dulu dengan + Solid.".into();
            return;
        };
        let m = self.ms.data.l[i].clone();
        let tulis = |nama: String, ext: &str, isi: String| -> Result<String, String> {
            let t = match std::env::var_os("OW_UJI_EKSPOR") {
                Some(d) => Some(std::path::PathBuf::from(d).join(&nama)),
                None => rfd::FileDialog::new().set_file_name(&nama).add_filter(ext, &[ext]).save_file(),
            };
            let Some(t) = t else { return Err(String::new()) };
            std::fs::write(&t, isi).map(|_| t.display().to_string()).map_err(|e| format!("Gagal menulis {}: {e}", t.display()))
        };
        let sl = pm::slug(&m.nm);
        if k == "sdxf" {
            if m.s.is_empty() {
                self.ms.pesan = "Belum ada string.".into();
                return;
            }
            self.ms.pesan = tulis(format!("{sl}_string.dxf"), "dxf", pm::dxf_string(&m)).unwrap_or_else(|e| e);
            return;
        }
        let Some(r) = self.ms_solid(i) else {
            self.ms.pesan = format!("Solid \"{}\" belum punya string.", m.nm);
            return;
        };
        self.ms.pesan = match k {
            "obj" => tulis(format!("{sl}.obj"), "obj", pm::obj(&m, &r)).unwrap_or_else(|e| e),
            "dxf" => tulis(format!("{sl}.dxf"), "dxf", pm::dxf(&m, &r)).unwrap_or_else(|e| e),
            _ => {
                let h = crate::ui_impor::waktu_iso();
                let ang = |a: usize, b: usize| h.get(a..b).and_then(|x| x.parse::<u32>().ok()).unwrap_or(1);
                let (s, dt) = pm::str_dtm(&m, &r, &pm::sdate(ang(0, 4) as i32, ang(5, 7), ang(8, 10)));
                let sn = sl.to_lowercase();
                match tulis(format!("{sn}.str"), "str", s) {
                    Ok(a) => {
                        let b = tulis(format!("{sn}.dtm"), "dtm", dt).unwrap_or_else(|e| e);
                        format!("{a} · {b}")
                    }
                    Err(e) => e,
                }
            }
        };
        if self.ms.pesan.is_empty() {
            return;
        }
        self.ms.pesan = format!("Tersimpan: {}", self.ms.pesan);
    }
}

pub enum Aksi {
    Pilih(Option<i64>),
    Baru,
    Hapus,
    /// ubah model aktif; `true` = bangun ulang
    Ubah(Box<dyn FnOnce(&mut ModelS)>, bool),
    Induk(Option<i64>),
    HapusStr(usize),
    Ke(usize),
    Digit,
    Bangun,
    Ekspor(&'static str),
    /// solid baru mode Level dari solid 1-string (`keLevel`)
    KeLevel,
    /// teruskan ujung cabang terpisah ke induk +5 m (`perpanjang`)
    Perpanjang(i64, Vec<String>),
    /// sorot ujung (0 / 1) solid aktif di 3D & penampang (`hiUjung`); None = padam
    SorotUjung(Option<usize>),
}

impl App {
    pub(crate) fn ms_digit_mulai(&mut self) {
        self.ms_aksi(Aksi::Digit);
    }
}

impl App {
    /// centang tampil solid (pohon project)
    pub(crate) fn ms_tampil(&mut self, id: i64, on: bool) {
        let Some(i) = self.ms.idx(id) else { return };
        self.ms.data.l[i].on = on;
        let par = self.ms.data.l[i].par;
        if let Some(w) = self.ms_wf(par.unwrap_or(id)) {
            if par.is_none() {
                self.on.insert(Kunci::Wireframe(w), on);
            }
        }
        self.kotor = true;
    }
}

impl App {
    pub(crate) fn ms_urung_pub(&mut self) {
        self.ms_urung();
    }
    pub(crate) fn ms_aksi_pub(&mut self, a: Aksi) {
        self.ms_aksi(a);
    }
}
