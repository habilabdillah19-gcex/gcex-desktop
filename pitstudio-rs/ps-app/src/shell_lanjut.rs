//! Optimasi pit shell, bagian lanjutan (a99c / a100): poligon area, sudut lereng dari geoteknik per RL, kaji ulang pit final
//! (perbandingan + garis merah bagian yang dipangkas), saran bila tidak ada shell, nilai desain baru, simpan / buka di project
//! (`pshell`, format HTML). Mesin: `ps_core::shell_desain` (paritas `kaji_ulang_paritas`).

use super::*;
use crate::pitshell_ui::{HasilPsh, PshUi};
use ps_core::desain::{Konteks, klip::Kl};
use ps_core::orto::{dari_base64, ke_base64};
use ps_core::pitshell::{self as psh, HasilRun, Isian, Kisi, NilaiA, ShellOut, Voxel};
use ps_core::shell_desain::{self as sd, SebabKosong};
use serde_json::{Value, json};
use std::sync::Arc;

fn luas(w: &[Vec<[f64; 2]>]) -> f64 {
    let a = |r: &Vec<[f64; 2]>| (0..r.len()).map(|i| (r[i], r[(i + 1) % r.len()])).map(|(p, q)| p[0] * q[1] - q[0] * p[1]).sum::<f64>() / 2.0;
    w.iter().map(|r| a(r).abs()).sum()
}
fn sr(v: f64) -> String {
    if v.is_finite() { angka(v, 2) } else { "–".into() }
}
fn tanda(v: f64) -> String {
    format!("{}{}", if v >= 0.0 { "+" } else { "" }, angka(v / 1e6, 1))
}

impl App {
    /// project tanpa bagian besar (topografi, ortofoto, jadwal): cukup untuk parameter geoteknik
    pub(super) fn psh_konteks(&self) -> Result<Konteks, String> {
        let o = self.pit.as_ref().and_then(|p| p.as_object()).ok_or_else(|| t("Buat pit dulu.").to_string())?;
        let q: serde_json::Map<String, Value> = o.iter().filter(|(k, _)| !matches!(k.as_str(), "topo" | "orto" | "sched" | "fin" | "catch")).map(|(k, v)| (k.clone(), v.clone())).collect();
        Konteks::dari_pit(&ps_core::proyek_pit::untuk_edit(&Value::Object(q)))
    }

    pub(super) fn psh_sudut(&self) -> Result<impl Fn(f64) -> f64 + use<>, String> {
        Ok(sd::sudut_geo(&self.psh_konteks()?))
    }

    /// `pshAngInfo`
    pub(super) fn psh_info_sudut(&self) -> String {
        let Ok(f) = self.psh_sudut() else { return String::new() };
        let z0 = self.pf.hasil.as_ref().map_or(0.0, |p| p.hasil.zmin) - self.psh.p.d;
        let (mut a, mut b) = (90f64, 0f64);
        for i in 0..=400 {
            let s = f(z0 + f64::from(i));
            (a, b) = (a.min(s), b.max(s));
        }
        let s = if b - a > 0.05 { format!("{}–{}", angka(a, 1), angka(b, 1)) } else { angka(a, 1) };
        let ovr = |k: &str| self.pit.as_ref().and_then(|p| p[k].as_array()).map_or(0, Vec::len);
        let mut o = tr!("Sudut keseluruhan dari geoteknik: {}° ({} aturan per RL). Jalan tidak dihitung.", s, ovr("ovr"));
        if ovr("sect") + ovr("saz") > 0 {
            o += t(" Sektor azimut dan zona belum dipakai.");
        }
        o
    }

    pub(super) fn psh_tambah_wilayah(&mut self, ring: &[[f64; 2]]) {
        match self.psh_konteks() {
            Ok(k) => {
                let kl = Kl { o: k.o, cor: std::cell::Cell::new(k.corner), ujung_bulat: k.ujung_bulat };
                self.psh.wil = sd::wilayah_tambah(&kl, &self.psh.wil, ring);
            }
            Err(e) => self.psh.galat = e,
        }
        self.psh.buka = true;
    }

