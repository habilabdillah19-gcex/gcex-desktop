//! Sesi aplikasi (tanpa UI): parameter, berkas masukan, wilayah, model, hasil, NPV, proyek `.owproj`, ekspor.
//! Port alur HTML (`bangunModel`, `siapkanModel`, `jalankanOptimasi`, `muatWilayahStr`, `tebakPeta`, ekspor*). UI egui hanya memanggil modul ini.
use crate::bor::{muat_bor, BorHasil, BorPar, Lubang};
use crate::buat::*;
use crate::ekspor::*;
use crate::mdl::mdl_ke_tabel;
use crate::model::Grid;
use crate::npv::*;
use crate::optim::{self, Keluaran};
use crate::owproj::*;
use crate::param::Param;
use crate::permukaan::{raster_permukaan, GridXY};
use crate::skema::{self, Grup};
use crate::strdtm::{read_dtm, read_str, Solid};
use crate::tabel::baca_csv;
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;
use std::path::Path;

#[derive(Debug, Clone, Default)]
pub struct Berkas {
    pub nama: String,
    pub files: Vec<(String, Vec<u8>)>,
    pub teks: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Jenis { Info, Jalan, Galat }

#[derive(Debug, Clone)]
pub struct Hasil { pub k: Keluaran, pub param: Map<String, Value>, pub detik: f64 }

/// Masukan mesin yang berdiri sendiri (dapat dipindah ke thread).
pub struct Tugas { pub g: Grid, pub p: Param, pub pm: Map<String, Value>, pub wil: Option<Vec<u8>> }

pub struct Sesi {
    pub skema: Vec<Grup>,
    pub nilai: Map<String, Value>,
    pub berkas: BTreeMap<String, Berkas>,
    pub wilayah: Option<Value>,
    pub model: Option<Grid>,
    pub model_valid: bool,
    pub lubang: Vec<Lubang>,
    pub sampel: Vec<f64>,
    pub hasil: Option<Hasil>,
    pub shell_pilih: i64,
    pub npv: Option<Vec<NpvShell>>,
    pub kasus_sens: bool,
    pub log: Vec<(String, Option<String>)>,
    pub status: (String, Jenis),
    pub csv_bm: Option<(Vec<String>, Vec<Vec<f64>>)>,
    pub kotor: bool,
}

pub const SAT_HARGA: [(&str, f64); 4] = [("oz", 31.1035), ("g", 1.0), ("lb", 453.59237), ("t", 1e6)];
pub fn per_gram(sat: &str) -> f64 { SAT_HARGA.iter().find(|s| s.0 == sat).map_or(1.0, |s| s.1) }

static ANGKA_EN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// Format angka mengikuti bahasa antarmuka (HTML: `toLocaleString(LOKAL())`, en-US / id-ID). Diatur App tiap bingkai.
pub fn set_angka_en(en: bool) { ANGKA_EN.store(en, std::sync::atomic::Ordering::Relaxed); }

/// Angka dengan pemisah bahasa aktif (Indonesia: 1.234,5; Inggris: 1,234.5).
pub fn fmt_id(v: f64, d: usize) -> String { fmt_angka(v, d, ANGKA_EN.load(std::sync::atomic::Ordering::Relaxed)) }

pub fn fmt_angka(v: f64, d: usize, en: bool) -> String {
    // `toLocaleString`: id-ID ribuan titik, desimal koma; en-US sebaliknya; dibulatkan ke d desimal.
    let (pr, pd) = if en { (',', '.') } else { ('.', ',') };
    let s = fmt_fixed(v, d);
    let (neg, s) = match s.strip_prefix('-') { Some(r) => (true, r.to_string()), None => (false, s) };
    let (ent, des) = match s.split_once('.') { Some((a, b)) => (a.to_string(), Some(b.to_string())), None => (s.clone(), None) };
    let mut o = String::new();
    for (i, ch) in ent.chars().enumerate() { if i > 0 && (ent.len() - i) % 3 == 0 { o.push(pr); } o.push(ch); }
    if let Some(b) = des { o.push(pd); o.push_str(&b); }
    if neg { format!("-{o}") } else { o }
}

fn dalam_poligon(p: &[[f64; 2]], x: f64, y: f64) -> bool {
    let mut d = false;
    let mut b = p.len() - 1;
    for a in 0..p.len() {
        let ([xa, ya], [xb, yb]) = (p[a], p[b]);
        if (ya > y) != (yb > y) && x < (xb - xa) * (y - ya) / (yb - ya) + xa { d = !d; }
        b = a;
    }
    d
}

impl Sesi {
    pub fn baru() -> Sesi {
        let sk = skema::muat();
        let nilai = skema::nilai_bawaan(&sk);
        Sesi { skema: sk, nilai, berkas: BTreeMap::new(), wilayah: None, model: None, model_valid: false, lubang: vec![], sampel: vec![], hasil: None, shell_pilih: -1,
            npv: None, kasus_sens: true, log: vec![], status: ("Siap.".into(), Jenis::Info), csv_bm: None, kotor: false }
    }
    pub fn catat(&mut self, t: impl Into<String>) { self.log.push((t.into(), None)); }
    pub fn catat_dwi(&mut self, id: impl Into<String>, en: impl Into<String>) { self.log.push((id.into(), Some(en.into()))); }
    pub fn set_status(&mut self, t: impl Into<String>, j: Jenis) { self.status = (t.into(), j); }
    pub fn model_kotor(&mut self) { self.model_valid = false; }
    pub fn nama_proyek(&self) -> String { let n = self.nilai.get("namaProyek").and_then(|v| v.as_str()).unwrap_or("").trim().to_string(); if n.is_empty() { "Proyek baru".into() } else { n } }
    pub fn n(&self) -> Nilai { Nilai(Value::Object(self.nilai.clone())) }
    pub fn f(&self, k: &str) -> f64 { self.n().f(k) }
    pub fn s(&self, k: &str) -> String { self.n().s(k) }

