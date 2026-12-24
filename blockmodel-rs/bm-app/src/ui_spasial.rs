//! Data Spasial, Data Referensi, dan Import Wireframe Geologi: node Project Tree, panel Properti, dan import berkasnya.
use crate::lapis::{BAYANG, Spasial, WUJUD, Wujud};
use crate::pohon::{Menu, Simpul, butir};
use crate::sesi::Dialog;
use crate::ui_blok::{angka, baca_angka};
use crate::{App, tema};
use bm_core::berkas::{self, ekstensi, pangkal};
use bm_core::rujukan::{Muka, Survei, Tali};
use bm_core::spasial::{self as sp, KOTAK_KOSONG};
use bm_core::{js, mesh, orto, titik, waktu};
use eframe::egui;
use serde_json::{Value, json};
use std::path::PathBuf;
use std::sync::Arc;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Peran {
    Topo,
    Pit,
}
impl Peran {
    fn kunci(self) -> &'static str {
        if self == Peran::Topo { "topoData" } else { "pitData" }
    }
    fn nama(self) -> &'static str {
        if self == Peran::Topo { "Topografi" } else { "Desain pit" }
    }
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Jenis {
    Muka,
    Titik,
    Tali,
}
const GARIS: &[&str] = &["str", "dxf", "csv", "txt", "xyz"];
const MODEL: &[&str] = &["dtm", "str", "dxf", "msh", "obj"];

fn pilih(judul: &str, nama: &str, jenis: &[&str]) -> Vec<PathBuf> {
    rfd::FileDialog::new().set_title(judul).add_filter(nama, jenis).pick_files().unwrap_or_default()
}
fn nama(p: &std::path::Path) -> String {
    p.file_name().unwrap_or_default().to_string_lossy().into_owned()
}
fn baca(p: &std::path::Path) -> Result<Vec<u8>, String> {
    std::fs::read(p).map_err(|e| bm_core::folder::galat_io(&e))
}
fn baca_semua(f: &[PathBuf]) -> Result<Vec<mesh::Berkas>, String> {
    f.iter().map(|p| Ok((nama(p), baca(p).map_err(|e| format!("{}: {e}", nama(p)))?))).collect()
}