    /// baris *Poligon area* di jendela pit shell
    pub(super) fn psh_wilayah(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            let on = self.dig.aktif == Some("psw");
            let lb = if on { format!("✓ {}", t("Selesai")) } else { t("Gambar poligon area").to_string() };
            if ui.add_enabled(self.pf.hasil.is_some(), egui::Button::selectable(on, lb)).on_hover_text(t("Area yang boleh diperluas (pushback / pendalaman). Poligon berikutnya digabung. Tanpa poligon: tapak pit.")).clicked() {
                if on { self.dig_selesai() } else { self.dig_mulai("psw") }
            }
            if ui.add_enabled(!self.psh.wil.is_empty(), egui::Button::new(t("Hapus poligon"))).clicked() {
                self.psh.wil.clear();
                self.psh.hasil = None;
                self.psh.pilih = None;
                self.psh.banding_desain = None;
                self.kotor = true;
            }
            ui.small(if self.psh.wil.is_empty() { t("Wilayah: tapak pit").to_string() } else { tr!("Poligon area: {} bagian · {} m²", self.psh.wil.len(), angka(luas(&self.psh.wil), 0)) });
        });
    }

    pub(super) fn psh_overlay(&self, ui: &egui::Ui, rect: egui::Rect, vp: Mat4) {
        if !self.psh.buka && (self.psh.hasil.is_none() || self.psh.sembunyi) {
            return;
        }
        let (o, z) = (self.proyek.pusat(), self.pf.hasil.as_ref().map_or(self.proyek.pusat()[2], |p| p.hasil.zmin) + 0.4);
        let p = ui.painter().with_clip_rect(rect);
        for r in &self.psh.wil {
            let q: Vec<_> = r.iter().filter_map(|q| ct_edit_ui::ke_layar([q[0], q[1], z], o, rect, vp)).collect();
            if q.len() == r.len() {
                p.add(egui::Shape::closed_line(q, Stroke::new(2.2, Color32::from_rgb(0x70, 0x48, 0xe8))));
            }
        }
    }

    /// `pshGarisPangkas`: tepi bagian pit final yang dibuang shell (merah), per level
    pub(super) fn garis_pangkas(&self, v: &mut Vec<f32>, o: [f64; 3]) {
        let Some(h) = self.psh.hasil.as_ref().filter(|_| !self.psh.sembunyi) else { return };
        let Some(d) = &h.final_ else { return };
        let mut m = d.clone();
        if let Some(s) = self.psh.pilih.and_then(|i| h.r.kand.iter().chain(&h.r.shell).nth(i)) {
            s.cells.iter().for_each(|&c| m[c] = false);
        }
        for (p, q) in tepi_sel(&h.g, &m) {
            for w in [p, q] {
                v.extend_from_slice(&[(w[0] - o[0]) as f32, (w[1] - o[1]) as f32, (w[2] - o[2]) as f32, 0.788, 0.165, 0.165]);
            }
        }
    }

    /// *Jadikan desain* dimulai: catat nilai pit lama & shell untuk dibandingkan dengan desain barunya
    pub(super) fn psh_catat_desain(&mut self, i: usize, zf: f64) {
        self.psh.banding_desain = None;
        let (Some(h), Some(pf)) = (&self.psh.hasil, &self.pf.hasil) else { return };
        let Some(sa) = h.a.get(i).copied() else { return };
        let e0 = sd::psh_eval(&h.v, &h.g, &h.p, h.mk.as_deref(), &|e, n| pf.surf_zf(e, n));
        self.psh.nilai_desain = Some((Arc::as_ptr(pf) as usize, zf, [e0, sa]));
    }

    pub(super) fn psh_cek_desain(&mut self) {
        if self.pf.jalan.is_some() {
            return;
        }
        let Some((lama, zf, [e0, sa])) = self.psh.nilai_desain.take() else { return };
        if let (Some(h), Some(pf)) = (&self.psh.hasil, &self.pf.hasil)
            && Arc::as_ptr(pf) as usize != lama
        {
            let e = sd::psh_eval(&h.v, &h.g, &h.p, h.mk.as_deref(), &|e, n| pf.surf_zf(e, n));
            self.psh.banding_desain = Some((zf, [e, e0, sa]));
        }
    }

    /// `pshSave`
    pub(super) fn psh_simpan(&self) -> Option<Value> {
        let u = &self.psh;
        if u.wil.is_empty() && u.hasil.is_none() {
            return None;
        }
        let p = &u.p;
        let mut o = json!({"poly": u.wil, "par": {
            "pshmd": if p.ulang { "ulang" } else { "push" }, "pshhg": p.price.to_string(), "pshrc": ps_core::js::to_fixed(p.rec * 100.0, 6).parse::<f64>().unwrap_or(0.0).to_string(),
            "pshco": p.cut.to_string(), "pshpr": p.proc_.to_string(), "pshmn": p.mine.to_string(), "pshsg": p.sgc.to_string(), "pshang": p.ang.to_string(),
            "pshlv": p.level.to_string(), "pshw": p.w.to_string(), "pshsr": p.sr.to_string(), "pshb": p.b.to_string(), "pshd": p.d.to_string(),
            "pshmo": p.mo.to_string(), "pshmz": p.mz.to_string(), "pshmr": if p.mr.is_finite() { p.mr.to_string() } else { String::new() },
            "pshas": if u.geo { "geo" } else { "manual" }, "pshrf": u.rf_on, "pshrf0": u.rf.0.to_string(), "pshrf1": u.rf.1.to_string(), "pshrfs": u.rf.2.to_string(),
            "pshvw": !u.sembunyi, "pshdm": if u.cara_push { "push" } else { "bawah" }}});
        if let Some(h) = &u.hasil {
            let f32s = |v: &[f64]| ke_base64(&v.iter().flat_map(|x| (*x as f32).to_le_bytes()).collect::<Vec<u8>>());
            let n = h.r.kand.len();
            let fin = |v: f64| if v.is_finite() { json!(v) } else { Value::Null };
            let kand: Vec<Value> = (h.r.kand.iter().chain(&h.r.shell).enumerate())
                .map(|(i, k)| {
                    let mut q = json!({"rl": fin(k.rl), "komp": k.komp, "sel": k.sel, "ton": k.ton, "ore": k.ore, "g": k.g, "wv": k.wv, "sr": fin(k.sr), "val": k.val, "n": if h.arsip { h.n_sel.get(i).copied().unwrap_or(0) } else { k.cells.len() }});
                    if i >= n {
                        q["rf"] = json!(k.rf);
                        q["kosong"] = json!(k.kosong);
                    }
                    if let Some(a) = h.a.get(i) {
                        q["A"] = json!([a.ton, a.ore, a.g, fin(a.sr), a.val]);
                    }
                    q
                })
                .collect();
            let sel = u.pilih.and_then(|i| h.r.kand.iter().chain(&h.r.shell).nth(i));
            let cells = sel.filter(|s| !s.cells.is_empty()).map(|s| ke_base64(&s.cells.iter().flat_map(|c| (*c as i32).to_le_bytes()).collect::<Vec<u8>>()));
            let g = &h.g;
            o["res"] = json!({"g": {"x0": g.x0, "y0": g.y0, "zb": g.zb, "nx": g.nx, "ny": g.ny, "nz": g.nz, "B": g.b, "zf": h.zf, "zref": h.zref, "pit": f32s(&g.pit), "topo": f32s(&g.topo)},
                "kand": kand, "best": h.r.best, "nKand": h.r.n_kand, "via": "Pit Studio native", "sel": u.pilih.map_or(-1, |i| i as i64), "cells": cells});
        }
        Some(o)
    }

    /// `pshRestore`; project tanpa pit shell mengosongkan jendelanya
    pub(super) fn psh_buka(&mut self, v: Option<Value>) {
        self.psh.batal.store(true, std::sync::atomic::Ordering::Relaxed);
        let buka = self.psh.buka;
        self.psh = v.as_ref().and_then(dari_nilai).unwrap_or_default();
        self.psh.buka = buka;
        self.kotor = true;
    }
}