    /// Proyek baru: semua kembali ke bawaan.
    pub fn reset(&mut self) { let sk = std::mem::take(&mut self.skema); *self = Sesi::baru(); self.skema = sk; }

    /// Terapkan perubahan butir `pilih`: pastikan nilai berada di antara opsi yang tersedia (seperti `bangunFormulir`).
    pub fn rapikan_pilihan(&mut self) {
        let sk = self.skema.clone();
        for g in &sk { for it in &g.item { if it.tipe == "pilih" {
            let o = it.opsi_untuk(&self.nilai);
            let cur = self.nilai.get(&it.id).and_then(|v| v.as_str()).unwrap_or("").to_string();
            if !o.iter().any(|x| x[0] == cur) { if let Some(f) = o.first() { self.nilai.insert(it.id.clone(), Value::String(f[0].clone())); } }
        } } }
    }

    // ---------- berkas masukan ----------
    pub fn set_berkas(&mut self, id: &str, files: Vec<(String, Vec<u8>)>) -> Result<(), String> {
        if files.is_empty() { return Ok(()); }
        let multi = self.skema.iter().flat_map(|g| g.item.iter()).any(|b| b.id == id && b.tipe == "berkas-multi");
        if id == "csvBM" && files[0].0.to_lowercase().ends_with(".mdl") {
            let (nm, u) = (&files[0].0, &files[0].1);
            let t = mdl_ke_tabel(u, nm, 2_000_000)?;
            self.berkas.insert(id.into(), Berkas { nama: nm.clone(), files: vec![(format!("{nm}.csv"), t.teks.clone().into_bytes())], teks: Some(t.teks.clone()) });
            let blok = t.blok.iter().map(|v| format!("{v}")).collect::<Vec<_>>().join("×");
            self.catat_dwi(format!(".mdl block model dibaca: {} blok → {} sel beraturan {blok} m{}; atribut: {}.", fmt_id(t.n_sumber as f64, 0), fmt_id(t.n as f64, 0), if t.sub { " (sub-blok diseragamkan)" } else { "" }, if t.atribut.is_empty() { "-".into() } else { t.atribut.join(", ") }),
                format!(".mdl block model read: {} blocks → {} regular cells {blok} m{}; attributes: {}.", fmt_id(t.n_sumber as f64, 0), fmt_id(t.n as f64, 0), if t.sub { " (sub-blocks unified)" } else { "" }, if t.atribut.is_empty() { "-".into() } else { t.atribut.join(", ") }));
            if !t.warn.is_empty() { self.catat(t.warn.clone()); }
            self.csv_bm = Some(baca_csv(&t.teks));
            self.tebak_peta();
            self.set_status("Block model .mdl siap. Pilih kolom kadar, lalu jalankan optimasi.", Jenis::Info);
        } else {
            let nama = files.iter().map(|f| f.0.clone()).collect::<Vec<_>>().join(", ");
            let teks = if multi { None } else { Some(String::from_utf8_lossy(&files[0].1).into_owned()) };
            self.berkas.insert(id.into(), Berkas { nama, files: files.clone(), teks: teks.clone() });
            if id == "csvBM" { self.csv_bm = Some(baca_csv(teks.as_deref().unwrap_or(""))); self.tebak_peta(); }
            if id == "strWilayah" { if let Err(e) = self.muat_wilayah_str(&files[0].0, &files[0].1) { self.set_status(e, Jenis::Galat); } }
        }
        let nm = self.berkas[id].nama.clone();
        self.catat(format!("Berkas dimuat: {nm}."));
        if id != "strWilayah" { self.model_kotor(); }
        Ok(())
    }
    pub fn hapus_berkas(&mut self, id: &str) { self.berkas.remove(id); if id == "csvBM" { self.csv_bm = None; } self.model_kotor(); }

    pub fn tebak_peta(&mut self) {
        let Some((kol, _)) = &self.csv_bm else { return };
        let cari = |re: &str| -> String { let r = regex::RegexBuilder::new(re).case_insensitive(true).build().unwrap(); kol.iter().position(|c| r.is_match(c.trim())).map_or(String::new(), |i| i.to_string()) };
        let or = |a: String, b: &str| if a.is_empty() { b.to_string() } else { a };
        let peta = json!({
            "x": or(cari(r"^(x|xc|x_?centre|x_?center|east|easting|xm?)$"), "0"),
            "y": or(cari(r"^(y|yc|y_?centre|y_?center|north|northing|ym?)$"), "1"),
            "z": or(cari(r"^(z|zc|z_?centre|z_?center|rl|elev|elevation|zm?)$"), "2"),
            "kadar": or(cari(r"^(au|cu|ag|grade|kadar|au_?ppm|au_?gpt|cu_?pct)"), "3"),
            "dens": cari(r"^(dens|density|sg|densitas|bd)"), "frac": cari(r"^(frac|fraksi|ore_?frac|prop)") });
        self.nilai.insert("peta".into(), peta);
    }

