//! Jendela **Layout peta** (Pemetaan → Layout peta (PNG / PDF), HTML `#fmlw`): pengaturan lembar, pratinjau
//! interaktif (gulir = zoom, seret peta = geser, seret bilah inset = pindah, klik dua kali = posisi awal,
//! gambar kotak detail) dan ekspor PNG / PDF. Render lembar ada di `oreworks::layout_peta`.

use crate::{App, Kunci};
use eframe::egui::{self, Color32, Pos2, Rect, RichText, Sense};
use oreworks::kanvas::Rgba;
use oreworks::layout_peta::{self as ly, Data, Leg, Opsi, Pandang};
use std::collections::HashMap;
use std::sync::Arc;

enum Seret {
    Geser { v0: Pandang, p0: Pos2 },
    Pindah { id: String, ox: f64, oy: f64, x: f64, y: f64, w: f64, h: f64, mv: bool },
    Kotak { x0: f64, y0: f64, x1: f64, y1: f64 },
}

#[derive(Default)]
pub struct StateLayout {
    pub buka: bool,
    pub o: Opsi,
    pub besar: bool,
    v: Option<Pandang>,
    k0: Option<f64>,
    tex: Option<egui::TextureHandle>,
    /// lembar terakhir (tanpa RGBA): ukuran, pandangan, geometri, elemen seret
    lb: Option<ly::Lembar>,
    sig: u64,
    gambar: bool,
    seret: Option<Seret>,
    orto: HashMap<(usize, usize), Arc<(Vec<u8>, u32, u32)>>,
    logo: Option<(usize, Arc<(Vec<u8>, u32, u32)>)>,
    pub pesan: String,
}

fn c4(c: [u8; 3]) -> Rgba {
    [c[0], c[1], c[2], 255]
}
fn hx(s: &str) -> Rgba {
    oreworks::kanvas::hex(s)
}
/// `UFMT`: id-ID, maks. 3 angka penting
pub fn ufmt(v: f64) -> String {
    let s: f64 = oreworks::geokimia::to_precision(v, 3).parse().unwrap_or(v);
    let d = if s.fract() == 0.0 { 0 } else { (0..=6).find(|&d| ((s * 10f64.powi(d)).round() - s * 10f64.powi(d)).abs() < 1e-9).unwrap_or(6) as usize };
    oreworks::komposit::angka_id(s, d)
}
/// (YYYYMMDD, DD/MM/YYYY) hari ini
fn tanggal() -> (String, String) {
    let t = crate::ui_impor::waktu_iso();
    let (y, m, d) = (&t[0..4], &t[5..7], &t[8..10]);
    (format!("{y}{m}{d}"), format!("{d}/{m}/{y}"))
}

impl App {
    pub(crate) fn ly_buka(&mut self) {
        self.ly.buka = true;
        if self.ly.o.t("flt").is_empty() {
            let nm = self.proj.as_ref().map(|p| p.nama.clone()).unwrap_or_default();
            let bersih = self.tersimpan.ly == self.ly.o.json();
            self.ly.o.v.insert("flt".into(), format!("Peta Pemetaan Lapangan · {nm}"));
            // judul bawaan saja tidak membuat project "berubah"
            if bersih {
                self.tersimpan.ly = self.ly.o.json();
            }
        }
        self.ly.v = None;
        self.ly.k0 = None;
        self.ly.sig = 0;
    }

    /// pengaturan layout dari project (`flxLoad`)
    pub(crate) fn ly_muat(&mut self, fl: Option<&serde_json::Value>) {
        self.ly.o = fl.map(Opsi::dari).unwrap_or_default();
        self.ly.v = None;
        self.ly.k0 = None;
        self.ly.sig = 0;
        self.ly.logo = None;
        self.ly.orto.clear();
    }