/// tepi mendatar sel bertanda per level (0,3 m di atas dasar sel)
fn tepi_sel(g: &Kisi, m: &[bool]) -> Vec<([f64; 3], [f64; 3])> {
    let (nx, ny, b, a) = (g.nx, g.ny, g.b, g.nx * g.ny);
    let mut o = Vec::new();
    for q in (0..m.len()).filter(|&q| m[q]) {
        let (k, c) = (q / a, q % a);
        let (i, j) = (c % nx, c / nx);
        let (x, y, z) = (g.x0 + i as f64 * b, g.y0 + j as f64 * b, g.zb + k as f64 * b + 0.3);
        if i == 0 || !m[q - 1] {
            o.push(([x, y, z], [x, y + b, z]));
        }
        if i == nx - 1 || !m[q + 1] {
            o.push(([x + b, y, z], [x + b, y + b, z]));
        }
        if j == 0 || !m[q - nx] {
            o.push(([x, y, z], [x + b, y, z]));
        }
        if j == ny - 1 || !m[q + nx] {
            o.push(([x, y + b, z], [x + b, y + b, z]));
        }
    }
    o
}

fn dari_nilai(v: &Value) -> Option<PshUi> {
    let mut u = PshUi { rf: (0.5, 1.2, 0.1), ..Default::default() };
    u.wil = serde_json::from_value(v.get("poly")?.clone()).ok()?;
    u.wil.retain(|r| r.len() > 2);
    let par = &v["par"];
    let n = |k: &str, b: f64| par[k].as_f64().or_else(|| par[k].as_str()?.trim().parse().ok()).unwrap_or(b);
    let d = Isian::default();
    u.p = Isian {
        price: n("pshhg", d.price),
        rec: n("pshrc", d.rec * 100.0) / 100.0,
        cut: n("pshco", d.cut),
        proc_: n("pshpr", d.proc_),
        mine: n("pshmn", d.mine),
        sgc: n("pshsg", d.sgc),
        ang: n("pshang", d.ang),
        w: n("pshw", d.w),
        sr: n("pshsr", d.sr),
        b: n("pshb", d.b),
        d: n("pshd", d.d),
        level: n("pshlv", d.level),
        ulang: par["pshmd"] == "ulang",
        mo: n("pshmo", 0.0),
        mz: n("pshmz", 0.0),
        mr: n("pshmr", f64::NAN),
        rf: None,
    };
    u.geo = par["pshas"] == "geo";
    u.rf_on = par["pshrf"] == true;
    u.rf = (n("pshrf0", 0.5), n("pshrf1", 1.2), n("pshrfs", 0.1));
    u.sembunyi = par["pshvw"] == false;
    u.cara_push = par["pshdm"] == "push";
    if let Some(h) = v.get("res").and_then(|r| hasil_arsip(r, &u.p)) {
        u.pilih = v["res"]["sel"].as_u64().map(|i| i as usize);
        u.hasil = Some(h);
    }
    Some(u)
}