    pub fn muat_wilayah_str(&mut self, nama: &str, u: &[u8]) -> Result<(), String> {
        let segs = read_str(u, true)?;
        if segs.is_empty() { return Err("Poligon wilayah: tidak ada string di berkas STR.".into()); }
        let luas = |p: &[[f64; 2]]| { let mut a = 0.0; let mut j = p.len() - 1; for i in 0..p.len() { a += (p[j][0] + p[i][0]) * (p[j][1] - p[i][1]); j = i; } (a / 2.0).abs() };
        let mut best: Vec<[f64; 2]> = segs[0].pts.iter().map(|p| [p[0], p[1]]).collect();
        for g in &segs { let q: Vec<[f64; 2]> = g.pts.iter().map(|p| [p[0], p[1]]).collect(); if !q.is_empty() && luas(&q) > luas(&best) { best = q; } }
        if best.len() < 3 { return Err("Poligon wilayah butuh minimal 3 titik.".into()); }
        let a = luas(&best);
        self.catat(format!("Wilayah dari {nama}: poligon {} titik, luas {} m².", best.len(), fmt_id(a, 0)));
        self.wilayah = Some(json!({ "P": best, "nama": nama }));
        Ok(())
    }
    pub fn set_wilayah_poligon(&mut self, p: Vec<[f64; 2]>) -> Result<(), String> {
        if p.len() < 3 { return Err(format!("Poligon butuh minimal 3 titik (baru {}). Tambah titik atau Esc untuk batal.", p.len())); }
        let a = (0..p.len()).fold(0.0, |a, i| { let [x, y] = p[i]; let [u, v] = p[(i + 1) % p.len()]; a + x * v - u * y }).abs() / 2.0;
        if a <= 0.0 { return Err("Poligon tidak punya luas (titik segaris).".into()); }
        let r3 = |v: f64| fmt_fixed(v, 3).parse::<f64>().unwrap();
        self.wilayah = Some(json!({ "P": p.iter().map(|q| [r3(q[0]), r3(q[1])]).collect::<Vec<_>>(), "nama": "digitasi" }));
        self.catat(format!("Wilayah dari digitasi: poligon {} titik, luas {} m².", p.len(), fmt_id(a, 0)));
        self.set_status(format!("Wilayah poligon digitasi: {} titik, {} m².", p.len(), fmt_id(a, 0)), Jenis::Info);
        Ok(())
    }
    pub fn set_wilayah_persegi(&mut self, x1: f64, x2: f64, y1: f64, y2: f64) {
        let (xa, xb, ya, yb) = (x1.min(x2), x1.max(x2), y1.min(y2), y1.max(y2));
        self.wilayah = Some(json!({ "x1": xa, "x2": xb, "y1": ya, "y2": yb }));
        self.catat(format!("Wilayah: X {} – {}, Y {} – {}.", fmt_id(xa, 0), fmt_id(xb, 0), fmt_id(ya, 0), fmt_id(yb, 0)));
    }
    pub fn hapus_wilayah(&mut self) { self.wilayah = None; }
    pub fn poligon_wilayah(&self) -> Option<Vec<[f64; 2]>> {
        let w = self.wilayah.as_ref()?;
        if let Some(a) = w["P"].as_array() { return Some(a.iter().map(|p| [p[0].as_f64().unwrap_or(0.0), p[1].as_f64().unwrap_or(0.0)]).collect()); }
        let g = |k: &str| w[k].as_f64();
        Some(vec![[g("x1")?, g("y1")?], [g("x2")?, g("y1")?], [g("x2")?, g("y2")?], [g("x1")?, g("y2")?]])
    }
    pub fn bbox_wilayah(&self) -> Option<Bbox> {
        let p = self.poligon_wilayah()?;
        if p.is_empty() { return None; }
        let (mut a, mut b, mut c, mut d) = (f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY);
        for q in &p { a = a.min(q[0]); b = b.max(q[0]); c = c.min(q[1]); d = d.max(q[1]); }
        Some(Bbox { x1: a, x2: b, y1: c, y2: d })
    }
    pub fn mask_wilayah(&self, m: &Grid) -> Option<Vec<u8>> {
        let p = self.poligon_wilayah()?;
        let w = self.wilayah.as_ref()?;
        let mut o = vec![0u8; m.nx * m.ny];
        let persegi = w["P"].is_null();
        let b = self.bbox_wilayah()?;
        for j in 0..m.ny { for i in 0..m.nx {
            let (x, y) = (m.x0 + (i as f64 + 0.5) * m.dx, m.y0 + (j as f64 + 0.5) * m.dy);
            let dalam = if persegi { x >= b.x1 && x <= b.x2 && y >= b.y1 && y <= b.y2 } else { dalam_poligon(&p, x, y) };
            if dalam { o[i + m.nx * j] = 1; }
        } }
        Some(o)
    }

