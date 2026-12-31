//! UI Studio Implisit (HTML Ore Works 0.29+): jendela Domain / Flag / String / Wireframe + Bangun Vein,
//! alat flag / hapus / digit / sunting string di penampang, jejak solid & flag di penampang dan 3D.
use crate::{App, Kunci};
use eframe::egui::{self, Color32, Pos2, Stroke};
use oreworks::fmt_id;
use oreworks::implisit::{self as im, Bidang, Ctx, Dom, Implisit, StrK};
use oreworks::implisit_mesin::{self as mesin, Kontak, Stat};
use oreworks::model::{ImTanda, Wireframe};
use oreworks::penampang::{Kumpulan, Mode, Sayatan};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ModeIm {
    Flag,
    Hapus,
    Digit,
    Sunting,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum TabIm {
    #[default]
    Dom,
    Flag,
    Str,
    Wf,
}

/// hasil bangun satu domain (`IM.R[id]`)
#[derive(Clone, Debug, Default)]
pub struct ResIm {
    pub v: Vec<f64>,
    pub t: Vec<u32>,
    pub st: Option<Stat>,
    pub err: Option<String>,
    pub eksak: bool,
    pub ms: f64,
    /// union induk + cabang: (volume, bagian) / galat
    pub uni: Option<Result<(f64, usize), String>>,
}

#[derive(Clone, Debug)]
struct Turun {
    pos: Pos2,
    kotak: bool,
    kena: Option<(String, f64)>,
}

#[derive(Default)]
pub struct StateIm {
    /// rect jendela terakhir (demo berkursor)
    pub r_win: Option<egui::Rect>,
    pub data: Implisit,
    pub buka: bool,
    pub tab: TabIm,
    pub mode: Option<ModeIm>,
    pub role: String,
    pub cur: Vec<[f64; 2]>,
    undo: Vec<Implisit>,
    pub res: HashMap<i64, ResIm>,
    msg_dom: String,
    msg_flag: String,
    msg_str: String,
    msg_wf: String,
    msg_vs: String,
    nm_baru: String,
    kol: String,
    peta: HashMap<(String, String), String>,
    wf: String,
    wf_dom: Option<i64>,
    wf_keep: bool,
    pub(crate) jadwal: Option<f64>,
    turun: Option<Turun>,
    kotak: Option<[Pos2; 2]>,
    seret: Option<(usize, usize)>,
    snap: Option<Pos2>,
    pub edit: Option<usize>,
    /// cache kontak domain aktif (ver, domain)
    kc: Option<(u64, i64, Vec<Kontak>)>,
    /// tabel intercept
    pub it_buka: bool,
    it_dom: Option<i64>,
    it_el: String,
    it_e2: String,
    it_cut: f64,
    it_solid: bool,
    /// mode Stratified / Laterit
    pub strata: bool,
    pub sl: crate::ui_strata::StateSl,
}

/// warna "#rrggbb"
pub fn c32(hex: &str) -> Color32 {
    let c = oreworks::lapangan::hex_rgb(hex).unwrap_or([0xd8, 0x1b, 0x60]);
    Color32::from_rgb(c[0], c[1], c[2])
}

fn hex(c: Color32) -> String {
    format!("#{:02x}{:02x}{:02x}", c.r(), c.g(), c.b())
}

const ENV_SET: [(&str, &str); 4] = [("cut", "COG halo ≥"), ("dil", "Dilusi maks (m)"), ("minL", "Panjang min (m)"), ("ext", "Perluasan maks (m)")];

impl App {
    // ------------------------------------------------------------------ data

    /// muat blok `implisit` dari blok pemodelan project (`msRestore`)
    pub(crate) fn im_muat(&mut self) {
        let buka = self.im.buka;
        let j = self.ms.data.lain.get("implisit").cloned();
        self.im = StateIm { buka, role: "HW".into(), wf_keep: true, it_cut: 0.5, it_solid: true, ..Default::default() };
        if let Some(j) = j.filter(|j| j.is_object()) {
            self.im.data = Implisit::dari(&j);
        }
        self.sl_muat();
        if self.im.data.doms.is_empty() {
            return;
        }
        // wireframe implisit dikenali dari namanya, lalu dibangun ulang dari flag & string
        let mut ada: Vec<i64> = Vec::new();
        if let Some(p) = self.proj.as_mut() {
            let p = Arc::make_mut(p);
            for d in &self.im.data.doms {
                if let Some(w) = p.wireframe.iter_mut().find(|w| !w.dihapus && w.ms.is_none() && w.nm == format!("{} (implisit)", d.nm)) {
                    w.im = Some(ImTanda::Dom(d.id));
                    ada.push(d.id);
                }
                if let Some(w) = p.wireframe.iter_mut().find(|w| !w.dihapus && w.ms.is_none() && w.nm == format!("{} + cabang (union)", d.nm)) {
                    w.im = Some(ImTanda::Union(d.id));
                }
            }
            if let Some(w) = p.wireframe.iter_mut().find(|w| !w.dihapus && w.ms.is_none() && w.nm.starts_with("Union implisit (")) {
                w.im = Some(ImTanda::Semua);
            }
        }
        let l: Vec<i64> = self.im.data.doms.iter().map(|d| d.id).collect();
        for id in self.im.data.urut_bangun(&l) {
            let d = self.im.data.dom(id).cloned().unwrap();
            if ada.contains(&id) || d.eksak.is_some() {
                self.im_bangun(id, true);
            }
        }
        let akar: Vec<i64> = self.im.data.doms.iter().filter(|d| d.par.is_none() && d.env.is_none()).map(|d| d.id).collect();
        for r in akar {
            if self.im_wf(ImTanda::Union(r)).is_some() {
                self.im_union_induk(r);
            }
        }
    }

    /// konteks data project (`activeHoles`, `asActive`, `geoActive`, `STP`, topografi)
    pub(crate) fn im_dgn<R>(&self, f: impl FnOnce(&Ctx) -> R) -> Option<R> {
        let p = self.proj.clone()?;
        let dson = |i: usize| !p.dataset[i].pemetaan && self.on_(Kunci::Dataset(i));
        let o = p.origin;
        let bor = oreworks::ekspor::lubang_aktif(&p, &dson)
            .into_iter()
            .map(|(h, _)| (h.id.clone(), im::Bor::baru(h.p.iter().map(|q| [q[0] + o[0], q[1] + o[1], q[2] + o[2]]).collect())))
            .collect();
        let asy = oreworks::ekspor::interval_aktif(&p, &dson, |d| &d.ael);
        let geo = oreworks::ekspor::interval_aktif(&p, &dson, |d| &d.geo);
        let stp: Vec<[f64; 5]> = self.stp_list().iter().filter(|s| s.on && !s.lin()).map(|s| [s.e, s.n, s.z, s.dip, s.dd]).collect();
        let dr = self.drape_sekarang();
        let ada_topo = !dr.topo.is_empty();
        let tz = |e: f64, n: f64| -> Option<f64> {
            let z = dr.z_topo(e, n);
            z.is_finite().then_some(z)
        };
        let cx = Ctx { bor, asy, geo, stp, topo: if ada_topo { Some(&tz) } else { None } };
        Some(f(&cx))
    }

    fn im_kolom_as(&self) -> Vec<String> {
        let Some(p) = &self.proj else { return Vec::new() };
        let mut a: Vec<String> = Vec::new();
        for (i, d) in p.dataset.iter().enumerate() {
            if self.on_(Kunci::Dataset(i)) {
                a.extend(d.acols.iter().cloned());
            }
        }
        Ctx::kolom_as(&a)
    }

    fn im_kolom_geo(&self) -> Vec<String> {
        let Some(p) = &self.proj else { return Vec::new() };
        let mut a: Vec<String> = Vec::new();
        for (i, d) in p.dataset.iter().enumerate() {
            if self.on_(Kunci::Dataset(i)) {
                for c in &d.gcols {
                    if !a.contains(c) {
                        a.push(c.clone());
                    }
                }
            }
        }
        a
    }

    pub(crate) fn im_kolom_as_pub(&self) -> Vec<String> {
        self.im_kolom_as()
    }

    pub(crate) fn im_kolom_geo_pub(&self) -> Vec<String> {
        self.im_kolom_geo()
    }

    pub(crate) fn im_tulis_pub(nama: String, ext: &str, isi: String) -> Result<String, String> {
        Self::im_tulis(nama, ext, isi)
    }

    pub(crate) fn im_ekspor_pub(&mut self, l: Vec<(String, Vec<f64>, Vec<u32>)>, fx: &str, nama: &str) {
        self.im_ekspor(l, fx, nama)
    }

    fn im_el(&mut self) -> String {
        let els = self.im_kolom_as();
        let o = &mut self.im.data.opt;
        if o.el.is_empty() || !els.contains(&o.el) {
            o.el = els.iter().find(|x| x.to_lowercase().starts_with("au")).or(els.first()).cloned().unwrap_or_default();
        }
        o.el.clone()
    }

    fn im_undo(&mut self) {
        let mut s = self.im.data.clone();
        s.ver = 0;
        self.im.undo.push(s);
        if self.im.undo.len() > 40 {
            self.im.undo.remove(0);
        }
    }

    fn im_urung(&mut self) {
        let Some(mut s) = self.im.undo.pop() else { return };
        s.ver = self.im.data.ver + 1;
        self.im.data = s;
        self.im_kotor();
    }

    /// data berubah (`kotor`): simpan, jadwal bangun ulang otomatis
    fn im_kotor(&mut self) {
        self.im.data.ver += 1;
        self.kotor = true;
        self.im.kc = None;
        if self.im.data.opt.auto {
            // waktu mulai diisi di frame berikutnya (jendela_im)
            self.im.jadwal = Some(-1.0);
        }
    }

    fn im_wf(&self, t: ImTanda) -> Option<usize> {
        self.proj.as_ref()?.wireframe.iter().position(|w| !w.dihapus && w.im == Some(t))
    }

    fn im_wf_hapus(&mut self, t: ImTanda) {
        let Some(i) = self.im_wf(t) else { return };
        let Some(p) = self.proj.as_mut() else { return };
        let w = &mut Arc::make_mut(p).wireframe[i];
        w.dihapus = true;
        w.on = false;
        self.on.insert(Kunci::Wireframe(i), false);
        self.item.remove(&Kunci::Wireframe(i));
    }

    fn im_wf_pasang(&mut self, t: ImTanda, nm: String, col: &str, dom: &str, v: Vec<f64>, tt: Vec<u32>) {
        let warna = oreworks::lapangan::hex_rgb(col).unwrap_or([0xd8, 0x1b, 0x60]);
        let op = self.im.data.opt.op as f32;
        let ada = self.im_wf(t);
        let Some(p) = self.proj.as_mut() else { return };
        let p = Arc::make_mut(p);
        match ada {
            Some(i) => {
                let w = &mut p.wireframe[i];
                w.v = v;
                w.t = tt;
                w.nm = nm;
                w.warna = warna;
                w.ganti += 1;
                self.item.remove(&Kunci::Wireframe(i));
            }
            None => {
                p.wireframe.push(Wireframe { nm, on: true, warna, opasitas: op, v, t: tt, dom: Some(dom.to_string()), use_dom: None, dihapus: false, ganti: 0, ms: None, im: Some(t) });
                let i = p.wireframe.len() - 1;
                self.on.insert(Kunci::Wireframe(i), true);
            }
        }
        self.an.pt.c = None;
        self.im_tampil_wi();
    }

    /// `tampilWi`: union induk + cabang menggantikan kulit masing-masing
    fn im_tampil_wi(&mut self) {
        let Some(p) = &self.proj else { return };
        let mut set: Vec<(usize, bool)> = Vec::new();
        let dt = &self.im.data;
        for (i, w) in p.wireframe.iter().enumerate() {
            if w.dihapus {
                continue;
            }
            match w.im {
                Some(ImTanda::Dom(id)) => {
                    let Some(d) = dt.dom(id) else { continue };
                    let r = if d.par.is_some() && d.env.is_none() { d.par.and_then(|x| dt.dom(x)) } else { Some(d) };
                    let u = dt.opt.uni && r.is_some_and(|r| p.wireframe.iter().any(|x| !x.dihapus && x.im == Some(ImTanda::Union(r.id))));
                    let on = d.vis && !(u && r.is_some_and(|r| dt.grup(r.id).contains(&id)));
                    set.push((i, on));
                }
                Some(ImTanda::Union(id)) => set.push((i, dt.dom(id).is_some_and(|d| dt.opt.uni && d.vis))),
                _ => {}
            }
        }
        for (i, on) in set {
            self.on.insert(Kunci::Wireframe(i), on);
        }
    }

    /// `bangun(d)`: satu domain → wireframe "nm (implisit)"
    fn im_bangun(&mut self, id: i64, diam: bool) -> bool {
        let Some(d) = self.im.data.dom(id).cloned() else { return false };
        let t0 = std::time::Instant::now();
        let r: Result<ResIm, String> = if let Some(e) = &d.eksak {
            match self.proj.as_ref().and_then(|p| p.wireframe.iter().find(|w| !w.dihapus && w.nm == *e && w.im.is_none())) {
                Some(w) => Ok(ResIm { v: w.v.clone(), t: w.t.clone(), st: Some(Stat { vol: mesin::vol_mesh(&w.v, &w.t), ..Default::default() }), eksak: true, ..Default::default() }),
                None => Err(format!("wireframe eksak \"{e}\" tidak ada")),
            }
        } else {
            let dt = self.im.data.clone();
            match self.im_dgn(|cx| im::bangun_dom(&dt, cx, &d)) {
                Some(Ok((h, _))) => Ok(ResIm { v: h.v, t: h.t, st: Some(h.st), ..Default::default() }),
                Some(Err(e)) => Err(e),
                None => Err("project belum dibuka".into()),
            }
        };
        match r {
            Ok(mut r) => {
                r.ms = t0.elapsed().as_secs_f64() * 1000.0;
                if !r.eksak {
                    self.im_wf_pasang(ImTanda::Dom(id), format!("{} (implisit)", d.nm), &d.col, &d.nm, r.v.clone(), r.t.clone());
                }
                self.im.res.insert(id, r);
                true
            }
            Err(e) => {
                if !diam {
                    self.pesan = format!("Implisit \"{}\": {e}", d.nm);
                }
                self.im.res.insert(id, ResIm { err: Some(e), ..Default::default() });
                false
            }
        }
    }

    /// `unionInduk`
    fn im_union_induk(&mut self, id: i64) {
        let g: Vec<i64> = self.im.data.grup(id);
        let l: Vec<(Vec<f64>, Vec<u32>)> = g.iter().filter_map(|i| self.im.res.get(i)).filter(|r| !r.v.is_empty()).map(|r| (r.v.clone(), r.t.clone())).collect();
        if !self.im.data.opt.uni || l.len() < 2 {
            self.im_wf_hapus(ImTanda::Union(id));
            self.im_tampil_wi();
            return;
        }
        let Some(d) = self.im.data.dom(id).cloned() else { return };
        let u = im::union_mesh(&l.iter().map(|(v, t)| (v.as_slice(), t.as_slice())).collect::<Vec<_>>());
        let hasil = match u {
            Some((v, t, vol, nb)) => {
                self.im_wf_pasang(ImTanda::Union(id), format!("{} + cabang (union)", d.nm), &d.col, &d.nm, v, t);
                Ok((vol, nb))
            }
            None => Err("union kosong".to_string()),
        };
        if let Some(r) = self.im.res.get_mut(&id) {
            r.uni = Some(hasil);
        }
        self.im_tampil_wi();
    }

    /// `bangunGrup`: induk + cabang + selubung, lalu union
    pub(crate) fn im_bangun_grup(&mut self, id: i64) {
        let l = self.im.data.anggota_grup(id);
        for x in l {
            self.im_bangun(x, true);
        }
        if let Some(d) = self.im.data.dom(id) {
            let r = self.im.data.akar(d);
            let r = self.im.data.dom(r).map(|x| if self.im.data.is_kid(x) { x.par.unwrap() } else { x.id }).unwrap_or(r);
            self.im_union_induk(r);
        }
        if let Some(e) = self.im.data.dom(id).and_then(|d| self.im.res.get(&d.id)).and_then(|r| r.err.clone()) {
            self.pesan = format!("Implisit: {e}");
        }
    }

    pub(crate) fn im_bangun_semua(&mut self) {
        let l: Vec<i64> = self.im.data.doms.iter().map(|d| d.id).collect();
        let mut n = 0;
        for id in self.im.data.urut_bangun(&l) {
            if self.im_bangun(id, true) {
                n += 1;
            }
        }
        for r in self.im.data.doms.iter().filter(|x| x.par.is_none() && x.env.is_none()).map(|x| x.id).collect::<Vec<_>>() {
            self.im_union_induk(r);
        }
        self.pesan = format!("{n} dari {} domain dibangun.", self.im.data.doms.len());
    }

    fn im_union_semua(&mut self) {
        let l: Vec<(Vec<f64>, Vec<u32>)> = self.im.data.doms.iter().filter_map(|d| self.im.res.get(&d.id)).filter(|r| !r.v.is_empty()).map(|r| (r.v.clone(), r.t.clone())).collect();
        if l.len() < 2 {
            self.pesan = "Perlu ≥ 2 domain yang sudah dibangun.".into();
            return;
        }
        match im::union_mesh(&l.iter().map(|(v, t)| (v.as_slice(), t.as_slice())).collect::<Vec<_>>()) {
            Some((v, t, vol, nb)) => {
                self.im_wf_pasang(ImTanda::Semua, format!("Union implisit ({} domain)", l.len()), "#5e35b1", "implisit", v, t);
                let sg = self.im.data.opt.sg;
                self.im.msg_vs = format!("Union semua: {} m³ · {} t · {nb} bagian.", fmt_id(vol, 0), fmt_id(vol * sg, 0));
                self.pesan = self.im.msg_vs.clone();
            }
            None => self.pesan = "Union gagal: hasil kosong.".into(),
        }
    }

    fn im_hapus_dom(&mut self, id: i64) {
        self.im_undo();
        self.im_wf_hapus(ImTanda::Dom(id));
        self.im_wf_hapus(ImTanda::Union(id));
        self.im.res.remove(&id);
        self.im.data.hapus_dom(id);
        self.im_kotor();
    }

    /// wireframe luar (`wiLuar`)
    fn im_wf_luar(&self) -> Vec<String> {
        self.proj.as_ref().map(|p| p.wireframe.iter().filter(|w| !w.dihapus && w.im.is_none() && w.ms.is_none() && !w.t.is_empty()).map(|w| w.nm.clone()).collect()).unwrap_or_default()
    }

    fn im_tulis(nama: String, ext: &str, isi: String) -> Result<String, String> {
        let t = match std::env::var_os("OW_UJI_EKSPOR") {
            Some(d) => Some(std::path::PathBuf::from(d).join(&nama)),
            None => rfd::FileDialog::new().set_file_name(&nama).add_filter(ext, &[ext]).save_file(),
        };
        let Some(t) = t else { return Err(String::new()) };
        std::fs::write(&t, isi).map(|_| t.display().to_string()).map_err(|e| format!("Gagal menulis {}: {e}", t.display()))
    }

    fn im_ekspor(&mut self, l: Vec<(String, Vec<f64>, Vec<u32>)>, fx: &str, nama: &str) {
        if l.is_empty() {
            self.pesan = "Belum ada solid.".into();
            return;
        }
        let rf: Vec<(String, &[f64], &[u32])> = l.iter().map(|(n, v, t)| (n.clone(), v.as_slice(), t.as_slice())).collect();
        let sl = oreworks::pemodelan::slug(nama);
        let r = match fx {
            "obj" => Self::im_tulis(format!("{sl}.obj"), "obj", im::obj_teks(&rf)),
            "dxf" => Self::im_tulis(format!("{sl}.dxf"), "dxf", im::dxf_teks(&rf)),
            _ => {
                let h = crate::ui_impor::waktu_iso();
                let ang = |a: usize, b: usize| h.get(a..b).and_then(|x| x.parse::<u32>().ok()).unwrap_or(1);
                let sd = oreworks::pemodelan::sdate(ang(0, 4) as i32, ang(5, 7), ang(8, 10));
                // dialog hanya untuk .str pertama; berkas lain ditulis ke folder yang sama dengan namanya sendiri
                let mut semua = im::str_dtm_semua(&l, &sd).into_iter();
                let (sn, s, d) = semua.next().unwrap();
                Self::im_tulis(format!("{sn}.str"), "str", s).and_then(|a| {
                    let folder = std::path::Path::new(&a).parent().map(|f| f.to_path_buf()).unwrap_or_default();
                    let tulis = |n: String, isi: String| std::fs::write(folder.join(&n), isi).map_err(|e| format!("Gagal menulis {n}: {e}"));
                    tulis(format!("{sn}.dtm"), d)?;
                    let mut j = 1;
                    for (sn, s, d) in semua {
                        tulis(format!("{sn}.str"), s)?;
                        tulis(format!("{sn}.dtm"), d)?;
                        j += 1;
                    }
                    Ok(if j == 1 { format!("{a} + .dtm") } else { format!("{} ({j} solid, .str + .dtm)", folder.display()) })
                })
            }
        };
        match r {
            Ok(p) => self.pesan = format!("Tersimpan: {p}"),
            Err(e) if !e.is_empty() => self.pesan = e,
            _ => {}
        }
    }

    // ------------------------------------------------------------------ tiap frame

    /// jendela Studio Implisit + bangun ulang otomatis terjadwal
    /// demo: flag dari kolom kode (pemetaan bawaan seperti tombol "Flag dari kolom"); hasil = jumlah domain
    pub(crate) fn im_demo_flag(&mut self, kol: &str, ganti: &[(&str, &str)]) -> usize {
        self.im.tab = TabIm::Flag;
        let kols = self.im_kolom_geo();
        let kk = if kols.iter().any(|c| c == kol) { kol.to_string() } else { kols.first().cloned().unwrap_or_default() };
        self.im.kol = kk.clone();
        let kode = self.im_dgn(|cx| cx.kode_di(&kk)).unwrap_or_default();
        let re = regex::Regex::new(r"(?i)^(none|nil|kosong|waste)$").unwrap();
        let peta: Vec<(String, String)> = kode
            .iter()
            .take(40)
            .map(|(k, _)| {
                let nm = match ganti.iter().find(|(a, _)| a == k) {
                    Some((_, b)) => b.to_string(),
                    None if k == "-" || re.is_match(k) => String::new(),
                    None => k.clone(),
                };
                (k.clone(), nm)
            })
            .collect();
        self.im_undo();
        let mut s = self.im.data.clone();
        if let Some((_, m)) = self.im_dgn(|cx| s.flag_kolom(cx, &kk, &peta)) {
            self.im.data = s;
            self.im.msg_flag = m;
            self.im_kotor();
        }
        self.im.data.doms.len()
    }

    /// demo: ikat domain cabang ke induk (nama; awalan sebelum "_" juga dicocokkan)
    pub(crate) fn im_demo_cabang(&mut self, pasangan: &[(String, String)]) {
        let cari = |d: &Implisit, nm: &str| d.doms.iter().find(|x| x.nm == nm).or_else(|| d.doms.iter().find(|x| x.nm == nm.split('_').next().unwrap_or(nm))).map(|x| x.id);
        for (k, p) in pasangan {
            if let (Some(a), Some(b)) = (cari(&self.im.data, k), cari(&self.im.data, p)) {
                if let Some(d) = self.im.data.dom_mut(a) {
                    d.par = Some(b);
                }
            }
        }
        self.im.tab = TabIm::Dom;
        self.im_kotor();
    }

    /// demo: tarik otomatis string HW / FW di penampang aktif
    pub(crate) fn im_demo_tarik(&mut self) {
        self.im.tab = TabIm::Str;
        let q = self.pn.q.clone();
        self.im_undo();
        let mut s = self.im.data.clone();
        if let Some(m) = self.im_dgn(|cx| s.tarik_otomatis(cx, &q, false)) {
            self.im.data = s;
            self.im.msg_str = m;
            self.im_kotor();
        }
    }

    /// demo: jadikan domain bernama `nm` aktif; bangun ulang otomatis dimatikan
    pub(crate) fn im_demo_akt(&mut self, nm: &str) -> Option<i64> {
        let id = self.im.data.doms.iter().find(|d| d.nm == nm).map(|d| d.id)?;
        self.im.data.act = Some(id);
        self.im.data.opt.auto = false;
        Some(id)
    }

    /// demo: bangun satu domain, hasil = volume (m³)
    pub(crate) fn im_demo_bangun(&mut self, id: i64) -> f64 {
        self.im_bangun(id, false);
        self.im_tampil_wi();
        self.im.res.get(&id).and_then(|r| r.st.as_ref()).map(|s| s.vol).unwrap_or(0.0)
    }

    /// demo: sembunyikan solid domain selama digit
    pub(crate) fn im_demo_sembunyi(&mut self, id: i64) {
        if let Some(i) = self.im_wf(ImTanda::Dom(id)) {
            self.on.insert(Kunci::Wireframe(i), false);
            self.kotor = true;
        }
    }

    /// demo: simpan poligon Y (koordinat penampang) di penampang aktif sebagai string tertutup
    pub(crate) fn im_demo_simpan_y(&mut self, pts: Vec<[f64; 2]>) {
        self.im.cur = pts;
        self.im_simpan_digit(true);
    }

    /// demo: volume total solid implisit (m³)
    pub(crate) fn im_demo_vol(&self) -> f64 {
        self.im.data.doms.iter().filter_map(|d| self.im.res.get(&d.id)).filter_map(|r| r.st.as_ref()).map(|s| s.vol).sum()
    }

    pub(crate) fn jendela_im(&mut self, ctx: &egui::Context) {
        // bangun ulang otomatis 400 ms sesudah perubahan terakhir (`kotor` → setTimeout)
        let kini = ctx.input(|i| i.time);
        if let Some(t) = self.im.jadwal {
            if t < 0.0 {
                self.im.jadwal = Some(kini + 0.4);
            } else if kini >= t {
                self.im.jadwal = None;
                if let Some(a) = self.im.data.act {
                    self.im_bangun_grup(a);
                }
            }
        }
        if self.im.jadwal.is_some() {
            ctx.request_repaint_after(std::time::Duration::from_millis(60));
        }
        self.sl_jadwal(ctx);
        if !self.im.buka || self.proj.is_none() {
            return;
        }
        let mut buka = true;
        let judul = if self.im.strata { "Studio Implisit — Stratified / Laterit" } else { "Studio Implisit — Vein (RBF)" };
        let jw = egui::Window::new("Studio Implisit").title_bar(false).open(&mut buka).resizable([false, true]).default_height(620.0).show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(judul).strong());
                ui.add_space(12.0);
                if ui.selectable_label(!self.im.strata, "Vein").on_hover_text("Vein: permukaan HW / FW (RBF) dari kontak bor & string kontrol").clicked() && self.im.strata {
                    self.im.strata = false;
                }
                if ui.selectable_label(self.im.strata, "Stratified / Laterit").on_hover_text("Endapan berlapis (laterit Ni / bauksit / stratiform): lapisan dari log, permukaan atap / lantai").clicked() && !self.im.strata {
                    if self.im.mode == Some(ModeIm::Digit) {
                        self.im_simpan_digit(false);
                    }
                    self.sl_buka();
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button("✕").on_hover_text("Tutup").clicked() {
                        self.im.buka = false;
                    }
                });
            });
            ui.separator();
            let h = (ui.available_height() - 28.0).clamp(200.0, 640.0);
            let strata = self.im.strata;
            ui.horizontal_top(|ui| {
                ui.allocate_ui_with_layout(egui::vec2(360.0, h), egui::Layout::top_down(egui::Align::Min), |ui| {
                    ui.set_width(360.0);
                    egui::ScrollArea::vertical().id_salt(("im-kiri", strata)).max_height(h).auto_shrink([false, false]).show(ui, |ui| if strata { self.sl_kiri(ui) } else { self.im_kiri(ui) });
                });
                ui.separator();
                ui.allocate_ui_with_layout(egui::vec2(350.0, h), egui::Layout::top_down(egui::Align::Min), |ui| {
                    ui.set_width(350.0);
                    egui::ScrollArea::vertical().id_salt(("im-kanan", strata)).max_height(h).auto_shrink([false, false]).show(ui, |ui| if strata { self.sl_kanan(ui) } else { self.im_kanan(ui) });
                });
            });
            if !strata {
                ui.separator();
                ui.small(self.im_perintah());
            }
        });
        self.im.r_win = jw.map(|r| r.response.rect);
        if !self.im.buka {
            buka = false;
        }
        if !buka {
            if self.im.mode == Some(ModeIm::Digit) {
                self.im_simpan_digit(false);
            }
            self.im.mode = None;
            self.im.buka = false;
        }
        self.jendela_intercept(ctx);
        if self.im.jadwal.is_some() {
            ctx.request_repaint();
        }
    }

    fn im_perintah(&self) -> String {
        let nm = self.im.data.act.and_then(|a| self.im.data.dom(a)).map(|d| d.nm.clone()).unwrap_or("-".into());
        let (a, b) = match self.im.mode {
            Some(ModeIm::Digit) => (format!("Digit {}", self.im.role), "klik titik (snap kontak & string) · klik titik awal = string tertutup · Enter simpan · Backspace hapus titik · Alt = tanpa snap · Esc batal".to_string()),
            Some(ModeIm::Flag) => (format!("Flag {nm}"), "klik interval · tarik = rentang · Shift + tarik = kotak · Ctrl+Z urungkan · Esc selesai".into()),
            Some(ModeIm::Hapus) => ("Hapus flag".into(), "klik interval · tarik = rentang · Shift + tarik = kotak · Esc selesai".into()),
            Some(ModeIm::Sunting) => ("Sunting string".into(), "tarik titik · klik bulatan tengah = sisip · Shift+klik = hapus · Esc selesai".into()),
            None => ("Siap".into(), format!("domain aktif {nm} · alat bekerja di tab Penampang")),
        };
        format!("Perintah: {a} — {b}")
    }

    pub(crate) fn im_mulai(&mut self, m: ModeIm) {
        if self.im.mode == Some(ModeIm::Digit) && m != ModeIm::Digit {
            self.im_simpan_digit(false);
        }
        self.im.mode = if self.im.mode == Some(m) { None } else { Some(m) };
        self.im.cur.clear();
        self.im.kotak = None;
        if self.im.mode.is_some() && !matches!(self.tab_vp, crate::TabVp::Penampang | crate::TabVp::Studio) {
            self.tab_vp = crate::TabVp::Penampang;
        }
    }

    fn im_simpan_digit(&mut self, tutup: bool) {
        let cur = std::mem::take(&mut self.im.cur);
        let q = self.pn.q.clone();
        let role = self.im.role.clone();
        let mut s = self.im.data.clone();
        if s.simpan_digit(&q, &cur, &role, tutup) {
            self.im_undo();
            self.im.data = s;
            self.im_kotor();
        }
    }

    // ------------------------------------------------------------------ panel kiri

    fn im_kiri(&mut self, ui: &mut egui::Ui) {
        let nf: usize = self.im.data.flags.values().map(|l| l.len()).sum();
        let ac = [(TabIm::Dom, "Domain", self.im.data.doms.len()), (TabIm::Flag, "Flag", nf), (TabIm::Str, "String", self.im.data.str.len()), (TabIm::Wf, "Wireframe", self.im_wf_luar().len())];
        for (t, l, n) in ac {
            let on = self.im.tab == t;
            let r = ui.add(egui::Button::new(egui::RichText::new(format!("{} {l}  ({n})", if on { "▾" } else { "▸" })).strong()).fill(if on { crate::tema::aksen_muda() } else { Color32::TRANSPARENT }).min_size(egui::vec2(ui.available_width(), 24.0)));
            if r.clicked() {
                self.im.tab = t;
            }
            if on {
                ui.indent(l, |ui| match t {
                    TabIm::Dom => self.im_tab_dom(ui),
                    TabIm::Flag => self.im_tab_flag(ui),
                    TabIm::Str => self.im_tab_str(ui),
                    TabIm::Wf => self.im_tab_wf(ui),
                });
            }
        }
    }

    fn im_tab_dom(&mut self, ui: &mut egui::Ui) {
        let el = self.im_el();
        let dt = self.im.data.clone();
        let roots: Vec<Dom> = dt.doms.iter().filter(|d| d.par.is_none() && d.env.is_none()).cloned().collect();
        let mut urut: Vec<Dom> = Vec::new();
        for r in &roots {
            urut.push(r.clone());
            urut.extend(dt.doms.iter().filter(|k| k.par == Some(r.id) && k.env.is_none()).cloned());
            urut.extend(dt.doms.iter().filter(|x| x.env == Some(r.id)).cloned());
        }
        for d in &dt.doms {
            if !urut.iter().any(|x| x.id == d.id) {
                urut.push(d.clone());
            }
        }
        if urut.is_empty() {
            ui.weak("Belum ada domain.");
        }
        let stat: HashMap<i64, (usize, usize, f64, Option<f64>)> = self.im_dgn(|cx| urut.iter().map(|d| (d.id, dt.stat_dom(cx, d, &el))).collect()).unwrap_or_default();
        let mut hapus = None;
        let mut ubah: Option<Box<dyn FnOnce(&mut Implisit)>> = None;
        let mut env_baru = None;
        for d in &urut {
            let akt = dt.act == Some(d.id);
            let kid = dt.is_kid(d);
            let fr = egui::Frame::new().inner_margin(4.0).corner_radius(5.0).stroke(Stroke::new(1.0, if akt { c32(&d.col) } else { crate::tema::garis() })).fill(if akt { crate::tema::aksen_muda() } else { crate::tema::kertas() });
            ui.horizontal(|ui| {
                if kid || d.env.is_some() {
                    ui.add_space(14.0);
                }
                fr.show(ui, |ui| {
                    ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        if ui.radio(akt, "").on_hover_text("Domain aktif").clicked() {
                            let id = d.id;
                            ubah = Some(Box::new(move |m| m.act = Some(id)));
                        }
                        let mut col = c32(&d.col);
                        if ui.color_edit_button_srgba(&mut col).changed() {
                            let (id, h) = (d.id, hex(col));
                            ubah = Some(Box::new(move |m| m.dom_mut(id).unwrap().col = h));
                        }
                        let mut nm = d.nm.clone();
                        if ui.add(egui::TextEdit::singleline(&mut nm).desired_width(120.0)).lost_focus() && nm != d.nm && !nm.trim().is_empty() {
                            let id = d.id;
                            ubah = Some(Box::new(move |m| m.dom_mut(id).unwrap().nm = nm.trim().to_string()));
                        }
                        let mut v = d.vis;
                        if ui.checkbox(&mut v, "").on_hover_text("Tampilkan").changed() {
                            let id = d.id;
                            ubah = Some(Box::new(move |m| m.dom_mut(id).unwrap().vis = v));
                        }
                        if ui.small_button("×").on_hover_text("Hapus domain").clicked() {
                            hapus = Some(d.id);
                        }
                    });
                    if dt.is_env(d) {
                        ui.small(format!("selubung dari {}", dt.dom(d.env.unwrap()).map(|x| x.nm.as_str()).unwrap_or("")));
                    } else {
                        ui.horizontal(|ui| {
                            ui.small("cabang dari");
                            let cur = d.par.and_then(|p| dt.dom(p)).map(|x| x.nm.clone()).unwrap_or("—".into());
                            egui::ComboBox::from_id_salt(("im-par", d.id)).selected_text(cur).width(110.0).show_ui(ui, |ui| {
                                if ui.selectable_label(d.par.is_none(), "—").clicked() {
                                    let id = d.id;
                                    ubah = Some(Box::new(move |m| m.dom_mut(id).unwrap().par = None));
                                }
                                for r in roots.iter().filter(|r| r.id != d.id) {
                                    if ui.selectable_label(d.par == Some(r.id), &r.nm).clicked() {
                                        let (id, p) = (d.id, r.id);
                                        ubah = Some(Box::new(move |m| m.dom_mut(id).unwrap().par = Some(p)));
                                    }
                                }
                            });
                            if d.par.is_none() && ui.small_button("+ Selubung").on_hover_text("Buat selubung (halo) ber-COG lebih kecil di sekitar vein ini").clicked() {
                                env_baru = Some(d.id);
                            }
                        });
                    }
                    let s = stat.get(&d.id).cloned().unwrap_or((0, 0, 0.0, None));
                    ui.small(format!(
                        "{} lubang · {} run · {} m{}{}",
                        s.0,
                        s.1,
                        fmt_id(s.2, 1),
                        s.3.map(|m| format!(" · {} {el}", fmt_id(m, 2))).unwrap_or_default(),
                        if d.eksak.is_some() { " · eksak" } else { "" }
                    ));
                    });
                });
            });
        }
        ui.horizontal(|ui| {
            ui.add(egui::TextEdit::singleline(&mut self.im.nm_baru).hint_text("Nama domain baru (mis. QV_Utama)").desired_width(170.0));
            if ui.button("+ Domain").clicked() {
                self.im_undo();
                let n = self.im.nm_baru.trim().to_string();
                self.im.data.dom_baru(if n.is_empty() { None } else { Some(n) });
                self.im.nm_baru.clear();
                self.im_kotor();
            }
        });
        if !self.im.msg_dom.is_empty() {
            ui.small(&self.im.msg_dom);
        }
        if let Some(f) = ubah {
            self.im_undo();
            f(&mut self.im.data);
            self.im_kotor();
            self.im_tampil_wi();
        }
        if let Some(id) = hapus {
            let nm = self.im.data.dom(id).map(|d| d.nm.clone()).unwrap_or_default();
            if rfd::MessageDialog::new().set_title("Hapus domain").set_description(format!("Hapus domain {nm} beserta flag dan stringnya?")).set_buttons(rfd::MessageButtons::YesNo).show() == rfd::MessageDialogResult::Yes {
                self.im_hapus_dom(id);
            }
        }
        if let Some(v) = env_baru {
            self.im_undo();
            match self.im.data.selubung_baru(v) {
                Ok(_) => {
                    self.im.tab = TabIm::Flag;
                    self.im_kotor();
                }
                Err(e) => {
                    self.im.undo.pop();
                    self.pesan = e;
                }
            }
        }
    }

    fn im_tab_flag(&mut self, ui: &mut egui::Ui) {
        let dt = self.im.data.clone();
        let d = dt.act.and_then(|a| dt.dom(a)).cloned();
        let md = self.im.mode;
        let col = d.as_ref().map(|d| c32(&d.col)).unwrap_or(Color32::GRAY);
        let nm = d.as_ref().map(|d| d.nm.clone()).unwrap_or("-".into());
        match md {
            Some(ModeIm::Flag) => ui.colored_label(col, egui::RichText::new(format!("● Flag: {nm}")).strong()),
            Some(ModeIm::Hapus) => ui.colored_label(Color32::from_rgb(0xc6, 0x28, 0x28), egui::RichText::new("● Hapus flag").strong()),
            _ => ui.horizontal(|ui| {
                ui.label("Domain aktif:");
                ui.colored_label(col, egui::RichText::new(&nm).strong());
            }).response,
        };
        if matches!(md, Some(ModeIm::Flag | ModeIm::Hapus)) {
            ui.small("Klik interval · tarik sepanjang lubang = rentang · Shift + tarik = kotak · Ctrl+Z · Esc");
        }
        ui.horizontal(|ui| {
            if ui.selectable_label(md == Some(ModeIm::Flag), "✎ Flag").clicked() {
                self.im_mulai(ModeIm::Flag);
            }
            if ui.selectable_label(md == Some(ModeIm::Hapus), "⌫ Hapus").clicked() {
                self.im_mulai(ModeIm::Hapus);
            }
            if ui.button("Selesai").clicked() {
                self.im.mode = None;
            }
        });
        ui.horizontal(|ui| {
            if ui.add_enabled(!self.im.undo.is_empty(), egui::Button::new(format!("↶ Urungkan ({})", self.im.undo.len()))).clicked() {
                self.im_urung();
            }
            ui.checkbox(&mut self.im.data.opt.show_c, "Titik kontak HW / FW");
        });
        // flag dari kolom kode
        let kol = self.im_kolom_geo();
        if !kol.contains(&self.im.kol) {
            let re = regex::Regex::new(r"(?i)vein|urat|domain|zona|ore").unwrap();
            self.im.kol = kol.iter().find(|c| re.is_match(c)).or(kol.first()).cloned().unwrap_or_default();
        }
        egui::CollapsingHeader::new("Flag dari kolom kode").id_salt("im-kk").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label("Kolom");
                egui::ComboBox::from_id_salt("im-kol").selected_text(&self.im.kol).show_ui(ui, |ui| {
                    for c in &kol {
                        ui.selectable_value(&mut self.im.kol, c.clone(), c);
                    }
                });
            });
            let kk = self.im.kol.clone();
            let kode = self.im_dgn(|cx| cx.kode_di(&kk)).unwrap_or_default();
            let re = regex::Regex::new(r"(?i)^(none|nil|kosong|waste)$").unwrap();
            egui::Grid::new("im-kode").striped(true).show(ui, |ui| {
                ui.strong("Kode");
                ui.strong("n");
                ui.strong("→ domain");
                ui.end_row();
                for (k, n) in kode.iter().take(40) {
                    ui.label(k);
                    ui.label(n.to_string());
                    let e = self.im.peta.entry((kk.clone(), k.clone())).or_insert_with(|| if k == "-" || re.is_match(k) { String::new() } else { k.clone() });
                    ui.add(egui::TextEdit::singleline(e).hint_text("lewati").desired_width(110.0));
                    ui.end_row();
                }
            });
            if ui.button("Flag dari kolom").on_hover_text("Satu kode → satu domain; nama domain sama = beberapa kode ke satu domain; kosong = lewati").clicked() {
                let peta: Vec<(String, String)> = kode.iter().take(40).map(|(k, _)| (k.clone(), self.im.peta.get(&(kk.clone(), k.clone())).cloned().unwrap_or_default().trim().to_string())).collect();
                self.im_undo();
                let mut s = self.im.data.clone();
                if let Some((_, m)) = self.im_dgn(|cx| s.flag_kolom(cx, &kk, &peta)) {
                    self.im.data = s;
                    self.im.msg_flag = m;
                    self.im_kotor();
                }
            }
        });
        if let Some(d) = d.as_ref().filter(|d| dt.is_env(d)) {
            ui.strong(format!("Usulan halo (selubung {})", d.nm));
            let o = im::env_o(d);
            let mut ubah: Vec<(String, serde_json::Value)> = Vec::new();
            egui::Grid::new("im-env").num_columns(2).show(ui, |ui| {
                for (k, l) in ENV_SET {
                    ui.label(l);
                    let v = match k {
                        "cut" => o.cut,
                        "dil" => o.dil,
                        "minL" => o.min_l,
                        _ => o.ext,
                    };
                    let mut x = v;
                    if ui.add(egui::DragValue::new(&mut x).speed(0.05)).changed() {
                        ubah.push((k.into(), serde_json::json!(x)));
                    }
                    ui.end_row();
                }
            });
            let (mut iso, mut br) = (o.iso, o.bridge);
            if ui.checkbox(&mut iso, "Ikutkan bor tanpa vein").changed() {
                ubah.push(("iso".into(), serde_json::json!(iso)));
            }
            if ui.checkbox(&mut br, "Satukan cabang").on_hover_text("Satu bentang dari kontak teratas s/d terbawah (induk + cabang + halo)").changed() {
                ubah.push(("bridge".into(), serde_json::json!(br)));
            }
            if !ubah.is_empty() {
                let e = self.im.data.dom_mut(d.id).unwrap();
                for (k, v) in ubah {
                    e.env_o.insert(k, v);
                }
                self.kotor = true;
            }
            if ui.button("Usulkan halo").clicked() {
                let el = self.im_el();
                self.im_undo();
                let mut s = self.im.data.clone();
                if let Some(m) = self.im_dgn(|cx| s.usul_halo(cx, d.id, &el)) {
                    self.im.data = s;
                    self.im.msg_flag = m;
                    self.im_kotor();
                }
            }
        } else {
            egui::CollapsingHeader::new("Usulan otomatis dari kadar").id_salt("im-ua").default_open(true).show(ui, |ui| {
                let els = self.im_kolom_as();
                self.im_el();
                let o = &mut self.im.data.opt;
                egui::Grid::new("im-ua-g").num_columns(2).show(ui, |ui| {
                    ui.label("Unsur");
                    egui::ComboBox::from_id_salt("im-el").selected_text(&o.el).show_ui(ui, |ui| {
                        for e in &els {
                            ui.selectable_value(&mut o.el, e.clone(), e);
                        }
                    });
                    ui.end_row();
                    ui.label("Cut-off ≥");
                    ui.add(egui::DragValue::new(&mut o.cut).speed(0.05));
                    ui.end_row();
                    ui.label("Panjang min (m)");
                    ui.add(egui::DragValue::new(&mut o.min_l).speed(0.1));
                    ui.end_row();
                    ui.label("Dilusi maks (m)").on_hover_text("Sela di bawah cut-off yang boleh ikut bila kadar gabungan tetap ≥ cut-off");
                    ui.add(egui::DragValue::new(&mut o.dil).speed(0.1));
                    ui.end_row();
                    ui.label("Lingkup");
                    egui::ComboBox::from_id_salt("im-sc").selected_text(if o.scope == "slab" { "Lubang di slab" } else { "Semua lubang" }).show_ui(ui, |ui| {
                        ui.selectable_value(&mut o.scope, "slab".to_string(), "Lubang di slab");
                        ui.selectable_value(&mut o.scope, "all".to_string(), "Semua lubang");
                    });
                    ui.end_row();
                });
                ui.checkbox(&mut o.keep, "Jangan timpa flag lain");
                if ui.button("Usulkan ke domain aktif").clicked() {
                    let el = o.el.clone();
                    let slab: Option<HashSet<String>> = if o.scope == "slab" { Some(self.kumpulan().map(|g| g.slab.iter().cloned().collect()).unwrap_or_default()) } else { None };
                    self.im_undo();
                    let mut s = self.im.data.clone();
                    match self.im_dgn(|cx| s.usul_kadar(cx, &el, slab.as_ref())) {
                        Some(Ok(m)) => {
                            self.im.data = s;
                            self.im.msg_flag = m;
                            self.im_kotor();
                        }
                        Some(Err(e)) => {
                            self.im.undo.pop();
                            self.im.msg_flag = e;
                        }
                        None => {}
                    }
                }
            });
        }
        ui.horizontal(|ui| {
            if ui.button("⇩ Ekspor flag CSV").clicked() {
                match self.im.data.flag_csv() {
                    None => self.pesan = "Belum ada flag.".into(),
                    Some(t) => match Self::im_tulis("flag_domain_implisit.csv".into(), "csv", t) {
                        Ok(p) => self.pesan = format!("Tersimpan: {p}"),
                        Err(e) if !e.is_empty() => self.pesan = e,
                        _ => {}
                    },
                }
            }
            if ui.button("⇧ Impor CSV").clicked() {
                if let Some(f) = rfd::FileDialog::new().add_filter("CSV", &["csv", "txt"]).pick_file() {
                    match std::fs::read(&f).map(|b| String::from_utf8_lossy(&b).to_string()) {
                        Ok(t) => match Implisit::baca_flag_csv(&t) {
                            Ok(rows) => {
                                self.im_undo();
                                self.im.msg_flag = self.im.data.impor_flag(&rows);
                                self.im_kotor();
                            }
                            Err(e) => self.pesan = e,
                        },
                        Err(e) => self.pesan = e.to_string(),
                    }
                }
            }
        });
        if ui.button("▦ Tabel intercept").clicked() {
            self.im.it_buka = true;
        }
        if !self.im.msg_flag.is_empty() {
            ui.small(&self.im.msg_flag);
        }
    }

    fn im_tab_str(&mut self, ui: &mut egui::Ui) {
        let dt = self.im.data.clone();
        let d = dt.act.and_then(|a| dt.dom(a)).cloned();
        let col = d.as_ref().map(|d| c32(&d.col)).unwrap_or(Color32::GRAY);
        match self.im.mode {
            Some(ModeIm::Digit) => {
                ui.colored_label(col, egui::RichText::new(format!("● Digit {} · {} · {} titik", self.im.role, d.as_ref().map(|d| d.nm.as_str()).unwrap_or(""), self.im.cur.len())).strong());
                ui.small("Klik = titik (snap kontak & string) · Enter simpan · Backspace hapus titik · Alt = tanpa snap · Esc batal");
            }
            Some(ModeIm::Sunting) => {
                ui.strong("● Sunting string");
                ui.small("Tarik titik · klik bulatan tengah = sisip · Shift+klik titik = hapus · Esc selesai");
            }
            _ => {
                ui.small(format!("Penampang: {}", self.pn_label()));
            }
        }
        ui.horizontal(|ui| {
            egui::ComboBox::from_id_salt("im-role").selected_text(&self.im.role).width(50.0).show_ui(ui, |ui| {
                ui.selectable_value(&mut self.im.role, "HW".to_string(), "HW");
                ui.selectable_value(&mut self.im.role, "FW".to_string(), "FW");
            });
            if ui.selectable_label(self.im.mode == Some(ModeIm::Digit), "✎ Digit").clicked() {
                self.im_mulai(ModeIm::Digit);
            }
            if ui.button(if self.im.mode == Some(ModeIm::Digit) { "Simpan" } else { "Selesai" }).clicked() {
                if self.im.mode == Some(ModeIm::Digit) {
                    self.im_simpan_digit(false);
                }
                self.im.mode = None;
                self.im.edit = None;
            }
        });
        ui.checkbox(&mut self.im.data.opt.live, "Sunting string langsung di layar");
        ui.horizontal(|ui| {
            for (semua, l, tip) in [(false, "➤ Tarik otomatis", "Hubungkan kontak HW dan FW domain aktif di penampang ini"), (true, "➤➤ Semua", "Semua penampang sejajar, jarak = langkah")] {
                if ui.button(l).on_hover_text(tip).clicked() {
                    let q = self.pn.q.clone();
                    self.im_undo();
                    let mut s = self.im.data.clone();
                    if let Some(m) = self.im_dgn(|cx| s.tarik_otomatis(cx, &q, semua)) {
                        self.im.data = s;
                        self.im.msg_str = m;
                        self.im_kotor();
                    }
                }
            }
        });
        if !self.im.msg_str.is_empty() {
            ui.small(&self.im.msg_str);
        }
        let mut rows: Vec<usize> = (0..dt.str.len()).collect();
        rows.sort_by(|a, b| dt.str[*a].dom.cmp(&dt.str[*b].dom).then(dt.str[*a].name.cmp(&dt.str[*b].name)));
        if rows.is_empty() {
            ui.weak("Belum ada string kontrol.");
        }
        let mut aksi: Option<(usize, u8, bool)> = None;
        egui::Grid::new("im-str").striped(true).show(ui, |ui| {
            for i in rows {
                let s = &dt.str[i];
                let dc = dt.dom(s.dom).map(|d| c32(&d.col)).unwrap_or(Color32::GRAY);
                let mut v = s.vis;
                if ui.checkbox(&mut v, "").changed() {
                    aksi = Some((i, 0, v));
                }
                ui.horizontal(|ui| {
                    ui.colored_label(dc, egui::RichText::new(&s.name).strong());
                    if s.auto {
                        ui.small("auto");
                    }
                    if s.src.is_some() {
                        ui.small("impor");
                    }
                });
                ui.label(s.pts.len().to_string());
                let bl = match &s.pl {
                    Some(Bidang::H { rl }) => format!("RL {}", fmt_id(*rl, 1)),
                    Some(Bidang::V { az, off, .. }) => format!("az{}@{}", fmt_id(*az, 0), fmt_id(*off, 1)),
                    None => "-".into(),
                };
                if ui.link(bl).on_hover_text("Buka penampang string ini").clicked() {
                    aksi = Some((i, 1, false));
                }
                ui.horizontal(|ui| {
                    if ui.small_button("✎").on_hover_text("Sunting").clicked() {
                        aksi = Some((i, 2, false));
                    }
                    if ui.small_button("×").on_hover_text("Hapus").clicked() {
                        aksi = Some((i, 3, false));
                    }
                });
                ui.end_row();
            }
        });
        if let Some((i, k, v)) = aksi {
            match k {
                0 => {
                    self.im.data.str[i].vis = v;
                    self.im_kotor();
                }
                1 | 2 => {
                    if let Some(pl) = &dt.str[i].pl {
                        let st = self.pn.q.st;
                        self.pn.q = pl.ke_sayatan(&self.pn.q);
                        self.pn.q.st = st;
                        self.pn.v = None;
                    }
                    if !matches!(self.tab_vp, crate::TabVp::Penampang | crate::TabVp::Studio) {
                        self.tab_vp = crate::TabVp::Penampang;
                    }
                    if k == 2 {
                        self.im.mode = Some(ModeIm::Sunting);
                        self.im.edit = Some(i);
                    }
                }
                _ => {
                    self.im_undo();
                    self.im.data.str.remove(i);
                    self.im.edit = None;
                    self.im_kotor();
                }
            }
        }
        ui.horizontal(|ui| {
            for (dxf, l) in [(false, "⇩ Ekspor STR"), (true, "⇩ Ekspor DXF")] {
                if ui.button(l).clicked() {
                    let l2: Vec<&StrK> = self.im.data.str.iter().filter(|s| s.vis && s.pts.len() > 1).collect();
                    if l2.is_empty() {
                        self.pesan = "Belum ada string kontrol.".into();
                    } else {
                        let t = im::str_ekspor(&l2, dxf);
                        let r = if dxf { Self::im_tulis("string_hw_fw.dxf".into(), "dxf", t) } else { Self::im_tulis("string_hw_fw.str".into(), "str", t) };
                        match r {
                            Ok(p) => self.pesan = format!("Tersimpan: {p}"),
                            Err(e) if !e.is_empty() => self.pesan = e,
                            _ => {}
                        }
                    }
                }
            }
        });
    }

    fn pn_label(&self) -> String {
        let q = &self.pn.q;
        match q.m {
            Mode::Level => format!("Level RL {}", fmt_id(q.rl, 1)),
            Mode::Vertikal => format!("Vertikal az {}° · geser {}", fmt_id(q.azd, 0), fmt_id(q.off, 1)),
        }
    }

    fn im_tab_wf(&mut self, ui: &mut egui::Ui) {
        let l = self.im_wf_luar();
        if !l.contains(&self.im.wf) {
            self.im.wf = l.first().cloned().unwrap_or_default();
        }
        ui.strong("Wireframe luar (Leapfrog / Surpac)");
        if l.is_empty() {
            ui.weak("Impor wireframe dulu (Wireframe → impor .msh / .dtm / .obj / .dxf).");
        } else {
            let dt = self.im.data.clone();
            egui::Grid::new("im-wf").num_columns(2).show(ui, |ui| {
                ui.label("Wireframe");
                egui::ComboBox::from_id_salt("im-wfs").selected_text(&self.im.wf).show_ui(ui, |ui| {
                    for w in &l {
                        ui.selectable_value(&mut self.im.wf, w.clone(), w);
                    }
                });
                ui.end_row();
                ui.label("Ke domain");
                let cur = self.im.wf_dom.and_then(|i| dt.dom(i)).map(|d| d.nm.clone()).unwrap_or("(domain baru)".into());
                egui::ComboBox::from_id_salt("im-wfd").selected_text(cur).show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.im.wf_dom, None, "(domain baru)");
                    for d in dt.doms.iter().filter(|d| d.env.is_none()) {
                        ui.selectable_value(&mut self.im.wf_dom, Some(d.id), &d.nm);
                    }
                });
                ui.end_row();
            });
            ui.checkbox(&mut self.im.wf_keep, "Jangan timpa flag lain");
            ui.horizontal(|ui| {
                if ui.button("⇨ Serap → domain").on_hover_text("Mode B: flag interval di dalam wireframe + irisan per penampang menjadi string HW / FW → solid RBF yang bisa disunting").clicked() {
                    let nm = self.im.wf.clone();
                    let w = self.proj.as_ref().and_then(|p| p.wireframe.iter().find(|w| !w.dihapus && w.nm == nm && w.im.is_none()).map(|w| (w.v.clone(), w.t.clone())));
                    if let Some((v, t)) = w {
                        let (tg, keep, st) = (self.im.wf_dom, self.im.wf_keep, self.pn.q.st.max(0.0));
                        let st = if st > 0.0 { st } else { 10.0 };
                        self.im_undo();
                        let mut s = self.im.data.clone();
                        if let Some(m) = self.im_dgn(|cx| s.serap(cx, &nm, &v, &t, tg, keep, st)) {
                            self.im.data = s;
                            self.im.msg_wf = m;
                            self.im_kotor();
                        }
                    }
                }
                if ui.button("▣ Eksak").on_hover_text("Mode A: wireframe dipakai apa adanya sebagai solid domain (audit / pembanding); tidak berubah saat ada bor baru").clicked() {
                    self.im_undo();
                    let nm = self.im.wf.clone();
                    let id = self.im.data.eksak(&nm, self.im.wf_dom);
                    self.im_bangun(id, false);
                    let v = self.im.res.get(&id).and_then(|r| r.st.as_ref()).map(|s| s.vol).unwrap_or(0.0);
                    self.im.msg_wf = format!("Domain {} memakai wireframe \"{nm}\" apa adanya ({} m³).", self.im.data.dom(id).map(|d| d.nm.clone()).unwrap_or_default(), fmt_id(v, 0));
                    self.kotor = true;
                }
            });
        }
        if !self.im.msg_wf.is_empty() {
            ui.small(&self.im.msg_wf);
        }
        let ek: Vec<Dom> = self.im.data.doms.iter().filter(|d| d.eksak.is_some()).cloned().collect();
        if !ek.is_empty() {
            ui.strong("Domain eksak");
            for d in ek {
                ui.horizontal(|ui| {
                    ui.colored_label(c32(&d.col), egui::RichText::new(&d.nm).strong());
                    ui.small(d.eksak.as_deref().unwrap_or(""));
                    if ui.small_button("Lepas").on_hover_text("Kembali ke RBF dari flag & string").clicked() {
                        self.im_undo();
                        self.im.data.dom_mut(d.id).unwrap().eksak = None;
                        self.im.res.remove(&d.id);
                        self.im_kotor();
                    }
                });
            }
        }
    }

    // ------------------------------------------------------------------ panel kanan (Bangun Vein)

    fn im_kanan(&mut self, ui: &mut egui::Ui) {
        let Some(d) = self.im.data.act.and_then(|a| self.im.data.dom(a)).cloned() else {
            ui.heading("Domain");
            ui.weak("Buat domain di tab Domain.");
            return;
        };
        ui.heading(format!("Bangun Vein — {}", d.nm));
        let p = d.param();
        let r = self.im.res.get(&d.id).cloned();
        ui.horizontal(|ui| {
            ui.colored_label(c32(&d.col), egui::RichText::new(format!("{}{}", d.nm, if d.eksak.is_some() { " (eksak)" } else { "" })).strong());
            if ui.button("▶ Bangun").clicked() {
                self.im_bangun_grup(d.id);
            }
        });
        let mut ubah: Vec<(&str, serde_json::Value)> = Vec::new();
        let num = |ui: &mut egui::Ui, k: &'static str, v: Option<f64>, hint: &str, ubah: &mut Vec<(&str, serde_json::Value)>| {
            let mut s = v.map(|x| oreworks::bor::js_angka(x).replace('.', ",")).unwrap_or_default();
            let r = ui.add(egui::TextEdit::singleline(&mut s).desired_width(70.0).hint_text(hint));
            if r.lost_focus() {
                let x = s.trim().replace(',', ".").parse::<f64>().ok().filter(|x| x.is_finite());
                if x != v {
                    ubah.push((k, x.map(|x| serde_json::json!(if k == "res" { x.max(0.5) } else { x })).unwrap_or(serde_json::Value::Null)));
                }
            }
        };
        if d.eksak.is_none() {
            let aoi_a = r.as_ref().and_then(|r| r.st.as_ref()).and_then(|s| s.aoi_a);
            egui::Grid::new("im-par").num_columns(4).show(ui, |ui| {
                ui.label("Radius strike (m)").on_hover_text("Model diperpanjang sejauh ini dari data terluar. Kosong = otomatis.");
                num(ui, "aoi", p.aoi, &format!("otomatis{}", aoi_a.map(|a| format!(" ({})", oreworks::bor::js_angka(a).replace('.', ","))).unwrap_or_default()), &mut ubah);
                ui.label("Pinch-out (m)").on_hover_text("Jarak penipisan ke nol searah dip");
                num(ui, "pinD", Some(p.pin_d), "", &mut ubah);
                ui.end_row();
                ui.label("Ujung atas");
                let mut top = p.top.clone();
                egui::ComboBox::from_id_salt("im-top").selected_text(if top == "pinch" { "Pinch-out" } else { "Topografi" }).show_ui(ui, |ui| {
                    ui.selectable_value(&mut top, "topo".to_string(), "Topografi");
                    ui.selectable_value(&mut top, "pinch".to_string(), "Pinch-out");
                });
                if top != p.top {
                    ubah.push(("top", serde_json::json!(top)));
                }
                ui.label("Tebal min (m)");
                num(ui, "minT", Some(p.min_t), "", &mut ubah);
                ui.end_row();
                if self.im.data.is_kid(&d) {
                    let mut j = p.join;
                    if ui.checkbox(&mut j, "Sambung ke induk").changed() {
                        ubah.push(("join", serde_json::json!(j)));
                    }
                    ui.label("");
                    ui.label("Jarak sambung (m)").on_hover_text("Kontak induk dalam jarak ini menjadi titik percabangan");
                    num(ui, "joinD", Some(p.join_d), "", &mut ubah);
                    ui.end_row();
                }
            });
            egui::CollapsingHeader::new("Lanjutan").id_salt("im-lanj").show(ui, |ui| {
                egui::Grid::new("im-par2").num_columns(4).show(ui, |ui| {
                    ui.label("Batas tebal (m)").on_hover_text("Kosong = 1,5 × tebal kontak terbesar");
                    num(ui, "tCap", p.t_cap, "", &mut ubah);
                    ui.label("Sumber titik");
                    let mut src = p.src.clone();
                    egui::ComboBox::from_id_salt("im-src").selected_text(match src.as_str() { "str" => "String", "con" => "Kontak", _ => "String + kontak" }).show_ui(ui, |ui| {
                        ui.selectable_value(&mut src, "both".to_string(), "String + kontak");
                        ui.selectable_value(&mut src, "str".to_string(), "String");
                        ui.selectable_value(&mut src, "con".to_string(), "Kontak");
                    });
                    if src != p.src {
                        ubah.push(("src", serde_json::json!(src)));
                    }
                    ui.end_row();
                    ui.label("Orientasi");
                    let au = r.as_ref().and_then(|r| r.st.as_ref()).filter(|s| s.dip.is_finite() && p.ori != "man").map(|s| (s.dip, s.ddir));
                    let mut ori = if p.ori == "man" { "man".to_string() } else { "auto".to_string() };
                    egui::ComboBox::from_id_salt("im-ori").selected_text(if ori == "man" { "Manual".to_string() } else { format!("Otomatis{}", au.map(|a| format!(" {:.0}°/{:.0}°", a.0, a.1)).unwrap_or_default()) }).show_ui(ui, |ui| {
                        ui.selectable_value(&mut ori, "auto".to_string(), "Otomatis");
                        ui.selectable_value(&mut ori, "man".to_string(), "Manual");
                    });
                    if ori != (if p.ori == "man" { "man" } else { "auto" }) {
                        ubah.push(("ori", serde_json::json!(ori)));
                        if ori == "man" {
                            if let Some(a) = au {
                                ubah.push(("dip", serde_json::json!((a.0 * 10.0).round() / 10.0)));
                                ubah.push(("ddir", serde_json::json!((a.1 * 10.0).round() / 10.0)));
                            }
                        }
                    }
                    if p.ori == "man" {
                        ui.label("Dip / dip dir (°)");
                        ui.horizontal(|ui| {
                            num(ui, "dip", Some(p.dip), "", &mut ubah);
                            num(ui, "ddir", Some(p.ddir), "", &mut ubah);
                        });
                    } else {
                        ui.label("Resolusi (m)");
                        num(ui, "res", Some(p.res), "", &mut ubah);
                    }
                    ui.end_row();
                    ui.label("Mayor (m)").on_hover_text("Sumbu panjang elipsoid RBF");
                    num(ui, "aS", Some(p.a_s), "", &mut ubah);
                    ui.label("Semi-mayor (m)");
                    num(ui, "aD", Some(p.a_d), "", &mut ubah);
                    ui.end_row();
                    ui.label("Pitch (°)").on_hover_text("Sudut sumbu mayor dari strike");
                    num(ui, "pitch", Some(p.pitch), "", &mut ubah);
                    ui.label("Kehalusan");
                    let mut sm = p.smo as i64;
                    let nm = ["Tepat di data", "Halus", "Sangat halus", "Maksimum"];
                    egui::ComboBox::from_id_salt("im-smo").selected_text(nm.get(sm as usize).copied().unwrap_or("Halus")).show_ui(ui, |ui| {
                        for (i, n) in nm.iter().enumerate() {
                            ui.selectable_value(&mut sm, i as i64, *n);
                        }
                    });
                    if sm != p.smo as i64 {
                        ubah.push(("smo", serde_json::json!(sm)));
                    }
                    ui.end_row();
                    if p.ori == "man" {
                        ui.label("Resolusi (m)");
                        num(ui, "res", Some(p.res), "", &mut ubah);
                    }
                    ui.label("Radius struktur (m)").on_hover_text("Titik struktur dalam radius ini ikut membentuk kemiringan");
                    num(ui, "strR", Some(p.str_r), "", &mut ubah);
                    ui.end_row();
                });
                for (k, v, l, t) in [("str", p.str_, "Pakai titik struktur", ""), ("adp", p.adp, "Resolusi adaptif", "Rapat di dekat data, jarang menjauh"), ("rob", p.rob, "Anti-spike", "Kontak bor menggantikan string di sekitarnya")] {
                    let mut x = v;
                    let r = ui.checkbox(&mut x, l);
                    let r = if t.is_empty() { r } else { r.on_hover_text(t) };
                    if r.changed() {
                        ubah.push((k, serde_json::json!(x)));
                    }
                }
                ui.horizontal(|ui| {
                    if ui.button("Bawaan").clicked() {
                        self.im.data.dom_mut(d.id).unwrap().p.clear();
                        self.im_kotor();
                    }
                    if ui.button("Pakai untuk semua").clicked() {
                        let pp = d.p.clone();
                        for x in self.im.data.doms.iter_mut().filter(|x| x.id != d.id && x.env.is_none()) {
                            x.p = pp.clone();
                        }
                        self.pesan = format!("Parameter {} dipakai untuk semua domain.", d.nm);
                        self.kotor = true;
                        if self.im.data.opt.auto {
                            self.im_bangun_semua();
                        }
                    }
                });
            });
        }
        if !ubah.is_empty() {
            let e = self.im.data.dom_mut(d.id).unwrap();
            for (k, v) in ubah {
                e.p.insert(k.to_string(), v);
            }
            self.im_kotor();
        }
        let sg = self.im.data.opt.sg;
        if let Some(r) = &r {
            if let Some(e) = &r.err {
                ui.colored_label(Color32::from_rgb(0xc6, 0x28, 0x28), e);
            } else if let Some(s) = &r.st {
                let mut war: Vec<String> = Vec::new();
                if s.nfl > 0 && s.nin < s.nfl {
                    war.push(format!("{} interval di luar solid", s.nfl - s.nin));
                }
                if s.far15 > 0.25 {
                    war.push(format!("data jarang ({:.0}% ekstrapolasi > 15 m)", s.far15 * 100.0));
                }
                if let Some(Ok((_, nb))) = &r.uni {
                    if *nb > 1 {
                        war.push(format!("union {nb} bagian"));
                    }
                }
                if s.nb_lj > 1 {
                    war.push(format!("lajur splay menjadi {} bagian terpisah", s.nb_lj));
                }
                let tip = format!(
                    "Dip {} · tebal rata-rata {} m (maks {})\nTitik: {} kontak{}{}{} · RMS {} m\nradius strike {} m · {} s",
                    if s.dip.is_finite() { format!("{:.0}° → {:.0}°", s.dip, s.ddir) } else { "-".into() },
                    fmt_id(s.tav, 2),
                    fmt_id(s.tmax, 2),
                    s.nc,
                    if s.ns > 0 { format!(" + {} string", s.ns) } else { String::new() },
                    if s.nj > 0 { format!(" + {} sambung", s.nj) } else { String::new() },
                    if s.nst > 0 { format!(" + {} struktur", s.nst) } else { String::new() },
                    fmt_id(s.rms, 2),
                    fmt_id(s.aoi, 1),
                    format!("{:.2}", r.ms / 1000.0).replace('.', ",")
                );
                ui.label(egui::RichText::new(format!("{} m³ · {} t{}", fmt_id(s.vol, 0), fmt_id(s.vol * sg, 0), if s.nfl > 0 { format!(" · {}/{} interval", s.nin, s.nfl) } else { String::new() })).strong()).on_hover_text(tip);
                if !war.is_empty() {
                    ui.colored_label(Color32::from_rgb(0xb2, 0x6a, 0x00), war.join(" · "));
                }
            }
        }
        ui.separator();
        ui.strong("Vein System");
        let mut tv = 0.0;
        egui::Grid::new("im-vs").striped(true).show(ui, |ui| {
            ui.strong("Domain");
            ui.strong("m³");
            ui.strong("t");
            ui.end_row();
            for x in &self.im.data.doms {
                let r2 = self.im.res.get(&x.id);
                let pre = if x.env.is_some() { "◌ " } else if self.im.data.is_kid(x) { "↳ " } else { "" };
                ui.colored_label(c32(&x.col), egui::RichText::new(format!("{pre}{}", x.nm)).strong());
                match r2 {
                    Some(r2) if r2.st.is_some() && r2.err.is_none() => {
                        let v = r2.st.as_ref().unwrap().vol;
                        tv += v;
                        ui.label(fmt_id(v, 0));
                        ui.label(fmt_id(v * sg, 0));
                    }
                    Some(r2) if r2.err.is_some() => {
                        ui.colored_label(Color32::from_rgb(0xc6, 0x28, 0x28), "gagal");
                        ui.label("");
                    }
                    _ => {
                        ui.label("–");
                        ui.label("");
                    }
                }
                ui.end_row();
            }
            ui.strong("Jumlah");
            ui.strong(fmt_id(tv, 0));
            ui.strong(fmt_id(tv * sg, 0));
            ui.end_row();
        });
        ui.horizontal(|ui| {
            if ui.checkbox(&mut self.im.data.opt.uni, "Union induk + cabang").on_hover_text("Induk + cabang digabung (boolean union) menjadi satu kulit").changed() {
                self.kotor = true;
                for r in self.im.data.doms.iter().filter(|y| y.par.is_none() && y.env.is_none()).map(|y| y.id).collect::<Vec<_>>() {
                    self.im_union_induk(r);
                }
            }
            ui.label("SG");
            if ui.add(egui::DragValue::new(&mut self.im.data.opt.sg).speed(0.01).range(0.1..=10.0)).on_hover_text("Densitas (t/m³) untuk tonase").changed() {
                self.kotor = true;
            }
        });
        ui.horizontal(|ui| {
            if ui.button("∪ Union semua").on_hover_text("Satukan semua domain menjadi satu solid").clicked() {
                self.im_union_semua();
            }
            if ui.button("Bangun semua").clicked() {
                self.im_bangun_semua();
            }
            ui.menu_button("⇩ Ekspor…", |ui| {
                let l1 = |s: &Self| -> Vec<(String, Vec<f64>, Vec<u32>)> { s.im.res.get(&d.id).filter(|r| !r.v.is_empty()).map(|r| vec![(d.nm.clone(), r.v.clone(), r.t.clone())]).unwrap_or_default() };
                let la = |s: &Self| -> Vec<(String, Vec<f64>, Vec<u32>)> { s.im.data.doms.iter().filter_map(|x| s.im.res.get(&x.id).filter(|r| !r.v.is_empty()).map(|r| (x.nm.clone(), r.v.clone(), r.t.clone()))).collect() };
                for (k, l) in [("d:obj", "Domain aktif · OBJ"), ("d:dxf", "Domain aktif · DXF"), ("d:str", "Domain aktif · STR + DTM"), ("a:obj", "Semua · OBJ"), ("a:dxf", "Semua · DXF")] {
                    if ui.button(l).clicked() {
                        ui.close();
                        let (w, f) = k.split_once(':').unwrap();
                        if w == "d" {
                            let l = l1(self);
                            if l.is_empty() {
                                self.pesan = "Bangun solid dulu.".into();
                            } else {
                                self.im_ekspor(l, f, &format!("{}_implisit", d.nm));
                            }
                        } else {
                            let l = la(self);
                            self.im_ekspor(l, f, "Vein_System_implisit");
                        }
                    }
                }
            });
        });
        if !self.im.msg_vs.is_empty() {
            ui.small(&self.im.msg_vs);
        }
        ui.checkbox(&mut self.im.data.opt.auto, "Bangun ulang otomatis").on_hover_text("Bangun ulang otomatis saat flag / string / parameter berubah");
    }

    // ------------------------------------------------------------------ penampang

    fn im_kontak_akt(&mut self) -> Vec<Kontak> {
        let Some(a) = self.im.data.act else { return Vec::new() };
        if let Some((v, d, k)) = &self.im.kc {
            if *v == self.im.data.ver && *d == a {
                return k.clone();
            }
        }
        let dt = self.im.data.clone();
        let k = dt.dom(a).and_then(|d| self.im_dgn(|cx| dt.kontak(cx, d).0)).unwrap_or_default();
        self.im.kc = Some((self.im.data.ver, a, k.clone()));
        k
    }

    /// `kenaLubang`: (Hole_ID, kedalaman) di bawah kursor
    fn im_kena_lubang(g: &Kumpulan, pt: &dyn Fn([f64; 2]) -> Pos2, pos: Pos2) -> Option<(String, f64)> {
        let mut best = None;
        let mut bd = 64.0f32;
        for s in &g.log {
            let (a, b) = (pt(s.p0), pt(s.p1));
            let d = b - a;
            let l2 = d.length_sq().max(1e-6);
            let t = (((pos - a).dot(d)) / l2).clamp(0.0, 1.0);
            let e = (a + d * t - pos).length_sq();
            if e < bd {
                bd = e;
                best = Some((g.id_lubang[s.lubang].clone(), s.d0 + (s.d1 - s.d0) * t as f64));
            }
        }
        best
    }

    fn im_snap(&mut self, q: &Sayatan, g: &Kumpulan, pt: &dyn Fn([f64; 2]) -> Pos2, pos: Pos2) -> Option<(Pos2, [f64; 2])> {
        let mut best = None;
        let mut bd = 100.0f32;
        let mut cek = |p2: [f64; 2]| {
            let s = pt(p2);
            let e = (s - pos).length_sq();
            if e < bd {
                bd = e;
                best = Some((s, p2));
            }
        };
        let sl: HashSet<&String> = g.slab.iter().collect();
        let fw = self.im.role == "FW";
        for c in self.im_kontak_akt() {
            if !sl.contains(&c.id) {
                continue;
            }
            let p = if fw { c.fw } else { c.hw };
            cek(q.proj(p[0], p[1], p[2]));
        }
        for s in &self.im.data.str {
            if s.vis && s.pl.as_ref().is_some_and(|pl| pl.sama(q)) {
                for p in &s.pts {
                    cek(q.proj(p[0], p[1], p[2]));
                }
            }
        }
        best
    }

    /// `kenaString`: (indeks string, indeks titik, tengah?)
    fn im_kena_string(&self, q: &Sayatan, pt: &dyn Fn([f64; 2]) -> Pos2, pos: Pos2) -> Option<(usize, usize, bool)> {
        let mut best = None;
        let mut bd = 64.0f32;
        for (si, s) in self.im.data.str.iter().enumerate() {
            if !s.vis || !s.pl.as_ref().is_some_and(|pl| pl.sama(q)) {
                continue;
            }
            let p: Vec<Pos2> = s.pts.iter().map(|x| pt(q.proj(x[0], x[1], x[2]))).collect();
            for (i, a) in p.iter().enumerate() {
                let e = (*a - pos).length_sq();
                if e < bd {
                    bd = e;
                    best = Some((si, i, false));
                }
            }
            for i in 1..p.len() {
                let m = Pos2::new((p[i - 1].x + p[i].x) / 2.0, (p[i - 1].y + p[i].y) / 2.0);
                let e = (m - pos).length_sq();
                if e < bd.min(36.0) {
                    bd = e;
                    best = Some((si, i, true));
                }
            }
        }
        best
    }

    /// alat Studio Implisit di penampang; `true` = input dipakai
    pub(crate) fn im_interaksi(&mut self, ui: &egui::Ui, resp: &egui::Response, q: &Sayatan, g: &Kumpulan, pt: &dyn Fn([f64; 2]) -> Pos2, inv: &dyn Fn(Pos2) -> [f64; 2]) -> bool {
        let md = self.im.mode;
        let live = self.im.data.opt.live && md.is_none() && !self.im.data.str.is_empty() && self.ms.drw.is_none();
        if md.is_none() && !live {
            return false;
        }
        let hover = resp.hover_pos();
        let (shift, alt) = ui.input(|i| (i.modifiers.shift, i.modifiers.alt));
        // tombol (tanpa teks terfokus)
        if !ui.ctx().egui_wants_keyboard_input() && (resp.hovered() || md.is_some()) {
            let (esc, ent, bs, cz) = ui.input(|i| (i.key_pressed(egui::Key::Escape), i.key_pressed(egui::Key::Enter), i.key_pressed(egui::Key::Backspace), tekan_cmd(i, egui::Key::Z, false)));
            if esc && md.is_some() {
                self.im.cur.clear();
                self.im.mode = None;
                self.im.edit = None;
                return true;
            }
            if ent && md == Some(ModeIm::Digit) {
                self.im_simpan_digit(false);
                return true;
            }
            if bs && md == Some(ModeIm::Digit) {
                self.im.cur.pop();
                return true;
            }
            if cz && md.is_some() {
                self.im_urung();
                return true;
            }
        }
        match md {
            Some(ModeIm::Flag | ModeIm::Hapus) => {
                let on = md == Some(ModeIm::Flag);
                if resp.drag_started() || (resp.is_pointer_button_down_on() && self.im.turun.is_none() && ui.input(|i| i.pointer.primary_pressed())) {
                    if let Some(p) = ui.input(|i| i.pointer.press_origin()) {
                        self.im.turun = Some(Turun { pos: p, kotak: shift, kena: if shift { None } else { Self::im_kena_lubang(g, pt, p) } });
                        if shift {
                            self.im.kotak = Some([p, p]);
                        }
                    }
                }
                if let (Some(k), Some(h)) = (self.im.kotak.as_mut(), hover) {
                    k[1] = h;
                }
                if ui.input(|i| i.pointer.primary_released()) {
                    if let Some(t) = self.im.turun.take() {
                        let akhir = ui.input(|i| i.pointer.interact_pos()).unwrap_or(t.pos);
                        if t.kotak {
                            let k = self.im.kotak.take().unwrap_or([t.pos, akhir]);
                            let r = egui::Rect::from_two_pos(k[0], k[1]);
                            let slab: Vec<String> = g.slab.clone();
                            let qq = q.clone();
                            let pts: Vec<(String, [f64; 2])> = self
                                .im_dgn(|cx| {
                                    let mut o = Vec::new();
                                    for id in &slab {
                                        for iv in cx.iv_lubang(id) {
                                            let Some(m) = cx.pos(id, (iv[0] + iv[1]) / 2.0) else { continue };
                                            if qq.dist(m[0], m[1], m[2]).abs() > qq.t {
                                                continue;
                                            }
                                            if r.contains(pt(qq.proj(m[0], m[1], m[2]))) {
                                                o.push((id.clone(), iv));
                                            }
                                        }
                                    }
                                    o
                                })
                                .unwrap_or_default();
                            if !pts.is_empty() {
                                self.im_undo();
                                for (id, iv) in pts {
                                    self.im.data.tandai(&id, iv[0], iv[1], on);
                                }
                                self.im_kotor();
                            }
                        } else if let Some((id, d0)) = t.kena {
                            let h2 = Self::im_kena_lubang(g, pt, akhir);
                            let ivs = self.im_dgn(|cx| cx.iv_lubang(&id)).unwrap_or_default();
                            let iv_di = |d: f64| ivs.iter().find(|iv| iv[0] <= d + 1e-9 && d < iv[1] + 1e-9).copied();
                            match h2 {
                                Some((id2, d1)) if id2 == id && (d1 - d0).abs() > 0.3 => {
                                    if let (Some(a), Some(b)) = (iv_di(d0.min(d1)), iv_di(d0.max(d1))) {
                                        self.im_undo();
                                        self.im.data.tandai(&id, a[0], b[1], on);
                                        self.im_kotor();
                                    }
                                }
                                _ => {
                                    if let Some(iv) = iv_di(d0) {
                                        let cur = self.im.data.tertandai(&id, iv, d0);
                                        self.im_undo();
                                        self.im.data.tandai(&id, iv[0], iv[1], if on { !cur } else { false });
                                        self.im_kotor();
                                    }
                                }
                            }
                        }
                    }
                }
                true
            }
            Some(ModeIm::Digit) => {
                self.im.snap = None;
                if let Some(h) = hover {
                    if !alt {
                        self.im.snap = self.im_snap(q, g, pt, h).map(|s| s.0);
                    }
                }
                if resp.clicked() {
                    if let Some(p) = resp.interact_pointer_pos() {
                        if self.im.cur.len() >= 3 && (pt(self.im.cur[0]) - p).length() <= 9.0 {
                            self.im_simpan_digit(true);
                            return true;
                        }
                        let s = if alt { None } else { self.im_snap(q, g, pt, p) };
                        let w = s.map(|s| s.1).unwrap_or_else(|| inv(p));
                        self.im.cur.push(w);
                    }
                }
                true
            }
            _ => {
                // sunting string (mode Sunting atau "sunting langsung")
                if resp.drag_started() {
                    if let Some(p) = ui.input(|i| i.pointer.press_origin()) {
                        if let Some((si, i, tengah)) = self.im_kena_string(q, pt, p) {
                            self.im_undo();
                            let s = &mut self.im.data.str[si];
                            if tengah {
                                let (a, b) = (s.pts[i - 1], s.pts[i]);
                                s.pts.insert(i, [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0, (a[2] + b[2]) / 2.0]);
                            }
                            self.im.seret = Some((si, i));
                            self.im.edit = Some(si);
                        }
                    }
                }
                if let Some((si, i)) = self.im.seret {
                    if let Some(h) = hover.or(ui.input(|x| x.pointer.interact_pos())) {
                        let sn = if alt { None } else { self.im_snap(q, g, pt, h) };
                        self.im.snap = sn.map(|s| s.0);
                        let p = sn.map(|s| s.1).unwrap_or_else(|| inv(h));
                        let w = im::ke_dunia(q, p[0], p[1]).map(|v| (v * 1000.0).round() / 1000.0);
                        let s = &mut self.im.data.str[si];
                        if i < s.pts.len() {
                            s.pts[i] = w;
                            if s.tutup {
                                let l = s.pts.len() - 1;
                                if i == 0 {
                                    s.pts[l] = s.pts[0];
                                } else if i == l {
                                    s.pts[0] = s.pts[l];
                                }
                            }
                        }
                        s.ed = true;
                        self.im.data.ver += 1;
                    }
                    if !resp.dragged() || ui.input(|x| x.pointer.primary_released()) {
                        self.im.seret = None;
                        self.im.snap = None;
                        self.im_kotor();
                    }
                    return true;
                }
                if resp.clicked() && shift {
                    if let Some(p) = resp.interact_pointer_pos() {
                        if let Some((si, i, false)) = self.im_kena_string(q, pt, p) {
                            if self.im.data.str[si].pts.len() > 2 {
                                self.im_undo();
                                self.im.data.str[si].pts.remove(i);
                                self.im.data.str[si].ed = true;
                                self.im_kotor();
                            }
                            return true;
                        }
                    }
                }
                if md == Some(ModeIm::Sunting) {
                    return true;
                }
                hover.is_some_and(|h| self.im_kena_string(q, pt, h).is_some()) && (resp.drag_started() || resp.clicked())
            }
        }
    }

    /// `gambarSeksi`: jejak solid, interval flag / halo, kontak, string, digit berjalan
    pub(crate) fn im_overlay(&mut self, p: &egui::Painter, q: &Sayatan, g: &Kumpulan, pt: &dyn Fn([f64; 2]) -> Pos2, hover: Option<Pos2>) {
        self.sl_overlay(p, q, pt);
        if (self.im.data.doms.is_empty() && self.im.mode.is_none()) || (self.im.buka && self.im.strata) {
            return;
        }
        let dt = &self.im.data;
        // jejak model (irisan solid)
        for d in &dt.doms {
            let Some(r) = self.im.res.get(&d.id) else { continue };
            if r.v.is_empty() || !d.vis {
                continue;
            }
            let akt = dt.act == Some(d.id);
            let col = c32(&d.col).gamma_multiply(if akt { 0.95 } else { 0.6 });
            for (l, tutup) in im::rangkai(&im::iris_mesh(&r.v, &r.t, q)) {
                let pts: Vec<Pos2> = l.iter().map(|x| pt(*x)).collect();
                let s = Stroke::new(if akt { 2.2 } else { 1.4 }, col);
                if tutup {
                    p.add(egui::Shape::closed_line(pts, s));
                } else {
                    p.add(egui::Shape::line(pts, s));
                }
            }
        }
        // interval flag & halo
        let slab: Vec<String> = g.slab.clone();
        let akt = dt.act;
        let grp: HashSet<i64> = akt.map(|a| dt.grup(a).into_iter().collect()).unwrap_or_default();
        let flags = dt.flags.clone();
        let envs: Vec<(i64, Color32, bool)> = dt.doms.iter().filter(|d| dt.is_env(d)).map(|d| (d.id, c32(&d.col), d.vis)).collect();
        let env_f = dt.env_f.clone();
        let doms: HashMap<i64, (Color32, bool)> = dt.doms.iter().map(|d| (d.id, (c32(&d.col), d.vis))).collect();
        let qq = q.clone();
        let jal = self
            .im_dgn(|cx| {
                let jalur = |id: &str, f: f64, t: f64| -> Vec<Pos2> {
                    let Some(l) = cx.lubang(id) else { return Vec::new() };
                    let mut d = vec![f];
                    d.extend(l.cum.iter().copied().filter(|c| *c > f && *c < t));
                    d.push(t.min(l.max_d()));
                    d.iter().filter_map(|x| l.pos(*x)).map(|w| pt(qq.proj(w[0], w[1], w[2]))).collect()
                };
                let mut o: Vec<(Vec<Pos2>, f32, Color32)> = Vec::new();
                for h in &slab {
                    for f in flags.get(h).map(|l| l.as_slice()).unwrap_or(&[]) {
                        let did = f[2] as i64;
                        let Some((c, vis)) = doms.get(&did) else { continue };
                        if !vis {
                            continue;
                        }
                        o.push((jalur(h, f[0], f[1]), if Some(did) == akt || grp.contains(&did) { 7.0 } else { 5.0 }, c.gamma_multiply(0.85)));
                    }
                    for (e, c, vis) in &envs {
                        if !vis {
                            continue;
                        }
                        for f in env_f.get(e).and_then(|m| m.get(h)).map(|l| l.as_slice()).unwrap_or(&[]) {
                            o.push((jalur(h, f[0], f[1]), 9.0, c.gamma_multiply(0.45)));
                        }
                    }
                }
                o
            })
            .unwrap_or_default();
        for (pts, w, c) in jal {
            if pts.len() >= 2 {
                p.add(egui::Shape::line(pts, Stroke::new(w, c)));
            }
        }
        // kontak HW ▲ / FW ▼ domain aktif
        let dt = self.im.data.clone();
        if let Some(d) = dt.act.and_then(|a| dt.dom(a)).filter(|_| dt.opt.show_c) {
            let col = c32(&d.col);
            let sl: HashSet<&String> = g.slab.iter().collect();
            for c in self.im_kontak_akt() {
                if !sl.contains(&c.id) {
                    continue;
                }
                for (w, up) in [(c.hw, 1.0f32), (c.fw, -1.0)] {
                    let a = pt(q.proj(w[0], w[1], w[2]));
                    let tri = vec![Pos2::new(a.x, a.y - 5.0 * up), Pos2::new(a.x + 4.5, a.y + 3.0 * up), Pos2::new(a.x - 4.5, a.y + 3.0 * up)];
                    p.add(egui::Shape::convex_polygon(tri, if up > 0.0 { col } else { Color32::WHITE }, Stroke::new(1.5, col)));
                }
            }
        }
        // string kontrol di bidang ini
        let font = egui::FontId::proportional(10.5);
        for (si, s) in dt.str.iter().enumerate() {
            if !s.vis || !s.pl.as_ref().is_some_and(|pl| pl.sama(q)) {
                continue;
            }
            let Some(dd) = dt.dom(s.dom) else { continue };
            let col = c32(&dd.col);
            let pts: Vec<Pos2> = s.pts.iter().map(|x| pt(q.proj(x[0], x[1], x[2]))).collect();
            if pts.is_empty() {
                continue;
            }
            let akt = dt.act == Some(s.dom);
            let st = Stroke::new(if akt { 2.4 } else { 1.6 }, col);
            if s.tutup {
                p.add(egui::Shape::convex_polygon(Vec::new(), Color32::TRANSPARENT, Stroke::NONE));
                let mesh_pts: Vec<Pos2> = pts.clone();
                // isian tipis (poligon cekung: digambar sebagai garis + bayangan tipis)
                p.add(egui::Shape::closed_line(mesh_pts, Stroke::new(st.width, col)));
            } else if s.role == "FW" {
                p.extend(egui::Shape::dashed_line(&pts, st, 7.0, 4.0));
            } else {
                p.add(egui::Shape::line(pts.clone(), st));
            }
            if akt || self.im.edit == Some(si) {
                for a in &pts {
                    p.rect(egui::Rect::from_center_size(*a, egui::vec2(6.0, 6.0)), 0.0, Color32::WHITE, Stroke::new(1.0, col), egui::StrokeKind::Middle);
                }
                for i in 1..pts.len() {
                    p.circle_filled(Pos2::new((pts[i - 1].x + pts[i].x) / 2.0, (pts[i - 1].y + pts[i].y) / 2.0), 2.5, col);
                }
            }
            crate::tema::teks_halo(p, pts[0] + egui::vec2(6.0, -6.0), egui::Align2::LEFT_BOTTOM, &s.name, font.clone(), col);
        }
        // digit berjalan
        if self.im.mode == Some(ModeIm::Digit) && !self.im.cur.is_empty() {
            let col = dt.act.and_then(|a| dt.dom(a)).map(|d| c32(&d.col)).unwrap_or(Color32::from_rgb(0xe8, 0x59, 0x0c));
            let mut pts: Vec<Pos2> = self.im.cur.iter().map(|x| pt(*x)).collect();
            let ujung = pts.clone();
            if let Some(h) = self.im.snap.or(hover) {
                pts.push(h);
            }
            let st = Stroke::new(2.0, col);
            if self.im.role == "FW" {
                p.extend(egui::Shape::dashed_line(&pts, st, 7.0, 4.0));
            } else {
                p.add(egui::Shape::line(pts, st));
            }
            for a in ujung {
                p.rect(egui::Rect::from_center_size(a, egui::vec2(6.0, 6.0)), 0.0, Color32::WHITE, Stroke::new(1.0, col), egui::StrokeKind::Middle);
            }
        }
        if let Some(s) = self.im.snap {
            p.circle_stroke(s, 7.0, Stroke::new(2.0, Color32::from_rgb(0xff, 0x6d, 0x00)));
        }
        if let Some(k) = self.im.kotak {
            let r = egui::Rect::from_two_pos(k[0], k[1]);
            let c = if self.im.mode == Some(ModeIm::Hapus) { Color32::from_rgb(0xc6, 0x28, 0x28) } else { Color32::from_rgb(0x1f, 0x6f, 0xeb) };
            let pts = vec![r.left_top(), r.right_top(), r.right_bottom(), r.left_bottom(), r.left_top()];
            p.extend(egui::Shape::dashed_line(&pts, Stroke::new(1.5, c), 5.0, 4.0));
        }
        if let Some(m) = self.im.mode {
            let d = dt.act.and_then(|a| dt.dom(a));
            let t = match m {
                ModeIm::Flag => format!("FLAG · {}", d.map(|d| d.nm.as_str()).unwrap_or("")),
                ModeIm::Hapus => "HAPUS FLAG".into(),
                ModeIm::Digit => format!("DIGIT {} · {}", self.im.role, d.map(|d| d.nm.as_str()).unwrap_or("")),
                ModeIm::Sunting => "EDIT STRING".into(),
            };
            let bg = if m == ModeIm::Hapus { Color32::from_rgb(0xc6, 0x28, 0x28) } else { d.map(|d| c32(&d.col)).unwrap_or(Color32::from_rgb(0x1f, 0x6f, 0xeb)) };
            let f = egui::FontId::proportional(11.0);
            let gal = p.layout_no_wrap(t, f, Color32::WHITE);
            let c = Pos2::new(p.clip_rect().center().x, p.clip_rect().top() + 19.0);
            let r = egui::Rect::from_center_size(c, gal.size() + egui::vec2(20.0, 8.0));
            p.rect_filled(r, 11.0, bg);
            p.galley(r.center() - gal.size() / 2.0, gal, Color32::WHITE);
        }
    }

    /// `segar3D`: interval flag / halo + string kontrol sebagai garis di 3D
    pub(crate) fn im_di_3d(&self, p: &egui::Painter, rect: egui::Rect, jangkau: f32) {
        let dt = &self.im.data;
        if !self.im.buka || (dt.flags.is_empty() && dt.str.is_empty() && dt.env_f.is_empty()) {
            return;
        }
        let ke = self.pl_layar(rect, jangkau);
        let mut seg: Vec<(Color32, [f64; 3], [f64; 3])> = Vec::new();
        let _ = self.im_dgn(|cx| {
            let mut jalur = |id: &str, f: f64, t: f64, c: Color32| {
                let Some(l) = cx.lubang(id) else { return };
                let mut d = vec![f];
                d.extend(l.cum.iter().copied().filter(|x| *x > f && *x < t));
                d.push(t.min(l.max_d()));
                for i in 1..d.len() {
                    if let (Some(a), Some(b)) = (l.pos(d[i - 1]), l.pos(d[i])) {
                        seg.push((c, a, b));
                    }
                }
            };
            for (h, l) in &dt.flags {
                for f in l {
                    if let Some(d) = dt.dom(f[2] as i64).filter(|d| d.vis) {
                        jalur(h, f[0], f[1], c32(&d.col));
                    }
                }
            }
            for e in dt.doms.iter().filter(|d| dt.is_env(d) && d.vis) {
                for (h, l) in dt.env_f.get(&e.id).map(|m| m.iter().collect::<Vec<_>>()).unwrap_or_default() {
                    for f in l {
                        jalur(h, f[0], f[1], c32(&e.col));
                    }
                }
            }
        });
        for s in &dt.str {
            let Some(d) = dt.dom(s.dom).filter(|d| d.vis && s.vis) else { continue };
            let c = if s.role == "FW" { Color32::from_rgb(0x55, 0x55, 0x55) } else { c32(&d.col) };
            for i in 1..s.pts.len() {
                seg.push((c, s.pts[i - 1], s.pts[i]));
            }
        }
        for (c, a, b) in seg {
            if let (Some(x), Some(y)) = (ke(a[0], a[1], a[2]), ke(b[0], b[1], b[2])) {
                p.line_segment([x, y], Stroke::new(2.5, c));
            }
        }
    }

    // ------------------------------------------------------------------ tabel intercept

    fn jendela_intercept(&mut self, ctx: &egui::Context) {
        if !self.im.it_buka {
            return;
        }
        let mut buka = true;
        let els = self.im_kolom_as();
        if self.im.it_el.is_empty() || !els.contains(&self.im.it_el) {
            self.im.it_el = els.iter().find(|x| x.to_lowercase().starts_with("au")).or(els.first()).cloned().unwrap_or_default();
            self.im.it_e2 = els.iter().find(|x| x.to_lowercase().starts_with("ag")).cloned().unwrap_or_default();
        }
        let dt = self.im.data.clone();
        egui::Window::new("Tabel intercept").open(&mut buka).resizable(true).default_width(820.0).default_height(440.0).show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label("Domain");
                let cur = self.im.it_dom.and_then(|d| dt.dom(d)).map(|d| d.nm.clone()).unwrap_or("(semua)".into());
                egui::ComboBox::from_id_salt("it-dom").selected_text(cur).show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.im.it_dom, None, "(semua)");
                    for d in &dt.doms {
                        ui.selectable_value(&mut self.im.it_dom, Some(d.id), &d.nm);
                    }
                });
                ui.label("Unsur 1");
                egui::ComboBox::from_id_salt("it-e1").selected_text(&self.im.it_el).show_ui(ui, |ui| {
                    for e in &els {
                        ui.selectable_value(&mut self.im.it_el, e.clone(), e);
                    }
                });
                ui.label("Unsur 2");
                egui::ComboBox::from_id_salt("it-e2").selected_text(if self.im.it_e2.is_empty() { "—" } else { &self.im.it_e2 }).show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.im.it_e2, String::new(), "—");
                    for e in &els {
                        ui.selectable_value(&mut self.im.it_e2, e.clone(), e);
                    }
                });
                ui.label("Cut-off");
                ui.add(egui::DragValue::new(&mut self.im.it_cut).speed(0.05));
                ui.checkbox(&mut self.im.it_solid, "% di dalam solid");
            });
            let (e1, e2, cut) = (self.im.it_el.clone(), self.im.it_e2.clone(), self.im.it_cut);
            let res = &self.im.res;
            let ori = |d: &Dom| -> Option<(f64, f64)> {
                let p = d.param();
                if p.ori == "man" {
                    return Some((p.dip, p.ddir));
                }
                res.get(&d.id).and_then(|r| r.st.as_ref()).filter(|s| s.dip.is_finite()).map(|s| (s.dip, s.ddir))
            };
            let solid = |id: i64| res.get(&id).filter(|r| !r.v.is_empty()).map(|r| mesin::DalamMesh::baru(&r.v, &r.t));
            let filt = self.im.it_dom;
            let chk = self.im.it_solid;
            let rows = self.im_dgn(|cx| dt.it_rows(cx, filt, &e1, &e2, cut, &ori, if chk { Some(&solid) } else { None })).unwrap_or_default();
            let nh: HashSet<&String> = rows.iter().map(|r| &r.id).collect();
            ui.small(if rows.is_empty() {
                "Belum ada flag domain pada filter ini.".to_string()
            } else {
                format!(
                    "{} interval · {} lubang · diurutkan per lubang → kedalaman{}",
                    rows.len(),
                    nh.len(),
                    if rows.iter().any(|r| r.tt.is_none()) { " · Tebal sebenarnya \"–\": Orientasi Otomatis dan solid belum dibangun (bangun solid dulu, atau isi dip manual)" } else { "" }
                )
            });
            let o = |x: Option<f64>, n: usize| x.map(|x| fmt_id(x, n)).unwrap_or("–".into());
            egui::ScrollArea::both().max_height(ui.available_height() - 30.0).show(ui, |ui| {
                egui::Grid::new("it-g").striped(true).show(ui, |ui| {
                    for h in ["Lubang", "Dari", "Sampai", "Panjang semu", "Tebal sebenarnya", if e1.is_empty() { "Unsur1" } else { &e1 }, if e2.is_empty() { "Unsur2" } else { &e2 }, "GT", "Waste internal", "% assay hilang", "Domain", "% di dalam solid"] {
                        ui.strong(h);
                    }
                    ui.end_row();
                    for r in &rows {
                        ui.label(&r.id);
                        ui.label(fmt_id(r.f, 2));
                        ui.label(fmt_id(r.t, 2));
                        ui.label(fmt_id(r.pj, 2));
                        ui.label(o(r.tt, 2));
                        ui.label(o(r.avg1, 3));
                        ui.label(o(r.avg2, 3));
                        ui.label(o(r.gt, 2));
                        ui.label(fmt_id(r.waste, 2));
                        ui.label(format!("{}%", im::js_n(r.pct_miss)));
                        ui.label(&r.dom);
                        ui.label(match r.pct_solid {
                            None => "–".into(),
                            Some(None) => "(belum ada solid)".into(),
                            Some(Some(x)) => format!("{}%", im::js_n(x)),
                        });
                        ui.end_row();
                    }
                });
            });
            if ui.button("⇩ Ekspor CSV").clicked() {
                let n = |x: Option<f64>, k: usize| x.map(|x| oreworks::komposit::to_fixed_s(x, k)).unwrap_or_default();
                let mut t = vec![format!("HoleID,From,To,Panjang_semu_m,Tebal_sebenarnya_m,{},{},GT,Waste_internal_m,Persen_assay_hilang,Domain,Persen_dalam_solid", if e1.is_empty() { "Unsur1" } else { &e1 }, if e2.is_empty() { "Unsur2" } else { &e2 })];
                for r in &rows {
                    t.push(format!(
                        "{},{},{},{},{},{},{},{},{},{},{},{}",
                        r.id,
                        im::js_n(r.f),
                        im::js_n(r.t),
                        n(Some(r.pj), 2),
                        n(r.tt, 2),
                        n(r.avg1, 3),
                        n(r.avg2, 3),
                        n(r.gt, 2),
                        n(Some(r.waste), 2),
                        im::js_n(r.pct_miss),
                        r.dom,
                        r.pct_solid.flatten().map(im::js_n).unwrap_or_default()
                    ));
                }
                match Self::im_tulis("Tabel_intercept.csv".into(), "csv", t.join("\r\n") + "\r\n") {
                    Ok(p) => self.pesan = format!("Tersimpan: {p}"),
                    Err(e) if !e.is_empty() => self.pesan = e,
                    _ => {}
                }
            }
        });
        if !buka {
            self.im.it_buka = false;
        }
    }
}