/// hasil yang tersimpan di project: tabel + shell terpilih, tanpa voxel
fn hasil_arsip(r: &Value, p: &Isian) -> Option<HasilPsh> {
    let g = &r["g"];
    let (f, us) = (|k: &str| g[k].as_f64(), |k: &str| g[k].as_u64().map(|v| v as usize));
    let f32s = |v: &Value| -> Option<Vec<f64>> { Some(dari_base64(v.as_str()?).chunks_exact(4).map(|c| f64::from(f32::from_le_bytes([c[0], c[1], c[2], c[3]]))).collect()) };
    let (nx, ny, nz) = (us("nx")?, us("ny")?, us("nz")?);
    let a = nx.checked_mul(ny)?;
    let g = Kisi { x0: f("x0")?, y0: f("y0")?, zb: f("zb")?, nx, ny, nz, b: f("B").filter(|b| *b > 0.0)?, topo: f32s(&g["topo"])?, pit: f32s(&g["pit"])?, wil: vec![0; a] };
    let sel = r["sel"].as_u64().map(|i| i as usize);
    let cells: Vec<usize> = r["cells"].as_str().map(|s| dari_base64(s).chunks_exact(4).map(|c| i32::from_le_bytes([c[0], c[1], c[2], c[3]]) as usize).collect()).unwrap_or_default();
    if g.topo.len() != a || g.pit.len() != a || cells.iter().any(|&c| c >= a.saturating_mul(nz)) {
        return None;
    }
    let (mut kand, mut shell, mut na) = (Vec::new(), Vec::new(), Vec::new());
    for (i, k) in r["kand"].as_array()?.iter().enumerate() {
        let n = |x: &str| k[x].as_f64().unwrap_or(0.0);
        let sr = k["sr"].as_f64().unwrap_or(f64::INFINITY);
        let rf = k["rf"].as_f64();
        let s = ShellOut {
            rf: rf.unwrap_or(1.0),
            kosong: k["kosong"] == true,
            rl: k["rl"].as_f64().unwrap_or(f64::NAN),
            komp: n("komp") as i32,
            sel: n("sel") as usize,
            ton: n("ton"),
            ore: n("ore"),
            g: n("g"),
            wv: n("wv"),
            sr,
            val: n("val"),
            cells: if Some(i) == sel { cells.clone() } else { Vec::new() },
        };
        na.push(match k["A"].as_array() {
            Some(q) if q.len() == 5 => NilaiA { ton: q[0].as_f64().unwrap_or(0.0), ore: q[1].as_f64().unwrap_or(0.0), g: q[2].as_f64().unwrap_or(0.0), sr: q[3].as_f64().unwrap_or(f64::INFINITY), val: q[4].as_f64().unwrap_or(0.0) },
            _ => NilaiA { ton: s.ton, ore: s.ore, g: s.g, sr, val: s.val },
        });
        if rf.is_some() { shell.push(s) } else { kand.push(s) }
    }
    Some(HasilPsh {
        zf: f("zf").unwrap_or(g.zb),
        zref: f("zref").unwrap_or(f64::NAN),
        g,
        v: Voxel { ton: Vec::new(), ore: Vec::new(), met: Vec::new(), wv: Vec::new(), st: Vec::new() },
        r: HasilRun { kand, best: r["best"].as_i64().unwrap_or(-1), n_kand: r["nKand"].as_u64().unwrap_or(0) as usize, nodes: 0, skala: 1.0, shell },
        a: na,
        mk: None,
        p: p.clone(),
        ms: 0,
        n_blok: 0,
        final_: None,
        arsip: true,
        n_sel: r["kand"].as_array()?.iter().map(|k| k["n"].as_u64().unwrap_or(0) as usize).collect(),
    })
}