    // ---------- pembentukan model ----------
    fn muat_solid(&self, id: &str, apa: &str) -> Result<Vec<Solid>, String> {
        let Some(b) = self.berkas.get(id) else { return Ok(vec![]) };
        if b.files.is_empty() { return Ok(vec![]); }
        let strs: Vec<(String, Vec<u8>)> = b.files.iter().filter(|f| f.0.to_lowercase().ends_with(".str")).cloned().collect();
        let dtms: Vec<&(String, Vec<u8>)> = b.files.iter().filter(|f| f.0.to_lowercase().ends_with(".dtm")).collect();
        if dtms.is_empty() { return Err(format!("{apa}: pilih berkas .dtm bersama .str pasangannya.")); }
        dtms.iter().map(|d| read_dtm(&d.1, &d.0, &strs, true)).collect()
    }

    /// Pratinjau berkas yang sudah dimuat sebelum block model dibangun: grid tampilan (tanpa kadar) seluas data + bor.
    pub fn pratinjau(&self) -> Option<(Grid, Vec<Lubang>, Vec<f64>)> {
        let topo = if self.s("modeTopo") == "dtm" { self.permukaan("dtmTopo") } else { vec![] };
        let pit = if self.s("modePit") == "dtm" { self.permukaan("dtmPit") } else { vec![] };
        let (mut lubang, mut sampel) = (vec![], vec![]);
        if self.s("sumber") == "proyek" {
            for set in ["GC", "EXP"] {
                let t = |j: &str| self.berkas.get(&format!("{j}{set}")).and_then(|b| b.teks.clone());
                if let Ok(Some(b)) = muat_bor(set, t("collar").as_deref(), t("survey").as_deref(), t("assay").as_deref(), &self.bor_par()) { lubang.extend(b.lubang); sampel.extend(b.sampel); }
            }
        }
        let wf = self.wireframe();
        let (mut a, mut b) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
        // topografi sudah menutup area kerja: bor / vein di luarnya tidak melebarkan tampilan
        if !topo.is_empty() { for p in topo.iter().flat_map(|s| s.v.chunks_exact(3)) { for i in 0..3 { a[i] = a[i].min(p[i]); b[i] = b[i].max(p[i]); } } }
        let batas = (!topo.is_empty()).then_some((a, b));
        for p in topo.iter().chain(&pit).chain(wf.iter().map(|w| &w.1)).flat_map(|s| s.v.chunks_exact(3)).chain(sampel.chunks_exact(4)) { for i in 0..3 { if p[i].is_finite() { a[i] = a[i].min(p[i]); b[i] = b[i].max(p[i]); } } }
        if let Some((p, q)) = batas { for i in 0..2 { (a[i], b[i]) = (p[i], q[i]); } }
        if !(b[0] > a[0] && b[1] > a[1]) { return None; }
        let d = (b[0] - a[0]).max(b[1] - a[1]) / 200.0;
        let (nx, ny) = (((b[0] - a[0]) / d).ceil() as usize, ((b[1] - a[1]) / d).ceil() as usize);
        let g = GridXY { nx, ny, x0: a[0], y0: a[1], dx: d, dy: d };
        let raster = |s: &[Solid]| raster_permukaan(&g, &s.iter().map(|x| (&x.v[..], &x.t[..])).collect::<Vec<_>>());
        let t = if topo.is_empty() { vec![f64::NAN; nx * ny] } else { raster(&topo) };
        let p = (!pit.is_empty()).then(|| raster(&pit).iter().zip(&t).map(|(p, t)| if p.is_nan() { *t } else { p.min(*t) }).collect());
        Some((Grid { nx, ny, nz: 1, dx: d, dy: d, dz: (b[2] - a[2]).max(1.0), x0: a[0], y0: a[1], z0: a[2], grade: vec![0.0; nx * ny], topo: t, pit: p, ..Default::default() }, lubang, sampel))
    }
    fn bor_par(&self) -> BorPar {
        let p = self.n();
        BorPar { kolom_kadar: p.s("kolomKadar"), konvensi_dip: p.s("konvensiDip"), komposit: p.s("komposit"), panjang_komposit: p.f("panjangKomposit"), sisa_komposit: p.f("sisaKomposit"), vein_aktif: p.s("veinAktif") == "ya", cutoff_vein: p.f("cutoffVein") }
    }

    /// Permukaan DTM termuat (`dtmTopo` / `dtmPit`) untuk tampilan; kosong bila tidak terbaca.
    pub fn permukaan(&self, id: &str) -> Vec<Solid> { self.muat_solid(id, id).unwrap_or_default() }

    /// Wireframe GC / EXP termuat (untuk tampilan 3D): (jenis, solid). Berkas yang tidak terbaca dilewati.
    pub fn wireframe(&self) -> Vec<(&'static str, Solid)> {
        let mut o = vec![];
        for (id, j) in [("wfGC", "GC"), ("wfEXP", "EXP")] { if let Ok(v) = self.muat_solid(id, j) { o.extend(v.into_iter().map(|x| (j, x))); } }
        o
    }