impl App {
    // ---------- import ----------
    /// Jalankan pembacaan berkas di latar; hasil untuk project yang sudah diganti dibuang.
    fn latar(&mut self, t: String, f: impl FnOnce() -> Box<dyn FnOnce(&mut App) + Send> + Send + 'static) {
        let nomor = self.nomor;
        self.salin = Some(t);
        self.kerja.terpisah(move |_| {
            let g = f();
            Box::new(move |a: &mut App| {
                a.salin = None;
                if a.nomor == nomor {
                    g(a);
                }
            })
        });
    }
    /// Data project (bukan `work`) berubah.
    pub fn data_berubah(&mut self, d: Value) {
        let Some(p) = self.proyek.as_mut() else { return };
        p.data = Arc::new(d);
        p.tanggal = waktu::iso(waktu::sekarang());
        self.sp.versi_data = crate::tampil::versi();
        self.catat_tampilan();
        self.baca_tampilan();
        self.tampilan_berubah();
    }
    /// Batas area (E0 E1 N0 N1) bila project sudah punya data.
    fn batas_area(&self) -> Option<[f64; 4]> {
        let d = &self.proyek.as_ref()?.data;
        let ada = d["anch"].is_array() || d["collars"].as_array().is_some_and(|c| !c.is_empty());
        let a = &self.v.area;
        ada.then_some([a.g[0] + a.off[0], a.g[1] + a.off[0], a.g[2] + a.off[1], a.g[3] + a.off[1]])
    }
    pub fn pilih_garis(&mut self, r: Peran, ganti: bool) {
        let f = pilih(&format!("Pilih file {}", r.nama().to_lowercase()), "Garis / titik (STR, DXF, XYZ)", GARIS);
        self.impor_garis(r, ganti, f);
    }
    pub fn impor_garis(&mut self, r: Peran, ganti: bool, f: Vec<PathBuf>) {
        if f.is_empty() || self.salin.is_some() {
            return;
        }
        let Some(p) = &self.proyek else { return };
        let (data, bb, tol) = (p.data.clone(), self.batas_area(), self.sp.tol);
        self.latar(format!("Membaca {}…", nama(&f[0])), move || {
            let (mut baru, mut info, mut kotak) = (vec![], vec![], KOTAK_KOSONG);
            for p in &f {
                let (n, x) = (nama(p), ekstensi(&nama(p)));
                if orto::RASTER.contains(&x.as_str()) || orto::WORLD.contains(&x.as_str()) {
                    info.push(format!("{n}: file raster masuk ke Orthofoto, dilewati"));
                    continue;
                }
                let t = if x == "str" || x == "dxf" { tol } else { 0.0 };
                match baca(p).and_then(|u| berkas::baca_garis(&u, &n, true)).and_then(|g| sp::masukkan(g, t)) {
                    Err(e) => info.push(format!("{n}: {e}")),
                    Ok(m) if bb.is_some_and(|b| m.kotak[1] < b[0] - 2000.0 || m.kotak[0] > b[1] + 2000.0 || m.kotak[3] < b[2] - 2000.0 || m.kotak[2] > b[3] + 2000.0) => {
                        info.push(format!("{n}: tidak overlap dengan area proyek (cek koordinat / urutan kolom), dilewati"))
                    }
                    Ok(m) => {
                        let b = if m.buang > 0 { format!(" ({} titik berkoordinat rusak dibuang)", js::ribuan(m.buang)) } else { String::new() };
                        info.push(format!("{n}: {} titik{b}", js::ribuan(m.n[0])));
                        (0..3).for_each(|k| {
                            kotak[2 * k] = kotak[2 * k].min(m.kotak[2 * k]);
                            kotak[2 * k + 1] = kotak[2 * k + 1].max(m.kotak[2 * k + 1]);
                        });
                        baru.extend(m.garis);
                    }
                }
            }
            let ada = !baru.is_empty();
            let d = ada.then(|| {
                let mut d = (*data).clone();
                let mut l = if ganti { vec![] } else { d[r.kunci()].as_array_mut().map(std::mem::take).unwrap_or_default() };
                if l.last().is_some_and(|x| !x.is_null()) {
                    l.push(Value::Null);
                }
                l.extend(sp::ke_json(&baru));
                d[r.kunci()] = Value::Array(l);
                if bb.is_none() {
                    // project tanpa data: file ini menjadi acuan koordinatnya
                    if kotak[4] > 1e17 {
                        (kotak[4], kotak[5]) = (0.0, 100.0);
                    }
                    d["anch"] = json!(js::larik(&kotak));
                }
                d
            });
            Box::new(move |a: &mut App| {
                if let Some(d) = d {
                    let (u, baru) = (&mut a.sp.atur, bb.is_none());
                    if r == Peran::Topo { u.topo = true } else { u.pit = true }
                    a.v.kotor = true;
                    a.data_berubah(d);
                    if baru {
                        a.v.paskan = [true; 2];
                    }
                }
                a.pilih = if r == Peran::Topo { "sp.topo" } else { "sp.pit" }.into();
                a.pesan(format!("{} {}", r.nama(), if !ada { "tidak berubah" } else if ganti { "diganti" } else { "ditambah" }), info.join("\n"));
            })
        });
    }
    pub fn pilih_orto(&mut self) {
        let j: Vec<&str> = orto::RASTER.into_iter().chain(orto::WORLD).collect();
        let f = pilih("Pilih orthofoto (boleh bersama world file-nya)", "Orthofoto", &j);
        self.impor_orto(f);
    }
    pub fn impor_orto(&mut self, f: Vec<PathBuf>) {
        if f.is_empty() || self.salin.is_some() || self.proyek.is_none() {
            return;
        }
        let Some(b) = self.batas_area() else {
            self.pesan("Orthofoto belum bisa diimport", "Proyek ini belum punya data, jadi area yang dipotong dari orthofoto belum diketahui. Import block model, topografi, atau desain pit dulu.");
            return;
        };
        let m = self.sp.margin;
        let (bb, res) = ([b[0] - m, b[1] + m, b[2] - m, b[3] + m], self.sp.res.max(0.05));
        let data = self.proyek.as_ref().unwrap().data.clone();
        self.latar(format!("Membaca {}…", nama(&f[0])), move || {
            let o = baca_semua(&f).and_then(|b| {
                let b: Vec<orto::Berkas> = b.iter().map(|x| (x.0.clone(), &x.1[..])).collect();
                orto::baca(&b, bb, res, orto::MAKS)
            });
            let d = o.as_ref().ok().map(|o| {
                let mut d = (*data).clone();
                d["orthoImg"] = o.ke_json();
                d
            });
            Box::new(move |a: &mut App| match (o, d) {
                (Ok(o), Some(d)) => {
                    let t = format!("{}: {} → {}x{} @ {} m", o.nama, o.info, o.w, o.h, js::angka(js::r_fixed(o.dx, 2)));
                    a.sp.orto = Some(Arc::new(o));
                    a.sp.atur.orto = true;
                    a.v.kotor = true;
                    a.data_berubah(d);
                    a.pilih = "sp.ortho".into();
                    a.pesan("Orthofoto diganti", t);
                }
                (Err(e), _) => a.pesan("Orthofoto tidak berubah", e),
                _ => {}
            })
        });
    }
    /// Permukaan DTM (`surf`) atau wireframe geologi.
    pub fn pilih_model(&mut self, surf: bool) {
        let f = pilih(if surf { "Pilih permukaan pit / topografi (DTM + STR)" } else { "Pilih wireframe geologi" }, "Permukaan / wireframe", MODEL);
        self.impor_model(surf, f);
    }
    pub fn impor_model(&mut self, surf: bool, f: Vec<PathBuf>) {
        if f.is_empty() || self.salin.is_some() {
            return;
        }
        self.latar(format!("Membaca {}…", nama(&f[0])), move || {
            let r = baca_semua(&f).and_then(|b| mesh::baca(&b, true));
            Box::new(move |a: &mut App| match r {
                Err(e) => a.pesan("File tidak terbaca", e),
                Ok((l, lewat)) => {
                    let mut t: Vec<String> = l.iter().map(|m| format!("{}: {} titik, {} segitiga{}", m.nama, js::ribuan(m.v.len()), js::ribuan(m.t.len()), if m.buang > 0 { format!(" ({} segitiga rusak dibuang)", js::ribuan(m.buang)) } else { String::new() })).collect();
                    t.extend(lewat);
                    let mut k = KOTAK_KOSONG;
                    l.iter().flat_map(|m| &m.v).for_each(|p| sp::perluas(&mut k, *p));
                    let n = a.sp.ruj.muka.len();
                    let id = format!("{}.{n}.{}", if surf { "ref.models" } else { "wf" }, l[0].nama);
                    for m in l {
                        let n = a.sp.ruj.muka.len();
                        a.sp.ruj.muka.push(Muka::baru(m, surf, n));
                    }
                    a.rujukan_masuk(t, k, id);
                }
            })
        });
    }
    fn rujukan_masuk(&mut self, mut t: Vec<String>, k: [f64; 6], id: String) {
        if self.batas_area().is_some_and(|b| k[1] < b[0] - 2000.0 || k[0] > b[1] + 2000.0 || k[3] < b[2] - 2000.0 || k[2] > b[3] + 2000.0) {
            t.push("Tidak overlap dengan area proyek: cek sistem koordinat.".into());
        }
        self.pilih = id;
        self.rujukan_berubah();
        self.pesan("Data ditambahkan", t.join("\n"));
    }
    pub fn pilih_titik(&mut self) {
        let f = pilih("Pilih titik survey", "Titik survey (CSV / TXT)", &["csv", "txt"]);
        self.impor_titik(f);
    }
    pub fn impor_titik(&mut self, f: Vec<PathBuf>) {
        if f.is_empty() || self.salin.is_some() {
            return;
        }
        let (d, ar) = (self.sp.dasar.clone(), self.v.area);
        self.latar(format!("Membaca {}…", nama(&f[0])), move || {
            let kosong = sp::TopoZ::dari(&[]);
            let r: Result<Vec<_>, String> = baca_semua(&f).and_then(|b| b.iter().map(|(n, u)| titik::baca(u, n, &ar, d.as_ref().map_or(&kosong, |d| &d.topoz))).collect());
            Box::new(move |a: &mut App| match r {
                Err(e) => a.pesan("Titik survey tidak terbaca", e),
                Ok(l) => {
                    let t = l.iter().map(|t| format!("{}: {} titik{}", t.nama, js::ribuan(t.x.len()), if t.catatan.is_empty() { String::new() } else { format!(" · {}", t.catatan) })).collect();
                    let n = a.sp.ruj.titik.len();
                    let id = format!("ref.pts.{n}.{}", l[0].nama);
                    for t in l {
                        let n = a.sp.ruj.titik.len();
                        a.sp.ruj.titik.push(Survei::baru(t, n));
                    }
                    // pembaca titik sudah memeriksa letaknya
                    let g = a.batas_area().unwrap_or_default();
                    a.rujukan_masuk(t, [g[0], g[1], g[2], g[3], 0.0, 0.0], id);
                }
            })
        });
    }
    pub fn pilih_tali(&mut self) {
        let f = pilih("Pilih string", "String (STR / DXF)", &["str", "dxf"]);
        self.impor_tali(f);
    }
    pub fn impor_tali(&mut self, f: Vec<PathBuf>) {
        if f.is_empty() || self.salin.is_some() {
            return;
        }
        self.latar(format!("Membaca {}…", nama(&f[0])), move || {
            let r: Result<Vec<_>, String> = baca_semua(&f).and_then(|b| {
                b.into_iter()
                    .map(|(n, u)| match ekstensi(&n).as_str() {
                        "str" | "dxf" => berkas::baca_garis(&u, &n, true).and_then(|g| if g.is_empty() { Err(format!("{n}: tidak ada string terbaca")) } else { Ok((n, g)) }),
                        _ => Err(format!("{n}: hanya .str atau .dxf")),
                    })
                    .collect()
            });
            Box::new(move |a: &mut App| match r {
                Err(e) => a.pesan("String tidak terbaca", e),
                Ok(l) => {
                    let mut k = KOTAK_KOSONG;
                    l.iter().flat_map(|x| &x.1).flat_map(|r| &r.p).for_each(|p| sp::perluas(&mut k, *p));
                    let (mut t, id) = (vec![], format!("ref.str.{}.{}", a.sp.ruj.tali.len(), l[0].0));
                    for (n, g) in l {
                        let s = Tali::baru(&n, g, a.sp.ruj.tali.len());
                        t.push(format!("{n}: {} string, {} titik", js::ribuan(s.g.len()), js::ribuan(s.n_titik())));
                        a.sp.ruj.tali.push(s);
                    }
                    a.rujukan_masuk(t, k, id);
                }
            })
        });
    }
    fn tanya_hapus_rujukan(&mut self, j: Jenis, i: usize) {
        let r = &self.sp.ruj;
        let n = match j {
            Jenis::Muka => r.muka.get(i).map(|m| m.m.nama.clone()),
            Jenis::Titik => r.titik.get(i).map(|m| m.t.nama.clone()),
            Jenis::Tali => r.tali.get(i).map(|m| m.nama.clone()),
        };
        let Some(n) = n else { return };
        self.dialog = Some(Dialog::Tanya(
            format!("Hapus {n}?"),
            "Data ini dilepas dari proyek. File aslinya tidak disentuh.".into(),
            "Hapus".into(),
            Box::new(move |a| {
                let r = &mut a.sp.ruj;
                match j {
                    Jenis::Muka => drop(r.muka.remove(i)),
                    Jenis::Titik => drop(r.titik.remove(i)),
                    Jenis::Tali => drop(r.tali.remove(i)),
                }
                a.pilih = a.pilih.split('.').next().unwrap_or("ref").into();
                a.rujukan_berubah();
            }),
        ));
    }
    fn tanya_hapus_spasial(&mut self, k: &'static str, nama: &'static str) {
        self.dialog = Some(Dialog::Tanya(
            format!("Hapus {nama}?"),
            format!("Data {nama} dilepas dari proyek ini. File aslinya tidak disentuh."),
            "Hapus".into(),
            Box::new(move |a| {
                let Some(p) = &a.proyek else { return };
                let mut d = (*p.data).clone();
                d[k] = if k == "orthoImg" { Value::Null } else { json!([]) };
                if k == "orthoImg" {
                    a.sp.orto = None;
                }
                a.data_berubah(d);
            }),
        ));
    }