    /// kumpulkan data peta dari project (port bagian data `flRender`)
    fn ly_data(&mut self) -> Data {
        let mut d = Data { hari_ini: tanggal().1, ..Default::default() };
        let Some(p) = self.proj.clone() else { return d };
        let o = p.origin;
        d.origin = [o[0], o[1]];
        // permukaan
        for (i, s) in p.permukaan.iter().enumerate() {
            if !self.on_(Kunci::Permukaan(i)) {
                continue;
            }
            let garis: Vec<Vec<[f64; 2]>> = s.garis.iter().map(|l| l.iter().map(|q| [q[0], q[1]]).collect()).collect();
            if s.jenis == oreworks::model::JenisPermukaan::Topo {
                d.topo_str.extend(garis);
                if let Some(c) = &self.cache {
                    if let Ok(t) = c.tin(&p, i) {
                        d.tin.push(ly::TinP { x: t.x.clone(), y: t.y.clone(), z: t.z.clone(), t: t.t.clone() });
                    }
                }
            } else {
                d.pit.extend(garis);
            }
        }
        // ortofoto (gambar terdekode di-cache)
        for (i, g) in p.lap.orto.iter().enumerate() {
            if !self.on_(Kunci::Orto(i)) || g.dihapus {
                continue;
            }
            let key = (i, g.src.len());
            let img = match self.ly.orto.get(&key) {
                Some(x) => x.clone(),
                None => match oreworks::scene_lapangan::dekode_orto(g, 4096) {
                    Ok(gm) => {
                        let (w, h, px) = gm.mips.into_iter().next().unwrap_or((0, 0, vec![]));
                        let a = Arc::new((px, w, h));
                        self.ly.orto.insert(key, a.clone());
                        a
                    }
                    Err(_) => continue,
                },
            };
            d.orto.push(ly::OrtoP { rgba: img.0.clone(), iw: img.1, ih: img.2, w: g.w, h: g.h, aff: g.aff, op: g.op });
        }
        // bor: lubang aktif + filter, warna unsur aktif
        let um = self.ue_peta();
        let (lo, hi, cut) = self.ue_skala();
        let kp = &p.lap.kampanye;
        let ds_on = |i: usize| self.on_(Kunci::Dataset(i));
        for (h, di) in oreworks::ekspor::lubang_aktif(&p, &ds_on) {
            if p.dataset[di].pemetaan || h.p.len() < 2 || !self.fl.lolos(h, kp, &self.kp_on) {
                continue;
            }
            let val = crate::ui_unsur::nilai(&um, h);
            let seg = (0..h.p.len() - 1).map(|k| {
                let v = val.get(k).copied().unwrap_or(f64::NAN);
                (v.is_finite() && v >= lo).then(|| {
                    let c = oreworks::warna::col_r64(v.max(lo), lo, hi);
                    [(c[0] * 255.0).round() as u8, (c[1] * 255.0).round() as u8, (c[2] * 255.0).round() as u8, 255]
                })
            }).collect();
            d.bor.push(ly::BorP { id: h.id.clone(), pts: h.p.iter().map(|q| [q[0] + o[0], q[1] + o[1]]).collect(), seg, collar: c4(kp.warna_collar(h, &self.kp_on)) });
        }
        {
            let uns = crate::ui_unsur::uns();
            let pr2 = |v: f64| oreworks::geokimia::to_precision(v, 2).parse::<f64>().unwrap_or(v);
            let mut vv: Vec<f64> = [lo, cut, pr2((cut * hi).sqrt()), hi].into_iter().filter(|v| *v >= lo && *v <= hi).collect();
            vv.sort_by(|a, b| a.partial_cmp(b).unwrap());
            vv.dedup();
            d.bor_kelas.push((format!("Jejak bor · {uns} < {} / tanpa assay", ufmt(lo)), hx("#868e96")));
            for v in vv {
                let c = oreworks::warna::col_r64(v.max(lo), lo, hi);
                d.bor_kelas.push((format!("Jejak bor · {uns} ≥ {}", ufmt(v)), [(c[0] * 255.0).round() as u8, (c[1] * 255.0).round() as u8, (c[2] * 255.0).round() as u8, 255]));
            }
            if kp.cw_m == "kp" {
                for (i, c) in kp.list.iter().enumerate() {
                    if self.kp_on.get(i).copied().unwrap_or(c.on) {
                        d.collar_leg.push((format!("Collar {}", c.nm), c4(c.col)));
                    }
                }
            } else {
                d.collar_leg = kp.item_legenda().into_iter().map(|(c, t)| (t, c4(c))).collect();
            }
        }
        // pemetaan
        let pm = &p.lap.pemetaan;
        let g = &self.fm.gaya;
        let auk = g.kunci(pm).map(String::from);
        for (i, f) in pm.fitur.iter().enumerate() {
            if !self.on_(Kunci::Fitur(i)) || f.pts.is_empty() {
                continue;
            }
            let au_v = |v: f64| v.is_finite().then_some(v);
            let au = if f.k == "grab" { auk.as_deref().and_then(|k| au_v(f.attr_v(k))) } else { None };
            let col = if f.k == "grab" || f.k == "ch" || f.k == "obs" { f.col.unwrap_or(oreworks::lapangan::hx(oreworks::lapangan::fmk(&f.k).2)) } else { pm.warna(f) };
            d.fitur.push(ly::FiturP {
                k: f.k.clone(),
                nm: f.nm.clone(),
                pts: f.pts.clone(),
                hol: f.hol.iter().map(|r| r.iter().map(|q| [q[0], q[1]]).collect()).collect(),
                col: c4(col),
                op: pm.opasitas_poligon(f) as f64,
                kode: f.kode(),
                tipe: f.attr_s("tipe"),
                jenis: f.attr_s("jenis"),
                dip: f.attr_n("dip"),
                dd: f.attr_n("dd"),
                tebal: f.attr_s("tebal"),
                sid: f.attr_s("sid"),
                au,
                au_col: au.and_then(|v| g.warna(v)).map(c4),
                iv: f.iv.iter().map(|v| {
                    let a = auk.as_deref().and_then(|k| v.v.get(k).copied()).filter(|x| x.is_finite());
                    ly::IvP { f: v.f, t: v.t, sid: v.sid.clone(), au: a, col: a.and_then(|x| g.warna(x)).map(c4) }
                }).collect(),
            });
        }
        if let Some(k) = &auk {
            d.au_kunci = Some(k.clone());
            let c = &g.gcl;
            let f = |x: f64| oreworks::bor::js_angka(x).replace('.', ",");
            let mut lab: Vec<String> = c.iter().enumerate().map(|(i, b)| if i == 0 { format!("< {}", f(*b)) } else { format!("{} – {}", f(c[i - 1]), f(*b)) }).collect();
            lab.push(format!("≥ {}", f(*c.last().unwrap_or(&0.0))));
            d.au_kelas = lab.into_iter().enumerate().map(|(i, t)| (t, c4(g.warna(if i == 0 { c[0] / 2.0 } else { c[i - 1] }).unwrap_or([128; 3])))).collect();
        }
        let kode = pm.kode_titik();
        for (i, bt) in pm.titik.iter().enumerate() {
            if !self.on_(Kunci::Titik(i)) {
                continue;
            }
            for (id, q, cd) in &bt.p {
                let ci = kode.iter().position(|x| x == cd).unwrap_or(0) % oreworks::lapangan::FMPAL.len();
                d.pf.push(ly::TitikPf { id: id.clone(), e: q[0], n: q[1], kode: cd.clone(), col: hx(oreworks::lapangan::FMPAL[ci]) });
            }
        }
        // struktur
        for q in &p.lap.titik_struktur {
            if q.on && self.st.gaya.kat_on(&q.kat) && q.e.is_finite() && q.n.is_finite() {
                d.stp.push(ly::StpP { e: q.e, n: q.n, jenis: q.jenis.clone(), kat: q.kat.clone(), dip: q.dip, dd: q.dd, col: hx(&q.warna()) });
            }
        }
        for s in self.str_list_on() {
            if s.on && self.st.gaya.kat_on(s.kat_ef()) && s.mesh.is_none() {
                d.bidang.push(ly::BidangP { nm: s.nm.clone(), col: c4(s.col), usulan: s.usulan, e: s.e, n: s.n, z: s.z, strike: s.strike, dip: s.dip, l: s.l, h: s.h });
            }
        }
        // wireframe
        for (i, w) in p.wireframe.iter().enumerate() {
            if !self.on_(Kunci::Wireframe(i)) || w.dihapus || w.t.is_empty() {
                continue;
            }
            d.wf.push(ly::WfP { nm: w.dom.clone().filter(|x| !x.is_empty()).unwrap_or_else(|| w.nm.clone()), col: c4(w.warna), v: w.v.chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect(), t: w.t.clone() });
        }
        // arsip GIS
        for (i, t) in p.lap.gis.iter().enumerate() {
            if !self.on_(Kunci::Gis(i)) {
                continue;
            }
            let mut gp = ly::GisP { nm: t.nm.clone(), geom: vec![], isi: t.isi, sz: t.sz as f64, teks: vec![], lab: vec![], leg: vec![], bbox: None };
            let (mut npg, mut nln) = (0, 0);
            let mut bb = [f64::MAX, f64::MAX, f64::MIN, f64::MIN];
            for (r, gm) in t.geom.iter().enumerate() {
                let Some(gm) = gm else { continue };
                let tt: &'static str = match gm.t.as_str() {
                    "pt" => "pt",
                    "ln" => "ln",
                    "pg" => "pg",
                    _ => continue,
                };
                npg += (tt == "pg") as usize;
                nln += (tt == "ln") as usize;
                for q in gm.c.iter().flatten() {
                    bb = [bb[0].min(q[0]), bb[1].min(q[1]), bb[2].max(q[0]), bb[3].max(q[1])];
                }
                gp.geom.push(ly::GisGeom { t: tt, c: gm.c.clone(), col: c4(t.warna(r)) });
            }
            if bb[0] <= bb[2] {
                gp.bbox = Some(bb);
            }
            let mk = |s: String, c: Rgba| if npg > 0 { Leg::P(s, c) } else if nln > 0 { Leg::L(s, c, 1.5) } else { Leg::O(s, c) };
            match &t.kelas {
                Some(oreworks::lapangan::Kelas::Angka(k)) => {
                    for q in k {
                        let s = if q.0 <= -1e299 { format!("< {}", ufmt(q.1)) } else if q.1 >= 1e299 { format!("≥ {}", ufmt(q.0)) } else { format!("{} – {}", ufmt(q.0), ufmt(q.1)) };
                        gp.leg.push(mk(format!("{} {s}", t.ck), c4(q.2)));
                    }
                }
                Some(oreworks::lapangan::Kelas::Kategori(m, ks)) => {
                    for kk in ks.iter().take(8) {
                        gp.leg.push(mk(if kk.is_empty() { "(kosong)".into() } else { kk.clone() }, c4(*m.get(kk).unwrap_or(&[158, 158, 158]))));
                    }
                    if ks.len() > 8 {
                        gp.leg.push(mk(format!("+{} kategori lain", ks.len() - 8), hx("#9e9e9e")));
                    }
                }
                None => gp.leg.push(mk(t.nm.replace('_', " "), c4(t.col))),
            }
            d.gis.push(gp);
        }
        // garis penampang (tersimpan + aktif)
        let mut sc: Vec<(oreworks::penampang::Sayatan, bool)> = self.pn.simpanan.iter().filter(|q| q.nm != self.pn.q.nm).map(|q| (q.clone(), false)).collect();
        sc.push((self.pn.q.clone(), true));
        for (q, on) in sc {
            if q.m != oreworks::penampang::Mode::Vertikal {
                continue;
            }
            let (a, b) = q.ujung(200.0);
            d.sec.push(ly::SecP { nm: if q.nm.is_empty() { "A".into() } else { q.nm.clone() }, a, b, u: q.u(), nr: q.nr(), on });
        }
        // logo
        if let Some(src) = &self.ly.o.logo {
            let ok = self.ly.logo.as_ref().is_some_and(|x| x.0 == src.len());
            if !ok {
                self.ly.logo = oreworks::scene_lapangan::dekode_data(src, 600).ok().and_then(|g| g.mips.into_iter().next()).map(|(w, h, px)| (src.len(), Arc::new((px, w, h))));
            }
            d.logo = self.ly.logo.as_ref().map(|x| (x.1 .0.clone(), x.1 .1, x.1 .2));
        }
        d
    }

    fn ly_sig(&self) -> u64 {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        format!("{:?}", self.ly.o).hash(&mut h);
        format!("{:?}{:?}", self.ly.v, self.ly.k0).hash(&mut h);
        self.angkatan.hash(&mut h);
        if let Some(p) = &self.proj {
            (Arc::as_ptr(p) as usize).hash(&mut h);
        }
        let mut on: Vec<String> = self.on.iter().map(|(k, v)| format!("{k:?}{v}")).collect();
        on.sort();
        on.hash(&mut h);
        self.kp_on.hash(&mut h);
        self.ue_sig().hash(&mut h);
        format!("{:?}{:?}{:?}", self.fm.gaya, self.fl, self.pn.q).hash(&mut h);
        h.finish()
    }

    /// render ulang bila ada yang berubah
    fn ly_render(&mut self, ctx: &egui::Context) {
        let s = self.ly_sig();
        if s == self.ly.sig && self.ly.tex.is_some() {
            return;
        }
        let d = self.ly_data();
        let l = ly::render(&self.ly.o, &d, self.ly.v, self.ly.k0);
        self.ly.v = Some(Pandang { k: if self.ly.o.n("flsk") > 0.0 { self.ly.v.map(|v| v.k).unwrap_or(l.v.k) } else { l.v.k }, ..l.v });
        self.ly.k0 = Some(l.k0);
        let img = egui::ColorImage::from_rgba_unmultiplied([l.w as usize, l.h as usize], &l.rgba);
        match &mut self.ly.tex {
            Some(t) => t.set(img, egui::TextureOptions::LINEAR),
            None => self.ly.tex = Some(ctx.load_texture("layout-peta", img, egui::TextureOptions::LINEAR)),
        }
        self.ly.lb = Some(ly::Lembar { rgba: vec![], ..l });
        self.ly.sig = self.ly_sig();
    }

    fn ly_ekspor(&mut self, pdf: bool) {
        let d = self.ly_data();
        let l = ly::render(&self.ly.o, &d, self.ly.v, self.ly.k0);
        let (tgl, _) = tanggal();
        let nama = ly::nama_berkas(&self.ly.o, &tgl, if pdf { "pdf" } else { "png" });
        let isi = if pdf {
            let (_, _, mw, mh) = ly::kertas(self.ly.o.kertas());
            oreworks::kanvas::jpeg(&l.rgba, l.w, l.h, 92).map(|j| oreworks::kanvas::pdf_jpeg(&j, l.w, l.h, mw, mh))
        } else {
            oreworks::kanvas::png(&l.rgba, l.w, l.h)
        };
        let isi = match isi {
            Ok(b) => b,
            Err(e) => {
                self.ly.pesan = format!("Gagal membuat berkas: {e}");
                return;
            }
        };
        let t = match std::env::var_os("OW_UJI_EKSPOR") {
            Some(dir) => Some(std::path::PathBuf::from(dir).join(&nama)),
            None => {
                let ext = if pdf { "pdf" } else { "png" };
                rfd::FileDialog::new().set_file_name(&nama).add_filter(ext, &[ext]).save_file()
            }
        };
        let Some(t) = t else { return };
        self.ly.pesan = match std::fs::write(&t, isi) {
            Ok(_) => format!("Tersimpan: {}", t.display()),
            Err(e) => format!("Gagal menyimpan {}: {e}", t.display()),
        };
    }

    fn ly_logo(&mut self) {
        let Some(f) = rfd::FileDialog::new().add_filter("Gambar", &["png", "jpg", "jpeg"]).pick_file() else { return };
        match oreworks::orto::baca_gambar(&f) {
            Ok(im) => {
                let s = (600.0 / im.width().max(im.height()) as f64).min(1.0);
                let im = image::imageops::resize(&im, ((im.width() as f64 * s).round() as u32).max(1), ((im.height() as f64 * s).round() as u32).max(1), image::imageops::FilterType::Triangle);
                match oreworks::kanvas::png(im.as_raw(), im.width(), im.height()) {
                    Ok(b) => {
                        use base64::Engine;
                        self.ly.o.logo = Some(format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(b)));
                    }
                    Err(e) => self.ly.pesan = e,
                }
            }
            Err(_) => self.ly.pesan = "Gambar logo tidak bisa dibaca. Pakai .png atau .jpg.".into(),
        }
    }

    pub(crate) fn jendela_layout(&mut self, ctx: &egui::Context) {
        if !self.ly.buka || self.proj.is_none() {
            return;
        }
        let mut buka = true;
        let lebar = (ctx.content_rect().width() - 40.0).min(1240.0);
        let mut aksi_png = false;
        let mut aksi_pdf = false;
        let mut aksi_logo = false;
        egui::Window::new("Layout peta").open(&mut buka).resizable(true).default_width(lebar).default_height(ctx.content_rect().height() - 90.0).default_pos([20.0, 60.0]).show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("gulir = zoom · seret peta = geser · seret inset = pindah · klik dua kali = posisi awal").small().color(Color32::GRAY));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    aksi_pdf = ui.button("⇩ PDF").clicked();
                    aksi_png = ui.button("⇩ PNG").clicked();
                    if ui.button("Pas").on_hover_text("Pandangan pas ke data, skala tetap dikosongkan").clicked() {
                        self.ly.v = None;
                        self.ly.k0 = None;
                        self.ly.o.v.insert("flsk".into(), String::new());
                    }
                    if ui.selectable_label(self.ly.besar, "⛶ Besar").on_hover_text("Pratinjau besar: sembunyikan opsi (klik lagi untuk kembali)").clicked() {
                        self.ly.besar = !self.ly.besar;
                    }
                });
            });
            if !self.ly.pesan.is_empty() {
                ui.label(RichText::new(&self.ly.pesan).small().color(crate::tema::jelas(Color32::from_rgb(0x2b, 0x8a, 0x3e))));
            }
            if !self.ly.besar {
                aksi_logo = self.ly_opsi(ui);
            }
            self.ly_render(ui.ctx());
            self.ly_pratinjau(ui);
        });
        if !buka {
            self.ly.buka = false;
            self.ly.seret = None;
            self.ly.gambar = false;
        }
        if aksi_logo {
            self.ly_logo();
        }
        if aksi_png {
            self.ly_ekspor(false);
        }
        if aksi_pdf {
            self.ly_ekspor(true);
        }
    }

    /// panel pengaturan; true = minta pilih logo
    fn ly_opsi(&mut self, ui: &mut egui::Ui) -> bool {
        let mut logo = false;
        let o = &mut self.ly.o;
        let mut kertas_ubah = false;
        ui.horizontal_wrapped(|ui| {
            ui.label("Kertas");
            let cur = o.kertas().to_string();
            egui::ComboBox::from_id_salt("ly-pap").selected_text(match cur.as_str() { "A4P" => "A4 potret", "A3L" => "A3 lanskap", "A3P" => "A3 potret", _ => "A4 lanskap" }).show_ui(ui, |ui| {
                for (k, t) in [("A4L", "A4 lanskap"), ("A4P", "A4 potret"), ("A3L", "A3 lanskap"), ("A3P", "A3 potret")] {
                    if ui.selectable_label(cur == k, t).clicked() && cur != k {
                        o.v.insert("flpap".into(), k.into());
                        kertas_ubah = true;
                    }
                }
            });
            for (k, t, w, h) in [("flt", "Judul", 300.0, ""), ("flsub", "Subjudul / lokasi", 220.0, ""), ("fla", "Dibuat oleh", 140.0, ""), ("flsk", "Skala tetap 1 :", 90.0, "kosong = pas"), ("flki", "Interval kontur (m)", 50.0, "")] {
                ui.label(t);
                ui.add(egui::TextEdit::singleline(o.v.entry(k.into()).or_default()).desired_width(w).hint_text(h));
            }
        });
        if kertas_ubah {
            self.ly.v = None;
            self.ly.k0 = None;
        }
        let o = &mut self.ly.o;
        ui.horizontal_wrapped(|ui| {
            for (k, t, _) in ly::LAPIS {
                let mut b = o.on(k);
                let tip = match k {
                    "tstr" => "Garis string topografi asli (crest / toe hasil survei)",
                    "str2" => "Jejak bidang struktur terdaftar & usulan pada topografi",
                    "wft" => "Garis tengah singkapan wireframe di topografi (tengah antara kontak atas & bawah)",
                    "wfp" => "Proyeksi wireframe ke bidang peta (arsir tipis)",
                    _ => "",
                };
                let r = ui.checkbox(&mut b, t);
                if !tip.is_empty() {
                    r.on_hover_text(tip);
                }
                o.k.insert(k.into(), b);
                if k == "bor" {
                    ui.label("Jejak");
                    let bw = o.s("flxbw").to_string();
                    egui::ComboBox::from_id_salt("ly-bw").selected_text(if bw == "abu" { "abu-abu" } else { "warna kadar" }).show_ui(ui, |ui| {
                        for (v, tt) in [("kadar", "warna kadar (unsur aktif)"), ("abu", "abu-abu")] {
                            if ui.selectable_label(bw == v, tt).clicked() {
                                o.v.insert("flxbw".into(), v.into());
                            }
                        }
                    });
                    ui.label("tebal");
                    let bt = o.s("flxbt").to_string();
                    egui::ComboBox::from_id_salt("ly-bt").selected_text(match bt.as_str() { "1" => "tipis", "3" => "tebal", _ => "sedang" }).show_ui(ui, |ui| {
                        for (v, tt) in [("1", "tipis"), ("2", "sedang"), ("3", "tebal")] {
                            if ui.selectable_label(bt == v, tt).clicked() {
                                o.v.insert("flxbt".into(), v.into());
                            }
                        }
                    });
                }
            }
            for (k, t) in [("flfl", "Label fitur"), ("flsid", "Label Sample_ID + Au"), ("flpid", "ID pick-up"), ("flau", "Legenda kelas Au")] {
                let mut b = o.c(k);
                ui.checkbox(&mut b, t);
                o.c.insert(k.into(), b);
            }
        });
        let mut det_tambah = false;
        let mut det_hapus = false;
        let mut pos_rst = false;
        egui::CollapsingHeader::new("Inset, grid & elemen peta").id_salt("ly-inset").show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                for (k, t) in [("flxlok", "Inset lokasi"), ("flxltp", "Topografi di inset")] {
                    let mut b = o.c(k);
                    ui.checkbox(&mut b, t);
                    o.c.insert(k.into(), b);
                }
                combo(ui, o, "flxlokp", "Letak", &[("dock", "Kolom legenda"), ("map", "Di dalam peta (bisa diseret)")]);
                combo(ui, o, "flxlokx", "Cakupan", &[("all", "Seluruh data"), ("topo", "Topografi saja")]);
            });
            ui.horizontal_wrapped(|ui| {
                let t = if self.ly.gambar { "Seret di peta… (Esc = batal)" } else { "+ Gambar kotak detail" };
                det_tambah = ui.selectable_label(self.ly.gambar, t).on_hover_text("Seret kotak di peta; area itu diperbesar jadi inset detail (maks. 3)").clicked();
                det_hapus = ui.button("Hapus kotak terakhir").clicked();
                ui.label(RichText::new(if o.det.is_empty() { "belum ada kotak detail".to_string() } else { format!("{} kotak detail", o.det.len()) }).small().color(Color32::GRAY));
                combo(ui, o, "flxdf", "Pembesaran", &[("2", "2×"), ("3", "3×"), ("4", "4×"), ("5", "5×"), ("6", "6×"), ("8", "8×"), ("10", "10×")]);
                let mut b = o.c("flxdid");
                ui.checkbox(&mut b, "Hole ID di inset detail");
                o.c.insert("flxdid".into(), b);
            });
            ui.horizontal_wrapped(|ui| {
                ui.label("Grid (m, kosong = otomatis)");
                ui.add(egui::TextEdit::singleline(o.v.entry("flxgs".into()).or_default()).desired_width(70.0));
                combo(ui, o, "flxgt", "Gaya grid", &[("line", "Garis"), ("cross", "Tanda +"), ("edge", "Tepi saja")]);
                for (k, t) in [("flxnor", "Arah utara"), ("flxbar", "Batang skala")] {
                    let mut b = o.c(k);
                    ui.checkbox(&mut b, t);
                    o.c.insert(k.into(), b);
                }
                pos_rst = ui.button("Kembalikan posisi").on_hover_text("Inset kembali ke posisi bawaan").clicked();
            });
        });
        egui::CollapsingHeader::new("Kop peta").id_salt("ly-kop").show(ui, |ui| {
            egui::Grid::new("ly-kop-g").num_columns(6).spacing([10.0, 4.0]).show(ui, |ui| {
                let f = [("flxco", "Perusahaan / site", ""), ("flxpr", "Proyek", ""), ("flxck", "Diperiksa oleh", ""), ("flxap", "Disetujui oleh", ""), ("flxno", "No. lembar", "mis. 01 / 06"), ("flxrv", "Revisi", ""), ("flxcs", "Sistem koordinat", "mis. UTM zona … / grid lokal"), ("flxsr", "Sumber data", ""), ("flxdt", "Tanggal (kosong = hari ini)", "")];
                for (i, (k, t, h)) in f.iter().enumerate() {
                    ui.label(*t);
                    ui.add(egui::TextEdit::singleline(o.v.entry((*k).into()).or_default()).desired_width(150.0).hint_text(*h));
                    if i % 3 == 2 {
                        ui.end_row();
                    }
                }
            });
            ui.horizontal(|ui| {
                logo = ui.button("Pilih logo…").clicked();
                if o.logo.is_some() && ui.button("Hapus logo").clicked() {
                    o.logo = None;
                }
                ui.label(RichText::new(if o.logo.is_some() { "logo terpasang" } else { "tanpa logo" }).small().color(Color32::GRAY));
            });
        });
        if det_tambah {
            self.ly.gambar = !self.ly.gambar;
        }
        if det_hapus {
            if let Some(_) = self.ly.o.det.pop() {
                let n = self.ly.o.det.len();
                self.ly.o.pos.remove(&format!("det{n}"));
            }
        }
        if pos_rst {
            self.ly.o.pos.clear();
        }
        logo
    }

    fn ly_pratinjau(&mut self, ui: &mut egui::Ui) {
        let (Some(tex), Some(lb)) = (&self.ly.tex, &self.ly.lb) else { return };
        let av = ui.available_size();
        let sk = (av.x / lb.w as f32).min((av.y.max(240.0)) / lb.h as f32).max(0.05);
        let sz = egui::vec2(lb.w as f32 * sk, lb.h as f32 * sk);
        let (r, resp) = ui.allocate_exact_size(sz, Sense::click_and_drag());
        let p = ui.painter_at(r);
        p.image(tex.id(), r, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
        let f = lb.w as f64 / r.width() as f64;
        let ke = |q: Pos2| (((q.x - r.left()) as f64) * f, ((q.y - r.top()) as f64) * f);
        let ke_layar = |x: f64, y: f64| Pos2::new(r.left() + (x / f) as f32, r.top() + (y / f) as f32);
        let [m, mw, mh, u] = lb.geo;
        let pegang = |h: &ly::Hit, sy: f64| h.h <= 80.0 * u || sy <= h.y + 26.0 * u;
        let hit_at = |sx: f64, sy: f64| lb.hit.iter().rev().find(|q| sx >= q.x && sx <= q.x + q.w && sy >= q.y && sy <= q.y + q.h && pegang(q, sy)).cloned();
        if ui.input(|i| i.key_pressed(egui::Key::Escape)) && self.ly.gambar {
            self.ly.gambar = false;
            self.ly.seret = None;
        }
        // zoom
        if resp.hovered() {
            let dy = ui.input(|i| i.smooth_scroll_delta.y);
            if dy != 0.0 {
                if let Some(v) = &mut self.ly.v {
                    v.k *= if dy > 0.0 { 1.2 } else { 1.0 / 1.2 };
                    self.ly.o.v.insert("flsk".into(), String::new());
                }
            }
        }
        let pos = resp.interact_pointer_pos().or(resp.hover_pos());
        if resp.drag_started() {
            if let Some(q) = ui.input(|i| i.pointer.press_origin()) {
                let (sx, sy) = ke(q);
                if self.ly.gambar {
                    if sx >= m && sx <= m + mw && sy >= m && sy <= m + mh {
                        self.ly.seret = Some(Seret::Kotak { x0: sx, y0: sy, x1: sx, y1: sy });
                    }
                } else if let Some(h) = hit_at(sx, sy) {
                    self.ly.seret = Some(Seret::Pindah { id: h.id.clone(), ox: sx - h.x, oy: sy - h.y, x: h.x, y: h.y, w: h.w, h: h.h, mv: false });
                } else if let Some(v) = self.ly.v {
                    self.ly.seret = Some(Seret::Geser { v0: v, p0: q });
                }
            }
        }
        if resp.dragged() {
            if let Some(q) = pos {
                let (sx, sy) = ke(q);
                match &mut self.ly.seret {
                    Some(Seret::Kotak { x1, y1, .. }) => {
                        *x1 = sx.clamp(m, m + mw);
                        *y1 = sy.clamp(m, m + mh);
                    }
                    Some(Seret::Pindah { ox, oy, x, y, w, h, mv, .. }) => {
                        let nx = (sx - *ox).clamp(m, (m + mw - *w).max(m));
                        let ny = (sy - *oy).clamp(m, (m + mh - *h).max(m));
                        if (nx - *x).abs() + (ny - *y).abs() > 2.0 {
                            *mv = true;
                        }
                        *x = nx;
                        *y = ny;
                    }
                    Some(Seret::Geser { v0, p0 }) => {
                        let (dx, dy) = (((q.x - p0.x) as f64) * f, ((q.y - p0.y) as f64) * f);
                        self.ly.v = Some(Pandang { cx: v0.cx - dx / v0.k, cy: v0.cy + dy / v0.k, k: v0.k });
                    }
                    None => {}
                }
            }
        }
        // garis bantu seret
        match &self.ly.seret {
            Some(Seret::Kotak { x0, y0, x1, y1 }) => {
                let rr = Rect::from_two_pos(ke_layar(*x0, *y0), ke_layar(*x1, *y1));
                p.rect_filled(rr, 0.0, Color32::from_rgba_unmultiplied(74, 20, 140, 26));
                p.rect_stroke(rr, 0.0, egui::Stroke::new(2.0, Color32::from_rgb(0x4a, 0x14, 0x8c)), egui::StrokeKind::Middle);
            }
            Some(Seret::Pindah { x, y, w, h, .. }) => {
                let rr = Rect::from_min_max(ke_layar(*x, *y), ke_layar(x + w, y + h));
                p.rect_filled(rr, 0.0, Color32::from_rgba_unmultiplied(21, 87, 192, 26));
                p.rect_stroke(rr, 0.0, egui::Stroke::new(2.0, Color32::from_rgb(0x15, 0x57, 0xc0)), egui::StrokeKind::Middle);
            }
            _ => {}
        }
        if resp.drag_stopped() {
            match self.ly.seret.take() {
                Some(Seret::Pindah { id, x, y, mv, .. }) if mv => {
                    self.ly.o.pos.insert(id, [(x - m) / mw, (y - m) / mh]);
                }
                Some(Seret::Kotak { x0, y0, x1, y1 }) => {
                    self.ly.gambar = false;
                    let (w, h) = ((x1 - x0).abs(), (y1 - y0).abs());
                    if let Some(v) = self.ly.v {
                        if w > 10.0 * u && h > 10.0 * u {
                            let e = |s: f64| v.cx + (s - (m + mw / 2.0)) / v.k;
                            let n = |s: f64| v.cy - (s - (m + mh / 2.0)) / v.k;
                            if self.ly.o.det.len() >= 3 {
                                self.ly.o.det.pop();
                            }
                            self.ly.o.det.push([e(x0.min(x1)), e(x0.max(x1)), n(y0.max(y1)), n(y0.min(y1))]);
                            let i = self.ly.o.det.len() - 1;
                            self.ly.o.pos.remove(&format!("det{i}"));
                        }
                    }
                }
                _ => {}
            }
        }
        if resp.double_clicked() {
            if let Some(q) = pos {
                let (sx, sy) = ke(q);
                if let Some(h) = hit_at(sx, sy) {
                    self.ly.o.pos.remove(&h.id);
                }
            }
        }
        // kursor
        if let Some(q) = resp.hover_pos() {
            let (sx, sy) = ke(q);
            let c = if self.ly.gambar {
                egui::CursorIcon::Crosshair
            } else if hit_at(sx, sy).is_some() {
                egui::CursorIcon::Move
            } else if self.ly.seret.is_some() {
                egui::CursorIcon::Grabbing
            } else {
                egui::CursorIcon::Grab
            };
            ui.ctx().set_cursor_icon(c);
            if let Some(h) = hit_at(sx, sy) {
                if self.ly.seret.is_none() {
                    let rr = Rect::from_min_max(ke_layar(h.x, h.y), ke_layar(h.x + h.w, h.y + h.h));
                    p.rect_stroke(rr, 0.0, egui::Stroke::new(2.0, Color32::from_rgb(0x15, 0x57, 0xc0)), egui::StrokeKind::Middle);
                }
            }
        }
        if lb.leg_pot {
            ui.label(RichText::new("Legenda terpotong: kurangi lapisan atau pakai kertas lebih besar.").small().color(crate::tema::jelas(Color32::from_rgb(0xb3, 0x5c, 0x00))));
        }
    }
}

fn combo(ui: &mut egui::Ui, o: &mut Opsi, k: &str, label: &str, pil: &[(&str, &str)]) {
    ui.label(label);
    let cur = o.s(k).to_string();
    let teks = pil.iter().find(|x| x.0 == cur).map(|x| x.1).unwrap_or(pil[0].1);
    egui::ComboBox::from_id_salt(("ly", k)).selected_text(teks).show_ui(ui, |ui| {
        for (v, t) in pil {
            if ui.selectable_label(cur == *v, *t).clicked() {
                o.v.insert(k.into(), (*v).into());
            }
        }
    });
}

#[cfg(test)]
mod uji {
    #[test]
    fn ufmt_id() {
        assert_eq!(super::ufmt(0.5), "0,5");
        assert_eq!(super::ufmt(1234.0), "1.230");
        assert_eq!(super::ufmt(0.123456), "0,123");
        assert_eq!(super::ufmt(3.0), "3");
    }
}