    pub fn bangun_model(&mut self, progres: &dyn Fn(&str, f64)) -> Result<(), String> {
        let p = self.n();
        let sumber = p.s("sumber");
        let mut log: Vec<String> = vec![];
        let (mut m, dari_proyek) = match sumber.as_str() {
            "sintetis" => (model_sintetis(&p), false),
            "csv" => {
                let Some((_, baris)) = &self.csv_bm else { return Err("Pilih berkas CSV block model.".into()) };
                let peta = &self.nilai["peta"];
                let pt = |k: &str| -> Option<usize> { let s = peta[k].as_str().unwrap_or(""); if s.is_empty() { None } else { s.parse().ok() } };
                let (Some(x), Some(y), Some(z), Some(kd)) = (pt("x"), pt("y"), pt("z"), pt("kadar")) else { return Err("Kolom X, Y, Z, dan kadar wajib dipilih.".into()) };
                let pk = PetaKolom { x, y, z, kadar: kd, dens: pt("dens"), frac: pt("frac") };
                let (m, info) = model_dari_csv(&p, baris, &pk, self.bbox_wilayah(), &p.s("modeTopo"))?;
                if !info.is_empty() { log.push(info); }
                (m, false)
            }
            _ => {
                let bp = self.bor_par();
                let bor = |set: &str| -> Result<Option<BorHasil>, String> {
                    let t = |j: &str| self.berkas.get(&format!("{j}{set}")).and_then(|b| b.teks.clone());
                    let (c, s, a) = (t("collar"), t("survey"), t("assay"));
                    muat_bor(set, c.as_deref(), s.as_deref(), a.as_deref(), &bp)
                };
                let (gc, ex) = (bor("GC")?, bor("EXP")?);
                let wf_gc = self.muat_solid("wfGC", "Wireframe GC")?;
                let wf_exp = self.muat_solid("wfEXP", "Wireframe EXP")?;
                let topo = if p.s("modeTopo") == "dtm" { Some(self.muat_solid("dtmTopo", "Surface topografi")?) } else { None };
                let koridor = if p.s("veinAktif") == "ya" {
                    let Some(b) = self.berkas.get("strKoridor") else { return Err("Vein konseptual: pilih polyline STR garis tengah koridor.".into()) };
                    let segs = read_str(&b.files[0].1, true)?;
                    let pj = |g: &[[f64; 3]]| g.windows(2).map(|w| (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1])).sum::<f64>();
                    let mut best: Option<&Vec<[f64; 3]>> = None;
                    for s in &segs { if best.is_none_or(|b| pj(&s.pts) > pj(b)) { best = Some(&s.pts); } }
                    let g = best.filter(|g| g.len() >= 2).ok_or("Vein konseptual: polyline koridor butuh minimal 2 titik.")?;
                    Some(g.iter().map(|q| [q[0], q[1]]).collect())
                } else { None };
                let inp = MasukanProyek { gc: gc.as_ref(), exp: ex.as_ref(), wf_gc: &wf_gc, wf_exp: &wf_exp, topo: topo.as_deref(), koridor };
                let h = model_proyek(&p, &inp, progres)?;
                log.extend(h.log);
                self.lubang = h.lubang;
                self.sampel = h.sampel;
                (h.model, true)
            }
        };
        // topografi & pit
        let dtm_topo = if p.s("modeTopo") == "dtm" && (sumber != "proyek" || m.topo.is_empty()) { self.muat_solid("dtmTopo", "Surface topografi")? } else { vec![] };
        let dtm_pit = if p.s("modePit") == "dtm" { self.muat_solid("dtmPit", "Surface pit")? } else { vec![] };
        let csv_topo = self.berkas.get("csvTopo").and_then(|b| b.teks.clone());
        let csv_pit = self.berkas.get("csvPit").and_then(|b| b.teks.clone());
        let sp = SumberPermukaan { dtm_topo: &dtm_topo, csv_topo: csv_topo.as_deref(), dtm_pit: &dtm_pit, csv_pit: csv_pit.as_deref() };
        lengkapi_topo_pit(&p, &mut m, &sp, dari_proyek)?;
        for l in log { self.catat(l); }
        self.catat(format!("Model: {}×{}×{} blok ({}).", m.nx, m.ny, m.nz, fmt_id((m.nx * m.ny * m.nz) as f64, 0)));
        self.model = Some(m);
        self.model_valid = true;
        self.hasil = None;
        self.npv = None;
        self.shell_pilih = -1;
        Ok(())
    }

    /// Parameter mesin (`{...nilai}` tanpa `peta`).
    pub fn param_mesin(&self) -> Result<(Param, Map<String, Value>), String> {
        let mut pm = self.nilai.clone();
        pm.remove("peta");
        let p: Param = serde_json::from_value(Value::Object(pm.clone())).map_err(|e| format!("Parameter tidak lengkap: {e}"))?;
        Ok((p, pm))
    }

    /// Siapkan tugas mesin yang dapat dijalankan di thread latar (model dibangun dulu bila kotor).
    pub fn siapkan_tugas(&mut self, progres: &dyn Fn(&str, f64)) -> Result<Tugas, String> {
        if !self.model_valid || self.model.is_none() { self.bangun_model(progres)?; }
        let (p, pm) = self.param_mesin()?;
        self.catat(format!("Mulai: mode {}, harga {} USD/{}.", p.mode, fmt_js_num(p.harga), p.sat_harga));
        let g = self.model.clone().unwrap();
        let wil = self.mask_wilayah(&g);
        Ok(Tugas { g, p, pm, wil })
    }