/// Ctrl/⌘ + tombol ditekan di frame ini, menurut modifier milik event itu sendiri
/// (bukan keadaan akhir frame: Ctrl yang dilepas di frame yang sama tetap terhitung).
pub(crate) fn tekan_cmd(i: &egui::InputState, k: egui::Key, shift: bool) -> bool {
    i.events.iter().any(|e| matches!(e, egui::Event::Key { key, pressed: true, modifiers, .. } if *key == k && modifiers.command && modifiers.shift == shift))
}

#[cfg(test)]
mod uji {
    use super::tekan_cmd;
    use eframe::egui;

    /// regresi: Ctrl ditekan & dilepas dalam frame yang sama (xdotool / mesin lambat) → Ctrl+Z tetap terbaca
    #[test]
    fn ctrl_z_dilepas_sefram() {
        let mut i = egui::InputState::default();
        let ctrl = egui::Modifiers::COMMAND;
        i.events = vec![
            egui::Event::Key { key: egui::Key::Z, physical_key: None, pressed: true, repeat: false, modifiers: ctrl },
            egui::Event::Key { key: egui::Key::Z, physical_key: None, pressed: false, repeat: false, modifiers: egui::Modifiers::NONE },
        ];
        i.modifiers = egui::Modifiers::NONE;
        assert!(!(i.modifiers.command && i.key_pressed(egui::Key::Z)), "cara lama tidak terbaca");
        assert!(tekan_cmd(&i, egui::Key::Z, false));
        assert!(!tekan_cmd(&i, egui::Key::Z, true));
        assert!(!tekan_cmd(&i, egui::Key::Y, false));
    }
}