/// `pshRek`: tidak ada shell → sebab & saran
pub fn saran_kosong(ui: &mut egui::Ui, u: &PshUi) {
    let Some(h) = &u.hasil else { return };
    let p = &h.p;
    let m = match sd::sebab_kosong(&h.r) {
        None => return,
        Some(SebabKosong::TanpaLantai) => tr!(
            "Tidak ada perluasan yang untung di wilayah ini: tidak ada lantai selebar {} m dengan blok bernilai positif (biaya tambang {} & proses {} USD/t, harga {} USD/oz). Coba harga / recovery lebih tinggi, cut-off lebih rendah, lebar lantai lebih kecil, kedalaman lebih besar, atau poligon di area bijih lain.",
            angka(p.w, 0),
            angka(p.mine, 1),
            angka(p.proc_, 1),
            angka(p.price, 0)
        ),
        Some(SebabKosong::SemuaRugi) => tr!("Tidak ada perluasan yang untung di wilayah ini: semua kandidat lantai bernilai negatif pada harga {} USD/oz. Coba harga / recovery lebih tinggi atau biaya lebih rendah.", angka(p.price, 0)),
        Some(SebabKosong::LewatSr(a, b)) => tr!(
            "Semua kandidat lantai melebihi SR maksimum {} BCM/t (terkecil {}). Naikkan SR maksimum ke > {} BCM/t, atau turunkan biaya / naikkan harga. Kandidat tetap bisa dipilih untuk dilihat.",
            angka(p.sr, 1),
            angka(a, 2),
            angka(b, 1)
        ),
    };
    ui.colored_label(Color32::from_rgb(0xb3, 0x5c, 0x00), format!("⚠ {m}"));
}