    pub fn jalankan(&mut self, progres: &dyn Fn(&str, f64)) -> Result<(), String> {
        let t = self.siapkan_tugas(progres)?;
        let t0 = std::time::Instant::now();
        let k = optim::jalankan(&t.g, &t.p, t.wil.as_deref(), progres)?;
        self.terapkan_hasil(k, t.pm, t0.elapsed().as_secs_f64());
        Ok(())
    }

    /// Salinan masukan (parameter, berkas, wilayah) tanpa model / hasil: untuk kerja di thread latar.
    pub fn klon_kerja(&self) -> Sesi {
        Sesi { skema: vec![], nilai: self.nilai.clone(), berkas: self.berkas.clone(), wilayah: self.wilayah.clone(), model: if self.model_valid { self.model.clone() } else { None },
            model_valid: self.model_valid, lubang: self.lubang.clone(), sampel: self.sampel.clone(), hasil: None, shell_pilih: -1, npv: None, kasus_sens: self.kasus_sens,
            log: vec![], status: (String::new(), Jenis::Info), csv_bm: self.csv_bm.clone(), kotor: false }
    }

    /// Dijalankan di thread latar pada hasil `klon_kerja`: bangun model (bila kotor) lalu mesin optimasi.
    pub fn kerja_penuh(mut kerja: Sesi, progres: &dyn Fn(&str, f64)) -> Result<Sesi, String> {
        let t = kerja.siapkan_tugas(progres)?;
        let t0 = std::time::Instant::now();
        let k = optim::jalankan(&t.g, &t.p, t.wil.as_deref(), progres)?;
        kerja.terapkan_hasil(k, t.pm, t0.elapsed().as_secs_f64());
        Ok(kerja)
    }

    /// Ambil model / hasil / log dari sesi kerja yang selesai.
    pub fn terima_kerja(&mut self, k: Sesi) {
        self.model = k.model; self.model_valid = k.model_valid; self.lubang = k.lubang; self.sampel = k.sampel;
        self.hasil = k.hasil; self.shell_pilih = k.shell_pilih; self.npv = k.npv;
        self.log.extend(k.log);
        self.status = k.status;
    }

    /// Dipakai UI setelah mesin selesai di thread latar.
    pub fn terapkan_hasil(&mut self, k: Keluaran, param: Map<String, Value>, detik: f64) {
        self.shell_pilih = if k.shell.is_empty() { -1 } else { k.shell.len() as i64 - 1 };
        let ringkas = if k.shell.is_empty() { "tidak ada shell yang memenuhi syarat".to_string() } else { format!("{} shell", k.shell.len()) };
        self.set_status(format!("Selesai dalam {} detik: {ringkas}.", fmt_id(detik, 1)), Jenis::Info);
        let sm = if k.jml_solve > 0 { format!(", {} kali min-cut", k.jml_solve) } else { String::new() };
        self.catat(format!("Selesai {} s; {} simpul, {} pola busur, cut-off {}{sm}.", fmt_id(detik, 1), fmt_id(k.simpul as f64, 0), k.busur.len(), fmt_id(k.cutoff, 3)));
        if param.get("mode").and_then(|v| v.as_str()) == Some("pushback") && k.shell.is_empty() {
            let sr_maks = param.get("srMaks").and_then(|v| v.as_f64()).unwrap_or(0.0);
            let t = if !k.kandidat.is_empty() {
                let sr_min = k.kandidat.iter().map(|c| c.st.sr).fold(f64::INFINITY, f64::min);
                format!("Tidak ada kandidat lantai dengan SR di bawah {}. SR terendah yang ditemukan {}; naikkan SR maksimum atau ubah wilayah dan lebar lantai.", fmt_js_num(sr_maks), fmt_id(sr_min, 1))
            } else { "Tidak ada calon lantai yang memenuhi lebar minimum. Perkecil lebar lantai atau perluas wilayah.".to_string() };
            self.set_status(t.clone(), Jenis::Galat);
            self.catat(t);
        }
        self.hasil = Some(Hasil { k, param, detik });
        self.hitung_npv();
    }

    pub fn bersarang(&self) -> bool { self.hasil.as_ref().is_some_and(|h| h.param.get("mode").and_then(|v| v.as_str()) == Some("bersarang")) }
    pub fn npv_par(&self) -> NpvPar {
        let n = |k: &str, d: f64| { let v = self.f(k); if v.is_finite() { v } else { d } };
        NpvPar { kap_tambang: n("kapTambang", 3e6), kap_proses: n("kapProses", 6e5), diskon: n("diskon", 8.0), modal: n("modal", 0.0) }
    }
    pub fn hitung_npv(&mut self) {
        let q = self.npv_par();
        self.npv = self.hasil.as_ref().and_then(|h| hitung_npv(&h.k.shell, self.bersarang(), &q, NETRAL));
    }
    pub fn sensitivitas(&self) -> Option<Sensitivitas> {
        let h = self.hasil.as_ref()?;
        hitung_sensitivitas(&h.k.shell, self.bersarang(), &self.npv_par(), self.shell_pilih, self.kasus_sens)
    }