    // ---------- pohon ----------
    pub fn simpul_spasial(&self, s: Simpul) -> Simpul {
        let Some(p) = &self.proyek else { return s };
        let (topo, pit, orto) = (Spasial::ada_topo(&p.data), Spasial::ada_pit(&p.data), self.sp.orto.is_some());
        let u = &self.sp.atur;
        let ket = |ada: bool, on: bool, w: Wujud| if ada && on { ["surface", "garis", "surface+garis"][w as usize] } else { "" };
        let berkas = |ada: bool, r: Peran, n: &str| {
            if ada {
                vec![butir(format!("Tambah file {n} (STR / DXF / XYZ)…"), move |a| a.pilih_garis(r, false)), butir(format!("Ganti {n} dengan file…"), move |a| a.pilih_garis(r, true))]
            } else {
                vec![butir(format!("Import {n} (STR / DXF / XYZ)…"), move |a| a.pilih_garis(r, false))]
            }
        };
        let wujud = |r: Peran, on: bool, w: Wujud| {
            WUJUD.iter().map(move |x| {
                Menu::Butir(
                    x.2.into(),
                    Some(on && w == x.0),
                    Box::new(move |a| {
                        let u = &mut a.sp.atur;
                        if r == Peran::Topo { (u.topo, u.topo_wujud) = (true, x.0) } else { (u.pit, u.pit_wujud) = (true, x.0) }
                        a.tampilan_berubah();
                    }),
                )
            })
        };
        let isi = |r: Peran, ada: bool, on: bool, w: Wujud, n: &'static str| {
            let mut m = berkas(ada, r, n);
            if ada {
                m.push(Menu::Garis);
                m.extend(wujud(r, on, w));
                m.push(Menu::Garis);
                m.push(butir(format!("Hapus {n}…"), move |a| a.tanya_hapus_spasial(r.kunci(), n)));
            }
            m
        };
        let mut t = Simpul::baru("sp.topo", "Topografi").redup(!topo).ket(ket(topo, u.topo, u.topo_wujud)).menu(isi(Peran::Topo, topo, u.topo, u.topo_wujud, "topografi"));
        let mut d = Simpul::baru("sp.pit", "Desain pit").redup(!pit).ket(ket(pit, u.pit, u.pit_wujud)).menu(isi(Peran::Pit, pit, u.pit, u.pit_wujud, "desain pit"));
        let mut mo = vec![butir(format!("{} (GeoTIFF / JPG + world file)", if orto { "Ganti orthofoto dengan file…" } else { "Import orthofoto…" }), |a| a.pilih_orto())];
        let mut o = Simpul::baru("sp.ortho", "Orthofoto").redup(!orto);
        if topo {
            t = t.centang(u.topo, |a, on| {
                a.sp.atur.topo = on;
                a.tampilan_berubah();
            });
        }
        if pit {
            d = d.centang(u.pit, |a, on| {
                a.sp.atur.pit = on;
                a.tampilan_berubah();
            });
        }
        if orto {
            o = o.ket(if !u.orto { "" } else if u.orto_datar { "datar" } else { "drape" }).centang(u.orto, |a, on| {
                a.sp.atur.orto = on;
                a.tampilan_berubah();
            });
            mo.extend([Menu::Garis, Menu::Judul("Posisi orthofoto")]);
            for (n, datar) in [("Drape ke topografi", false), ("Bidang datar (di atas data)", true)] {
                mo.push(Menu::Butir(
                    n.into(),
                    Some(u.orto_datar == datar),
                    Box::new(move |a| {
                        a.sp.atur.orto_datar = datar;
                        a.tampilan_berubah();
                    }),
                ));
            }
            mo.extend([Menu::Garis, butir("Hapus orthofoto…", |a| a.tanya_hapus_spasial("orthoImg", "orthofoto"))]);
        }
        let mut anak = vec![t, d, o.menu(mo)];
        if !topo {
            anak.push(Simpul::tindakan("sp.+topo", "+ Import topografi…", |a| a.pilih_garis(Peran::Topo, false)));
        }
        if !pit {
            anak.push(Simpul::tindakan("sp.+pit", "+ Import desain pit…", |a| a.pilih_garis(Peran::Pit, false)));
        }
        s.anak(anak).menu(vec![
            Menu::Judul("Import file (langsung)"),
            butir("Topografi (STR / DXF / XYZ)…", |a| a.pilih_garis(Peran::Topo, false)),
            butir("Desain pit (STR / DXF / XYZ)…", |a| a.pilih_garis(Peran::Pit, false)),
            butir("Orthofoto (GeoTIFF / JPG + world file)…", |a| a.pilih_orto()),
            Menu::Garis,
            butir("Pengaturan overlay…", |a| a.pilih = "set.o".into()),
        ])
    }
    fn simpul_muka(&self, i: usize, id: String) -> Simpul {
        let m = &self.sp.ruj.muka[i];
        let surf = m.permukaan;
        Simpul::baru(id, &m.m.nama)
            .ket(if m.lain.contains_key("survei") { "survei".into() } else { format!("{} segitiga", js::ribuan(m.m.t.len())) })
            .centang(m.tampak, move |a, on| {
                a.sp.ruj.muka[i].tampak = on;
                a.rujukan_berubah();
            })
            .menu(vec![
                butir(if surf { "Pindahkan ke Import Wireframe Geologi" } else { "Pindahkan ke Data Referensi (permukaan pit / topo)" }, move |a| {
                    let m = &mut a.sp.ruj.muka[i];
                    m.permukaan = !surf;
                    a.pilih = format!("{}.{i}.{}", if surf { "wf" } else { "ref.models" }, m.m.nama);
                    a.rujukan_berubah();
                }),
                Menu::Garis,
                butir(if surf { "Hapus" } else { "Hapus wireframe ini" }, move |a| a.tanya_hapus_rujukan(Jenis::Muka, i)),
            ])
    }
    pub fn simpul_rujukan(&self, s: Simpul) -> Simpul {
        let r = &self.sp.ruj;
        let mut anak: Vec<Simpul> = r.muka.iter().enumerate().filter(|m| m.1.permukaan).map(|(i, m)| self.simpul_muka(i, format!("ref.models.{i}.{}", m.m.nama))).collect();
        anak.extend(r.titik.iter().enumerate().map(|(i, t)| {
            Simpul::baru(format!("ref.pts.{i}.{}", t.t.nama), &t.t.nama)
                .ket(format!("{} titik", js::ribuan(t.t.x.len())))
                .centang(t.tampak, move |a, on| {
                    a.sp.ruj.titik[i].tampak = on;
                    a.rujukan_berubah();
                })
                .menu(vec![butir("Hapus", move |a| a.tanya_hapus_rujukan(Jenis::Titik, i))])
        }));
        anak.extend(r.tali.iter().enumerate().map(|(i, t)| {
            Simpul::baru(format!("ref.str.{i}.{}", t.nama), &t.nama)
                .ket(format!("{} string", js::ribuan(t.g.len())))
                .centang(t.tampak, move |a, on| {
                    a.sp.ruj.tali[i].tampak = on;
                    a.rujukan_berubah();
                })
                .menu(vec![butir("Hapus", move |a| a.tanya_hapus_rujukan(Jenis::Tali, i))])
        }));
        let tambah = || vec![butir("Permukaan pit / topografi (DTM)…", |a| a.pilih_model(true)), butir("Titik survey (CSV)…", |a| a.pilih_titik()), butir("String (.str / .dxf)…", |a| a.pilih_tali())];
        let n = anak.len();
        anak.push(Simpul { klik: None, redup: true, ..Simpul::baru("ref.+", "+ Tambah data referensi…").menu(tambah()) });
        s.ket(if n > 0 { n.to_string() } else { String::new() }).menu(tambah()).anak(anak)
    }
    pub fn simpul_wireframe(&self, s: Simpul) -> Simpul {
        let mut anak: Vec<Simpul> = self.sp.ruj.muka.iter().enumerate().filter(|m| !m.1.permukaan).map(|(i, m)| self.simpul_muka(i, format!("wf.{i}.{}", m.m.nama))).collect();
        let n = anak.len();
        anak.push(Simpul::tindakan("wf.+", "+ Tambah wireframe geologi…", |a| a.pilih_model(false)));
        s.ket(if n > 0 { format!("{n} berkas") } else { String::new() }).menu(vec![butir("Tambah wireframe geologi…", |a| a.pilih_model(false))]).anak(anak)
    }

    // ---------- Properti ----------
    pub fn ui_overlay(&mut self, ui: &mut egui::Ui) {
        let Some(p) = &self.proyek else { return };
        let (topo, pit) = (Spasial::ada_topo(&p.data), Spasial::ada_pit(&p.data));
        let orto = self.sp.orto.clone();
        let (mut a_topo, mut a_pit, mut a_orto) = (false, false, false);
        ui.horizontal_wrapped(|ui| {
            a_topo = ui.button("Import topografi…").clicked();
            a_pit = ui.button("Import desain pit…").clicked();
            a_orto = ui.button("Import orthofoto…").clicked();
        });
        if topo && self.sp.dasar.as_ref().is_some_and(|d| d.topo.is_empty()) {
            ui.colored_label(tema::awas(), "Topografi seluruhnya di luar area data. Matikan \"Batasi ke sekitar data\" untuk melihatnya.");
        }
        let u = &mut self.sp.atur;
        let lama = u.clone();
        let baris = |ui: &mut egui::Ui, id: &str, ada: bool, t: &str, on: &mut bool, w: &mut Wujud, c: &mut [u8; 3], op: &mut f64| {
            ui.add_enabled_ui(ada, |ui| {
                ui.horizontal(|ui| {
                    ui.color_edit_button_srgb(c);
                    ui.checkbox(on, t);
                    egui::ComboBox::from_id_salt(id).selected_text(["Surface", "Garis", "Surface + garis"][*w as usize]).width(110.0).show_ui(ui, |ui| {
                        for x in WUJUD {
                            ui.selectable_value(w, x.0, x.2);
                        }
                    });
                });
                ui.horizontal(|ui| {
                    ui.label("Opasitas");
                    ui.add(egui::Slider::new(op, 0.1..=1.0).step_by(0.05).custom_parser(baca_angka));
                });
            });
        };
        baris(ui, "wujud_topo", topo, "Topografi", &mut u.topo, &mut u.topo_wujud, &mut u.topo_warna, &mut u.topo_op);
        baris(ui, "wujud_pit", pit, "Desain pit", &mut u.pit, &mut u.pit_wujud, &mut u.pit_warna, &mut u.pit_op);
        ui.separator();
        ui.horizontal(|ui| {
            ui.label("Warna permukaan");
            ui.radio_value(&mut u.gradasi, false, "seragam");
            ui.radio_value(&mut u.gradasi, true, "menurut elevasi");
        });
        ui.horizontal(|ui| {
            ui.label("Bayangan");
            egui::ComboBox::from_id_salt("bayangan").selected_text(BAYANG.iter().find(|x| x.0 == u.bayang).unwrap().2).show_ui(ui, |ui| {
                for x in BAYANG {
                    ui.selectable_value(&mut u.bayang, x.0, x.2);
                }
            });
        });
        ui.checkbox(&mut u.batas, "Batasi ke sekitar data").on_hover_text("Hanya bagian dalam 150 m dari data proyek");
        ui.checkbox(&mut u.buka, "Buka atap di atas blok yang tampil").on_hover_text("Permukaan yang berada di atas blok yang sedang tampil disembunyikan supaya bloknya terlihat. Hanya tampilan.");
        if u.buka {
            ui.horizontal(|ui| {
                ui.label("Jarak tepi (m)");
                angka(ui, &mut u.buka_m, 0.5, 0.0..=1000.0);
            });
        }
        ui.separator();
        ui.add_enabled_ui(orto.is_some(), |ui| {
            ui.checkbox(&mut u.orto, "Orthofoto");
            ui.horizontal(|ui| {
                ui.radio_value(&mut u.orto_datar, false, "Drape ke topografi");
                ui.radio_value(&mut u.orto_datar, true, "Bidang datar");
            });
            ui.horizontal(|ui| {
                ui.label("Opasitas");
                ui.add(egui::Slider::new(&mut u.orto_op, 0.2..=1.0).step_by(0.05).custom_parser(baca_angka));
            });
            if let Some(o) = &orto {
                ui.colored_label(tema::redup(), format!("{} · {} × {} px · {} m/piksel", o.nama, js::ribuan(o.w), js::ribuan(o.h), js::angka(js::r_fixed(o.dx, 2))));
                if !u.orto_datar && !topo {
                    ui.colored_label(tema::redup(), "Belum ada topografi, jadi orthofoto tampil sebagai bidang datar.");
                }
            }
        });
        let ubah = *u != lama;
        ui.separator();
        egui::CollapsingHeader::new("Pilihan import").show(ui, |ui| {
            egui::Grid::new("pilihan_import").num_columns(2).show(ui, |ui| {
                ui.label("Penyederhanaan garis (m)").on_hover_text("Titik STR / DXF yang menyimpang kurang dari jarak ini dibuang. 0 = semua titik disimpan.");
                angka(ui, &mut self.sp.tol, 0.05, 0.0..=50.0);
                ui.end_row();
                ui.label("Tepi orthofoto (m)");
                angka(ui, &mut self.sp.margin, 10.0, 0.0..=10000.0);
                ui.end_row();
                ui.label("Resolusi orthofoto (m/piksel)");
                angka(ui, &mut self.sp.res, 0.1, 0.05..=100.0);
                ui.end_row();
            });
        });
        if ubah {
            self.tampilan_berubah();
        }
        if a_topo {
            self.pilih_garis(Peran::Topo, false);
        } else if a_pit {
            self.pilih_garis(Peran::Pit, false);
        } else if a_orto {
            self.pilih_orto();
        }
    }

    /// Daftar permukaan / wireframe beserta warna dan opasitasnya.
    fn ui_daftar_muka(&mut self, ui: &mut egui::Ui, surf: bool) {
        let (mut ubah, mut hapus) = (false, None);
        for (i, m) in self.sp.ruj.muka.iter_mut().enumerate().filter(|m| m.1.permukaan == surf) {
            ui.horizontal(|ui| {
                ubah |= ui.checkbox(&mut m.tampak, "").on_hover_text("Tampilkan").changed();
                ubah |= ui.color_edit_button_srgb(&mut m.warna).changed();
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button("✕").on_hover_text("Hapus dari proyek").clicked() {
                        hapus = Some(i);
                    }
                    ui.add(egui::Label::new(&m.m.nama).truncate()).on_hover_text(&m.m.nama);
                });
            });
            ui.horizontal(|ui| {
                ui.label("Opasitas");
                ubah |= ui.add(egui::Slider::new(&mut m.op, 0.1..=1.0).step_by(0.05).custom_parser(baca_angka)).changed();
            });
            ui.colored_label(tema::redup(), format!("{} titik · {} segitiga", js::ribuan(m.m.v.len()), js::ribuan(m.m.t.len())));
            ui.add_space(4.0);
        }
        if ubah {
            self.rujukan_berubah();
        }
        if let Some(i) = hapus {
            self.tanya_hapus_rujukan(Jenis::Muka, i);
        }
    }
    fn ui_solid(&mut self, ui: &mut egui::Ui) {
        if ui.checkbox(&mut self.sp.atur.solid, "Solid tetap terlihat (tembus) saat data dipotong").changed() {
            self.tampilan_berubah();
        }
    }
    pub fn ui_wireframe(&mut self, ui: &mut egui::Ui) {
        if ui.button("Tambah wireframe geologi…").on_hover_text("Leapfrog .msh / .obj, Surpac .dtm + .str, DXF 3DFACE").clicked() {
            self.pilih_model(false);
        }
        self.ui_solid(ui);
        ui.separator();
        if self.sp.ruj.muka.iter().all(|m| m.permukaan) {
            ui.colored_label(tema::redup(), "Belum ada wireframe geologi.");
        }
        self.ui_daftar_muka(ui, false);
    }
    pub fn ui_rujukan(&mut self, ui: &mut egui::Ui) {
        let mut aksi = 0;
        ui.horizontal_wrapped(|ui| {
            for (i, (t, h)) in [("Permukaan (DTM)…", "Surpac .dtm bersama .str-nya, DXF, .msh, .obj"), ("Titik survey…", "CSV / TXT berkolom X, Y, Z"), ("String…", "STR atau DXF")].into_iter().enumerate() {
                if ui.button(t).on_hover_text(h).clicked() {
                    aksi = i + 1;
                }
            }
        });
        self.ui_solid(ui);
        if ui.checkbox(&mut self.sp.atur.proyeksi, "Proyeksikan semua string ke sayatan aktif").changed() {
            self.tampilan_berubah();
        }
        ui.separator();
        ui.label(tema::judul_seksi("Permukaan"));
        if !self.sp.ruj.muka.iter().any(|m| m.permukaan) {
            ui.colored_label(tema::redup(), "Belum ada permukaan DTM.");
        }
        self.ui_daftar_muka(ui, true);
        let (mut ubah, mut hapus) = (false, None);
        ui.label(tema::judul_seksi("Titik survey"));
        if self.sp.ruj.titik.is_empty() {
            ui.colored_label(tema::redup(), "Belum ada titik.");
        }
        for (i, t) in self.sp.ruj.titik.iter_mut().enumerate() {
            ui.horizontal(|ui| {
                ubah |= ui.checkbox(&mut t.tampak, "").on_hover_text("Tampilkan").changed();
                ubah |= ui.color_edit_button_srgb(&mut t.warna).changed();
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button("✕").on_hover_text("Hapus dari proyek").clicked() {
                        hapus = Some((Jenis::Titik, i));
                    }
                    ui.add(egui::Label::new(format!("{} · {} titik", t.t.nama, js::ribuan(t.t.x.len()))).truncate());
                });
            });
            ui.horizontal(|ui| {
                ui.label("Warna");
                egui::ComboBox::from_id_salt(("warna_titik", i)).selected_text(if t.menurut.is_empty() { "1 warna" } else { &t.menurut }).width(110.0).show_ui(ui, |ui| {
                    ubah |= ui.selectable_value(&mut t.menurut, String::new(), "1 warna").changed();
                    for c in t.t.kategori.keys() {
                        ubah |= ui.selectable_value(&mut t.menurut, c.clone(), c).changed();
                    }
                });
                ubah |= ui.checkbox(&mut t.label, "Label ID").on_hover_text("Tampil bila titiknya tidak lebih dari 600").changed();
            });
            if !t.t.catatan.is_empty() {
                ui.colored_label(tema::awas(), &t.t.catatan);
            }
        }
        ui.label(tema::judul_seksi("String"));
        if self.sp.ruj.tali.is_empty() {
            ui.colored_label(tema::redup(), "Belum ada string.");
        }
        for (i, t) in self.sp.ruj.tali.iter_mut().enumerate() {
            ui.horizontal(|ui| {
                ubah |= ui.checkbox(&mut t.tampak, "").on_hover_text("Tampilkan").changed();
                ubah |= ui.color_edit_button_srgb(&mut t.warna).changed();
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button("✕").on_hover_text("Hapus dari proyek").clicked() {
                        hapus = Some((Jenis::Tali, i));
                    }
                    ui.add(egui::Label::new(format!("{} · {} string", pangkal(&t.nama), js::ribuan(t.g.len()))).truncate()).on_hover_text(format!("{} titik", js::ribuan(t.n_titik())));
                });
            });
        }
        if ubah {
            self.rujukan_berubah();
        }
        if let Some((j, i)) = hapus {
            self.tanya_hapus_rujukan(j, i);
        }
        match aksi {
            1 => self.pilih_model(true),
            2 => self.pilih_titik(),
            3 => self.pilih_tali(),
            _ => {}
        }
    }
}