fn tabel(ui: &mut egui::Ui, id: &str, l: &[(&str, NilaiA)]) {
    egui::Grid::new(id).striped(true).num_columns(6).spacing([12.0, 3.0]).show(ui, |ui| {
        for k in ["Bagian", "Total kt", "Ore kt", "Kadar g/t", "SR BCM/t", "Nilai jt USD"] {
            ui.label(tebal(t(k)));
        }
        ui.end_row();
        for (nm, x) in l {
            ui.label(*nm);
            for s in [angka(x.ton / 1e3, 0), angka(x.ore / 1e3, 0), angka(x.g, 2), sr(x.sr), angka(x.val / 1e6, 1)] {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| ui.label(s));
            }
            ui.end_row();
        }
    });
}

/// `pshBanding`: pit final vs shell (mode kaji ulang)
pub fn tabel_banding(ui: &mut egui::Ui, h: &HasilPsh, pilih: Option<usize>) {
    let Some(d) = &h.final_ else { return };
    let s = pilih.and_then(|i| h.r.kand.iter().chain(&h.r.shell).nth(i)).filter(|s| !s.cells.is_empty());
    // dihitung ulang hanya bila pilihannya berganti
    let kunci = egui::Id::unique("psh_bd").with((h.g.nx, h.g.ny, h.ms, h.p.price.to_bits(), pilih));
    let q: Arc<[(usize, NilaiA); 4]> = ui.data(|m| m.get_temp(kunci)).unwrap_or_else(|| {
        let q = Arc::new(sd::banding(&h.g, &h.v, &h.p, h.mk.as_deref(), d, s.map_or(&[][..], |s| &s.cells)));
        ui.data_mut(|m| m.insert_temp(kunci, q.clone()));
        q
    });
    let [f, sh, pg, tb] = [q[0].1, q[1].1, q[2].1, q[3].1];
    ui.add_space(4.0);
    ui.label(tebal(t("Pit final vs shell (sisa di bawah topografi as-built)")));
    tabel(ui, "psh_bd_tb", &[(t("Sisa pit final"), f), (if s.is_some() { t("Shell terpilih") } else { t("Tanpa shell") }, sh), (t("Dipangkas (final − shell)"), pg), (t("Ditambah (shell − final)"), tb)]);
    let mut m = if pg.ton > 0.0 {
        tr!("Pengecilan membuang {} kt (ore {} kt) bernilai {} jt USD", angka(pg.ton / 1e3, 0), angka(pg.ore / 1e3, 0), angka(pg.val / 1e6, 1))
    } else {
        t("Tidak ada bagian pit final yang dipangkas").to_string()
    };
    if tb.ton > 0.0 {
        m += &tr!("; perluasan menambah {} kt bernilai {} jt USD", angka(tb.ton / 1e3, 0), angka(tb.val / 1e6, 1));
    }
    m += &tr!(". Selisih nilai shell − pit final: {} jt USD. Garis merah di 3D = bagian pit final yang dipangkas.", tanda(sh.val - f.val));
    ui.small(RichText::new(m).color(redup()));
    if s.is_none() && f.val < 0.0 {
        ui.colored_label(
            Color32::from_rgb(0xb3, 0x5c, 0x00),
            tr!("⚠ Seluruh sisa pit final rugi pada parameter ini ({} jt USD): secara ekonomi pit berhenti di topografi as-built. Periksa ulang dengan harga / cut-off lain sebelum memutuskan.", angka(f.val / 1e6, 1)),
        );
    }
}