    // ---------- parameter JSON ----------
    pub fn parameter_json(&self) -> String {
        let mut m = self.nilai.clone();
        m.remove("peta");
        serde_json::to_string_pretty(&Value::Object(m)).unwrap()
    }
    pub fn muat_parameter(&mut self, teks: &str, nama: &str) -> Result<(), String> {
        let v: Value = serde_json::from_str(teks).map_err(|e| e.to_string())?;
        let Value::Object(o) = v else { return Err("bukan objek parameter".into()) };
        for (k, x) in o { if k != "peta" { self.nilai.insert(k, x); } }
        self.rapikan_pilihan();
        self.model_kotor();
        self.catat(format!("Parameter dimuat dari {nama}. Berkas CSV perlu dipilih ulang bila dipakai."));
        Ok(())
    }

    // ---------- proyek .owproj ----------
    pub fn simpan_proyek(&self, path: &Path, dibuat: &str) -> Result<(), String> {
        let mut w = Penulis::default();
        let mut par = self.nilai.clone();
        par.remove("__tak");
        w.set_bagian("parameter", Value::Object(par));
        w.set_bagian("wilayah", self.wilayah.clone().unwrap_or(Value::Null));
        let mut bk = Map::new();
        for (k, b) in &self.berkas {
            let fl: Vec<Value> = b.files.iter().map(|(n, u)| json!({ "nama": n, "id": w.berkas(u) })).collect();
            bk.insert(k.clone(), json!({ "nama": b.nama, "files": fl }));
        }
        w.set_bagian("berkas", Value::Object(bk));
        for set in ["GC", "EXP"] { for j in ["collar", "survey", "assay"] {
            if let Some(t) = self.berkas.get(&format!("{j}{set}")).and_then(|b| b.teks.as_ref()) { w.tabel_bor(&set.to_lowercase(), j, t); }
        } }
        if self.model_valid { if let Some(m) = &self.model { let j = model_ke_json(&mut w, m); w.set_bagian("model", j); } }
        if let Some(h) = &self.hasil { let j = hasil_ke_json(&mut w, &h.k, self.shell_pilih, &Value::Object(h.param.clone())); w.set_bagian("hasil", j); }
        w.tulis_berkas(path, dibuat)
    }

    pub fn buka_proyek(&mut self, path: &Path) -> Result<(), String> {
        let p = baca_berkas(path)?;
        let mut nilai = skema::nilai_bawaan(&self.skema);
        if let Some(Value::Object(par)) = p.bagian("parameter") { for (k, v) in par { nilai.insert(k.clone(), v.clone()); } }
        let sk = std::mem::take(&mut self.skema);
        *self = Sesi::baru();
        self.skema = sk;
        self.nilai = nilai;
        self.wilayah = p.bagian("wilayah").filter(|v| !v.is_null()).cloned();
        if let Some(Value::Object(bk)) = p.bagian("berkas") {
            for (k, e) in bk {
                let files: Vec<(String, Vec<u8>)> = e["files"].as_array().map(|a| a.iter().filter_map(|f| Some((f["nama"].as_str()?.to_string(), p.biner.get(&f["id"].as_i64()?)?.data.clone()))).collect()).unwrap_or_default();
                let multi = self.skema.iter().flat_map(|g| g.item.iter()).any(|b| &b.id == k && b.tipe == "berkas-multi");
                let teks = if files.len() == 1 && !files[0].0.to_lowercase().ends_with(".dtm") && !multi { Some(String::from_utf8_lossy(&files[0].1).into_owned()) } else { None };
                self.berkas.insert(k.clone(), Berkas { nama: e["nama"].as_str().unwrap_or("").into(), files, teks });
            }
        }
        if let Some(b) = self.berkas.get("csvBM") { self.csv_bm = Some(baca_csv(b.teks.as_deref().unwrap_or(""))); }
        self.rapikan_pilihan();
        if let Some(mv) = p.bagian("model").filter(|v| !v.is_null()) { self.model = Some(model_dari_json(&p, mv)?); self.model_valid = true; }
        if let Some(hv) = p.bagian("hasil").filter(|v| !v.is_null()) {
            let (k, pil) = hasil_dari_json(&p, hv)?;
            let param = hv["param"].as_object().cloned().unwrap_or_default();
            self.hasil = Some(Hasil { k, param, detik: hv["detik"].as_f64().unwrap_or(0.0) });
            self.shell_pilih = pil;
            self.hitung_npv();
        }
        let nm = path.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        if self.nilai.get("namaProyek").and_then(|v| v.as_str()).is_none_or(|s| s.trim().is_empty()) {
            self.nilai.insert("namaProyek".into(), Value::String(nm.trim_end_matches(".owproj").to_string()));
        }
        self.catat(format!("Proyek dibuka dari {nm}{}.", if self.model.is_some() { "" } else { " (tanpa model; jalankan optimasi untuk membangun model)" }));
        self.set_status(format!("Proyek {nm} dibuka."), Jenis::Info);
        Ok(())
    }

    pub fn nama_berkas_proyek(&self) -> String {
        let n = self.nilai.get("namaProyek").and_then(|v| v.as_str()).unwrap_or("").trim().to_string();
        let mut o = String::new();
        let mut dalam = false;
        for c in n.chars() { if c.is_ascii_alphanumeric() || "._-".contains(c) { o.push(c); dalam = false; } else if !dalam { o.push('_'); dalam = true; } }
        let o = o.trim_matches(|c| c == '_' || c == '.').to_string();
        format!("{}.owproj", if o.is_empty() { "PSO_proyek" } else { &o })
    }