/// `pshDesainUlang`: nilai desain baru dibanding pit lama dan shell
pub fn tabel_desain(ui: &mut egui::Ui, b: Option<&(f64, [NilaiA; 3])>) {
    let Some((zf, [e, e0, sa])) = b else { return };
    ui.add_space(4.0);
    let push = zf.is_nan();
    ui.label(tebal(if push { t("Pushback + pendalaman pit eksisting").to_string() } else { tr!("Desain pit final dari lantai shell RL {}", angka(*zf, 1)) }));
    tabel(ui, "psh_ds_tb", &[(t("Desain baru"), *e), (t("Pit sebelumnya"), *e0), (t("Shell terpilih"), *sa)]);
    // HTML: hanya cara Push Back / Perdalam
    if push && e.val > 1.02 * sa.val {
        ui.small(RichText::new(t("Nilai desain > shell: dinding desain lebih curam dari sudut lereng optimasi, sehingga waste lebih sedikit. Samakan sudut optimasi dengan sudut keseluruhan desain untuk perbandingan yang setara.")).color(redup()));
    }
    if push && e.val < 0.7 * sa.val {
        ui.colored_label(Color32::from_rgb(0xb3, 0x5c, 0x00), t("⚠ Nilai desain < 70% nilai shell: bench, berm, dan jalan memakan banyak waste. Coba sudut lereng optimasi = geoteknik desain, atau lebar lantai minimum lebih besar."));
    }
}

#[cfg(test)]
mod uji {
    use super::*;
    #[test]
    fn tepi_dan_arsip() {
        let g = Kisi { x0: 0.0, y0: 0.0, zb: 10.0, nx: 3, ny: 2, nz: 1, b: 5.0, topo: vec![15.0; 6], pit: vec![15.0; 6], wil: vec![1; 6] };
        // dua sel bersebelahan: 8 sisi − 2 sisi bersama
        assert_eq!(tepi_sel(&g, &[true, true, false, false, false, false]).len(), 6);
        // isian formulir HTML (teks) & hasil tersimpan
        let f = |v: f32| ke_base64(&[v; 6].iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<_>>());
        let v = json!({"poly": [[[0, 0], [15, 0], [15, 10]]], "par": {"pshhg": "2500", "pshrc": "75", "pshmr": "", "pshmd": "ulang", "pshas": "geo", "pshrf": true, "pshvw": true, "pshdm": "push"},
            "res": {"g": {"x0": 0, "y0": 0, "zb": 10, "nx": 3, "ny": 2, "nz": 1, "B": 5, "pit": f(15.0), "topo": f(15.0)}, "kand": [{"rl": 10, "ton": 1, "ore": 1, "val": 5, "sr": 2, "n": 2}, {"rf": 0.8, "kosong": true}], "best": 0, "nKand": 4, "sel": 0,
                "cells": ke_base64(&[0i32, 1].iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<_>>())}});
        let u = dari_nilai(&v).unwrap();
        assert!((u.p.price, u.p.rec, u.p.ulang, u.geo, u.rf_on, u.cara_push) == (2500.0, 0.75, true, true, true, true) && u.p.mr.is_nan() && u.p.b == 5.0);
        let h = u.hasil.unwrap();
        assert_eq!((h.r.kand.len(), h.r.shell.len(), &h.r.kand[0].cells, u.pilih, h.arsip), (1, 1, &vec![0, 1], Some(0), true));
        assert_eq!(h.n_sel, vec![2, 0]);
        // sel di luar kisi → hasil rusak dibuang, isian tetap
        let mut r = v.clone();
        r["res"]["cells"] = json!(ke_base64(&99i32.to_le_bytes()));
        assert!(dari_nilai(&r).unwrap().hasil.is_none());
    }
}