    // ---------- ekspor (nama berkas, isi) ----------
    fn shell_terpilih(&self) -> Result<(&Grid, &crate::optim::Shell), String> {
        let m = self.model.as_ref().ok_or("Belum ada model.")?;
        let h = self.hasil.as_ref().ok_or("Belum ada hasil.")?;
        let s = h.k.shell.get(self.shell_pilih.max(0) as usize).filter(|_| self.shell_pilih >= 0).ok_or("Belum ada shell terpilih.")?;
        Ok((m, s))
    }
    pub fn ekspor_str(&mut self, tanggal: &str) -> Result<Vec<(String, Vec<u8>)>, String> {
        let (m, s) = self.shell_terpilih()?;
        let r = ekspor_str(m, &ShellEks { label: &s.label, rl: s.rl, mask: &s.mask }, tanggal);
        self.catat(format!("Ekspor {}.str/.dtm: {} titik, {} segitiga.", r.nama, r.n_titik, r.n_segitiga));
        Ok(vec![(format!("{}.str", r.nama), r.str_.into_bytes()), (format!("{}.dtm", r.nama), r.dtm.into_bytes())])
    }
    pub fn ekspor_outline(&mut self, tanggal: &str) -> Result<Vec<(String, Vec<u8>)>, String> {
        let (m, s) = self.shell_terpilih()?;
        let o = teks_outline(m, &ShellEks { label: &s.label, rl: s.rl, mask: &s.mask }, tanggal);
        self.catat(format!("Ekspor {}.str: {} poligon crest (string 1), {} poligon lantai RL {} (string 2).", o.nama, o.crest, o.lantai, fmt_id(o.rl, 1)));
        Ok(vec![(format!("{}.str", o.nama), o.teks.into_bytes())])
    }
    pub fn ekspor_blok(&self) -> Result<Vec<(String, Vec<u8>)>, String> {
        let m = self.model.as_ref().ok_or("Belum ada model.")?;
        let h = self.hasil.as_ref().ok_or("Belum ada hasil.")?;
        let labels: Vec<&str> = h.k.shell.iter().map(|s| s.label.as_str()).collect();
        let masks: Vec<&[u8]> = h.k.shell.iter().map(|s| &s.mask[..]).collect();
        Ok(vec![("PSO_blok_tergali.csv".into(), ekspor_blok(m, &labels, &masks).into_bytes())])
    }
    pub fn ekspor_mdl(&mut self) -> Result<Vec<(String, Vec<u8>)>, String> {
        let m = self.model.as_ref().ok_or("Belum ada model.")?;
        let h = self.hasil.as_ref().ok_or("Belum ada hasil.")?;
        let masks: Vec<&[u8]> = h.k.shell.iter().map(|s| &s.mask[..]).collect();
        let (nama, u, n) = bangun_mdl(m, &masks, self.shell_pilih, self.nilai.get("namaProyek").and_then(|v| v.as_str()).unwrap_or(""), self.f("densitas"));
        self.catat_dwi(format!("Ekspor {nama}_shell.mdl: {} blok di bawah topografi.", fmt_id(n as f64, 0)), format!("Exported {nama}_shell.mdl: {} blocks below topography.", fmt_id(n as f64, 0)));
        Ok(vec![(format!("{nama}_shell.mdl"), u)])
    }
    pub fn ekspor_ringkas(&self) -> Result<Vec<(String, Vec<u8>)>, String> {
        let h = self.hasil.as_ref().ok_or("Belum ada hasil.")?;
        let pg = per_gram(h.param.get("satHarga").and_then(|v| v.as_str()).unwrap_or("g"));
        Ok(vec![("PSO_ringkasan_shell.csv".into(), ekspor_ringkas(&h.k.shell, pg, self.npv.as_deref()).into_bytes())])
    }
    pub fn ekspor_wilayah(&mut self, tanggal: &str) -> Result<Vec<(String, Vec<u8>)>, String> {
        let p = self.poligon_wilayah().ok_or("Belum ada wilayah untuk diekspor.")?;
        let z = self.model.as_ref().map_or(0.0, |m| m.z0 + m.nz as f64 * m.dz);
        let t = ekspor_wilayah(&p, z, tanggal);
        self.catat(format!("Poligon wilayah diekspor ke PSO_wilayah.str ({} titik).", p.len()));
        Ok(vec![("PSO_wilayah.str".into(), t.into_bytes())])
    }
}

/// `String(x)` JS untuk angka: bulat tanpa ".0".
pub fn fmt_js_num(v: f64) -> String { if v.fract() == 0.0 && v.abs() < 1e21 { format!("{}", v as i64) } else { format!("{v}") } }

/// `tanggalSurpac()`: "dd-Mon-yy" dari tanggal sipil UTC (hari sejak epoch).
pub fn tanggal_surpac(detik_epoch: i64) -> String {
    let z = detik_epoch.div_euclid(86400) + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    let b = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
    format!("{:02}-{}-{:02}", d, b[(m - 1) as usize], y % 100)
}
