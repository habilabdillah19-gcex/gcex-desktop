//! Data spasial dan data referensi yang tampil: topografi, desain pit, ortofoto, permukaan, wireframe, titik, string.
//! Permukaan disusun di latar dan diunggah sekali ke kartu grafis; garis dan titik mengikuti sayatan.
use crate::App;
use crate::render3d::{Isi, Ruas, Titik, TitikUv};
use crate::tampil::versi;
use bm_core::area::Area;
use bm_core::berkas::P3;
use bm_core::mesh::Mesh;
use bm_core::orto::Orto;
use bm_core::pilih::{hex, rgb};
use bm_core::rujukan::Rujukan;
use bm_core::sayatan::{Geom, Slab};
use bm_core::spasial::{self as sp, Atap, Bayang, Garis, TopoZ, Warna};
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Wujud {
    Muka,
    Garis,
    Dua,
}
pub const WUJUD: [(Wujud, &str, &str); 3] = [(Wujud::Muka, "surf", "Surface (permukaan)"), (Wujud::Garis, "line", "Garis (kontur / crest-toe)"), (Wujud::Dua, "both", "Surface + garis")];
pub const BAYANG: [(Bayang, &str, &str); 3] = [(Bayang::Kuat, "kuat", "Hillshade jelas"), (Bayang::Lembut, "lembut", "Hillshade lembut"), (Bayang::Rata, "plotly", "Tanpa bayangan")];
const GARIS_TOPO: [u8; 3] = [0x8d, 0x6e, 0x63];
pub const GARIS_PIT: [u8; 3] = [0xff, 0x7f, 0x0e];
impl Wujud {
    pub fn muka(self) -> bool {
        self != Wujud::Garis
    }
    pub fn garis(self) -> bool {
        self != Wujud::Muka
    }
}

/// Setelan panel Overlay; id-nya sama dengan HTML di `work.ui.v`.
#[derive(Debug, Clone, PartialEq)]
pub struct AturLapis {
    pub topo: bool,
    pub topo_wujud: Wujud,
    pub pit: bool,
    pub pit_wujud: Wujud,
    pub gradasi: bool,
    pub topo_warna: [u8; 3],
    pub pit_warna: [u8; 3],
    pub bayang: Bayang,
    /// hanya 150 m di sekitar data
    pub batas: bool,
    pub topo_op: f64,
    pub pit_op: f64,
    pub buka: bool,
    pub buka_m: f64,
    pub orto: bool,
    pub orto_datar: bool,
    pub orto_op: f64,
    /// solid tetap tampil (tembus) saat data dipotong sayatan
    pub solid: bool,
    /// string diproyeksikan ke bidang plan
    pub proyeksi: bool,
}
impl Default for AturLapis {
    fn default() -> Self {
        AturLapis {
            topo: false,
            topo_wujud: Wujud::Muka,
            pit: false,
            pit_wujud: Wujud::Muka,
            gradasi: false,
            topo_warna: rgb("#a7b58a"),
            pit_warna: rgb("#8ea4c8"),
            bayang: Bayang::Kuat,
            batas: true,
            topo_op: 0.5,
            pit_op: 0.75,
            buka: false,
            buka_m: 2.0,
            orto: false,
            orto_datar: false,
            orto_op: 1.0,
            solid: true,
            proyeksi: false,
        }
    }
}
impl AturLapis {
    pub fn dari_json(u: &Value) -> AturLapis {
        let b = AturLapis::default();
        let c = |k: &str, d: bool| u[k].as_bool().unwrap_or(d);
        let n = |k: &str, d: f64, lo: f64, hi: f64| u[k].as_f64().or(u[k].as_str().map(bm_core::js::parse_float)).filter(|v| v.is_finite()).map_or(d, |v| v.clamp(lo, hi));
        let w = |k: &str, d: [u8; 3]| u[k].as_str().map_or(d, rgb);
        let (s, l) = (c("ovTopoS", false), c("ovTopoL", false));
        AturLapis {
            topo: s || l,
            // `ovTopoMode` hanya ditulis native: wujud yang diingat selama topografi dimatikan
            topo_wujud: if s && l { Wujud::Dua } else if l { Wujud::Garis } else if s { Wujud::Muka } else { WUJUD.iter().find(|x| u["ovTopoMode"] == x.1).map_or(Wujud::Muka, |x| x.0) },
            pit: c("ovPit", false),
            pit_wujud: WUJUD.iter().find(|x| u["ovPitMode"] == x.1).map_or(Wujud::Muka, |x| x.0),
            gradasi: u["ovWarna"] == "grad",
            topo_warna: w("ovTopoCol", b.topo_warna),
            pit_warna: w("ovPitCol", b.pit_warna),
            bayang: BAYANG.iter().find(|x| u["ovShade"] == x.1).map_or(Bayang::Kuat, |x| x.0),
            batas: c("ovCrop", true),
            topo_op: n("ovOp", b.topo_op, 0.1, 1.0),
            pit_op: n("ovPitOp", b.pit_op, 0.1, 1.0),
            buka: c("ovBuka", false),
            buka_m: n("ovBukaM", b.buka_m, 0.0, 1000.0),
            orto: c("ovOrtho", false),
            orto_datar: u["orMode"] == "flat",
            orto_op: n("orOp", b.orto_op, 0.2, 1.0),
            solid: c("mdSolid", b.solid),
            proyeksi: c("stProj", b.proyeksi),
        }
    }
    pub fn ke_json(&self, u: &mut Value) {
        let t = |v: f64| json!(bm_core::js::angka(v));
        let kode = |w: Wujud| WUJUD.iter().find(|x| x.0 == w).unwrap().1;
        for (k, v) in [
            ("ovTopoS", json!(self.topo && self.topo_wujud.muka())),
            ("ovTopoL", json!(self.topo && self.topo_wujud.garis())),
            ("ovTopoMode", json!(kode(self.topo_wujud))),
            ("ovPit", json!(self.pit)),
            ("ovPitMode", json!(kode(self.pit_wujud))),
            ("ovWarna", json!(if self.gradasi { "grad" } else { "seragam" })),
            ("ovTopoCol", json!(hex(self.topo_warna))),
            ("ovPitCol", json!(hex(self.pit_warna))),
            ("ovShade", json!(BAYANG.iter().find(|x| x.0 == self.bayang).unwrap().1)),
            ("ovCrop", json!(self.batas)),
            ("ovOp", t(self.topo_op)),
            ("ovPitOp", t(self.pit_op)),
            ("ovBuka", json!(self.buka)),
            ("ovBukaM", t(self.buka_m)),
            ("ovOrtho", json!(self.orto)),
            ("orMode", json!(if self.orto_datar { "flat" } else { "drape" })),
            ("orOp", t(self.orto_op)),
            ("mdSolid", json!(self.solid)),
            ("stProj", json!(self.proyeksi)),
        ] {
            u[k] = v;
        }
    }
}

/// Topografi dan pit di koordinat lokal beserta permukaannya; dihitung sekali per data.
pub struct Dasar {
    pub topo: Garis,
    pub pit: Garis,
    pub tin_topo: Option<Arc<Mesh>>,
    pub tin_pit: Option<Arc<Mesh>>,
    pub topoz: TopoZ,
    /// topografi dan pit seutuhnya, tanpa dibatasi area data
    pub penuh: [Arc<Garis>; 2],
    versi: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Id {
    Topo,
    Pit,
    Orto,
    /// ortofoto di plan 2D
    Orto2d,
    Model(usize),
    /// sub-blok as-mined
    Tambang,
    /// solid vein yang tidak didaftarkan dan bagian rekonsiliasi
    Vein(usize),
}
#[derive(Clone)]
pub struct Muka {
    pub id: Id,
    pub versi: u64,
    pub isi: Arc<Isi>,
    pub op: f32,
}
/// Titik survey yang tampil: posisi, warna, letaknya di data (berkas, baris).
pub struct Penanda {
    pub p: P3,
    pub warna: [u8; 3],
    pub besar: f64,
    pub dari: (usize, usize),
}
/// Garis dan titik di sayatan yang sedang aktif.
#[derive(Default)]
pub struct Potongan {
    kunci: String,
    pub ruas: Vec<([P3; 2], [u8; 3], f32)>,
    pub titik: Vec<Penanda>,
    pub label: Vec<(P3, String, [u8; 3])>,
}

#[derive(Default)]
pub struct Spasial {
    pub atur: AturLapis,
    pub ruj: Rujukan,
    pub orto: Option<Arc<Orto>>,
    pub dasar: Option<Arc<Dasar>>,
    pub potongan: Potongan,
    /// keadaan `ruj` belum ditulis ke project
    pub ruj_kotor: bool,
    nomor: Option<u64>,
    pub versi_data: u64,
    pub versi_ruj: u64,
    kunci_dasar: String,
    menghitung_dasar: bool,
    muka: HashMap<Id, (String, u64, Arc<Isi>)>,
    jalan: HashSet<Id>,
    /// pilihan import: toleransi penyederhanaan garis (m), tepi ortofoto (m), resolusi ortofoto (m/piksel)
    pub tol: f64,
    pub margin: f64,
    pub res: f64,
}
impl Spasial {
    pub fn ada_topo(d: &Value) -> bool {
        d["topoData"].as_array().is_some_and(|a| !a.is_empty())
    }
    pub fn ada_pit(d: &Value) -> bool {
        d["pitData"].as_array().is_some_and(|a| !a.is_empty())
    }
    pub fn menghitung(&self) -> bool {
        self.menghitung_dasar || !self.jalan.is_empty()
    }
    /// Pekerjaan latar berhenti karena galat.
    pub fn bersihkan_macet(&mut self) {
        self.menghitung_dasar = false;
        self.jalan.clear();
    }
}

/// Garis kontur topografi dan jenjang pit di permukaan gabungan
fn warna_lin(pit: bool) -> ([u8; 3], f32) {
    if pit { ([0x1b, 0x2a, 0x4e], 2.0) } else { ([0x5a, 0x46, 0x30], 1.5) }
}
pub fn susun(m: &Mesh, w: &[[u8; 3]], off: [f64; 2], asal: P3, atap: Option<&Atap>) -> Isi {
    let l = |i: u32| -> P3 { let p = m.v[i as usize]; [p[0] - off[0], p[1] - off[1], p[2]] };
    let mut o = Vec::with_capacity(m.t.len() * 3);
    for (t, w) in m.t.iter().zip(w) {
        let q = t.map(l);
        if atap.is_some_and(|a| a.tertutup(std::array::from_fn(|k| (q[0][k] + q[1][k] + q[2][k]) / 3.0))) {
            continue;
        }
        o.extend(q.map(|p| Titik { pos: std::array::from_fn(|k| (p[k] - asal[k]) as f32), warna: [w[0], w[1], w[2], 255] }));
    }
    Isi { asal, segitiga: o, tekstur: None }
}
/// Ortofoto dibentangkan di atas segitiga topografi, atau pada bidang datar setinggi `z`.
fn bentang(o: &Arc<Orto>, topo: Option<&Mesh>, z: f64, off: [f64; 2], asal: P3, atap: Option<&Atap>) -> Isi {
    let (x0, y0) = (o.e0 - o.dx / 2.0 - off[0], o.n0 + o.dy / 2.0 - off[1]);
    let (lw, lh) = (o.w as f64 * o.dx, o.h as f64 * o.dy);
    let t = |p: P3| TitikUv { pos: std::array::from_fn(|k| (p[k] - asal[k]) as f32), uv: [((p[0] - x0) / lw) as f32, ((y0 - p[1]) / lh) as f32] };
    let mut v = vec![];
    match topo {
        Some(m) => {
            for s in &m.t {
                let q = s.map(|i| m.v[i as usize]);
                let di_luar = q.iter().all(|p| p[0] < x0) || q.iter().all(|p| p[0] > x0 + lw) || q.iter().all(|p| p[1] > y0) || q.iter().all(|p| p[1] < y0 - lh);
                if di_luar || atap.is_some_and(|a| a.tertutup(std::array::from_fn(|k| (q[0][k] + q[1][k] + q[2][k]) / 3.0))) {
                    continue;
                }
                v.extend(q.map(|p| t([p[0], p[1], p[2] + 0.3])));
            }
        }
        None => {
            let s = [[x0, y0, z], [x0 + lw, y0, z], [x0 + lw, y0 - lh, z], [x0, y0 - lh, z]];
            v.extend([0, 1, 2, 0, 2, 3].map(|i| t(s[i])));
        }
    }
    Isi { asal, segitiga: vec![], tekstur: Some((o.clone(), v)) }
}

impl App {
    /// Data project baru dibuka: setelan, data referensi, dan ortofotonya dibaca.
    pub fn baca_spasial(&mut self) {
        let Some(p) = &self.proyek else { return };
        self.sp.atur = AturLapis::dari_json(&p.work["ui"]["v"]);
        if self.sp.nomor == Some(self.nomor) {
            return;
        }
        let (r, galat) = Rujukan::dari_json(&p.work["md"]);
        let orto = p.data.get("orthoImg").filter(|o| o.is_object());
        self.sp = Spasial { atur: self.sp.atur.clone(), nomor: Some(self.nomor), ruj: r, orto: orto.and_then(Orto::dari_json).map(Arc::new), versi_ruj: versi(), tol: 0.25, margin: 250.0, res: 1.0, ..Default::default() };
        if orto.is_some() && self.sp.orto.is_none() {
            self.kabar("Ortofoto di proyek ini tidak terbaca. Import ulang filenya.", true);
        }
        if !galat.is_empty() {
            self.kabar(format!("Sebagian data referensi tidak terbaca: {}", galat.join("; ")), true);
        }
    }
    /// Data referensi yang berubah ditulis ke `work.md`.
    pub fn catat_rujukan(&mut self) {
        let Some(p) = self.proyek.as_mut().filter(|_| std::mem::take(&mut self.sp.ruj_kotor)) else { return };
        let w = Arc::make_mut(&mut p.work);
        let r = &self.sp.ruj;
        w["md"] = r.ke_json();
        w["hasMd"] = json!(!r.kosong());
        w["nMd"] = json!([r.muka.len(), r.titik.len()]);
    }
    pub fn rujukan_berubah(&mut self) {
        self.sp.versi_ruj = versi();
        self.sp.ruj_kotor = true;
        self.tampilan_berubah();
    }

    fn kunci_dasar(&self) -> String {
        format!("{}|{}|{:?}|{}", self.nomor, self.sp.versi_data, self.v.area, self.sp.atur.batas)
    }
    /// Tanda data yang menyusun permukaan; berubah bila topografi, pit, atau acuan koordinatnya berganti.
    pub fn tanda_dasar(&self) -> u64 {
        self.sp.dasar.as_ref().map_or(0, |d| d.versi)
    }
    /// Permukaan topografi untuk data yang sekarang; `None` = belum selesai disusun.
    pub fn dasar_kini(&self) -> Option<Arc<Dasar>> {
        self.sp.dasar.clone().filter(|_| !self.sp.menghitung_dasar && self.sp.kunci_dasar == self.kunci_dasar())
    }
    /// Tiap frame: susun ulang di latar apa yang datanya berubah. Yang lama tetap tampil sampai yang baru siap.
    pub fn perbarui_lapis(&mut self) {
        let Some(p) = &self.proyek else { return };
        let (ar, k) = (self.v.area, self.kunci_dasar());
        if !self.sp.menghitung_dasar && self.sp.kunci_dasar != k {
            let (data, batas, nomor) = (p.data.clone(), self.sp.atur.batas, self.nomor);
            let kerja = move || {
                let g = |k: &str| bm_core::permukaan::garis(data.get(k));
                let (topo, pit) = (g("topoData"), g("pitData"));
                let penuh = [&topo, &pit].map(|g| sp::lokal(g, &ar, false));
                let topoz = TopoZ::dari(&penuh[0]);
                let (topo, pit) = (sp::lokal(&topo, &ar, batas), sp::lokal(&pit, &ar, batas));
                Dasar { tin_topo: sp::tin_tampil(&topo).map(Arc::new), tin_pit: sp::tin_tampil(&sp::rapat(&pit, 2.0)).map(Arc::new), topoz, topo, pit, penuh: penuh.map(Arc::new), versi: versi() }
            };
            self.sp.kunci_dasar = k;
            self.sp.menghitung_dasar = true;
            self.kerja.terpisah(move |_| {
                let d = kerja();
                Box::new(move |a: &mut App| {
                    a.sp.menghitung_dasar = false;
                    if a.nomor == nomor {
                        a.sp.dasar = Some(Arc::new(d));
                    }
                })
            });
        }
        let ada: Vec<(Id, String, Box<dyn FnOnce() -> Isi + Send>)> = self.rencana();
        self.sp.muka.retain(|i, _| ada.iter().any(|x| x.0 == *i));
        for (id, k, f) in ada {
            if self.sp.jalan.contains(&id) || self.sp.muka.get(&id).is_some_and(|m| m.0 == k) {
                continue;
            }
            self.sp.jalan.insert(id);
            let nomor = self.nomor;
            self.kerja.terpisah(move |_| {
                let isi = Arc::new(f());
                Box::new(move |a: &mut App| {
                    if a.nomor == nomor {
                        a.sp.jalan.remove(&id);
                        a.sp.muka.insert(id, (k, versi(), isi));
                    }
                })
            });
        }
    }
    /// Permukaan yang harus ada sekarang, dengan kunci isinya.
    #[allow(clippy::type_complexity)]
    fn rencana(&self) -> Vec<(Id, String, Box<dyn FnOnce() -> Isi + Send>)> {
        let (s, ar) = (&self.sp, self.v.area);
        let u = &s.atur;
        let mut o: Vec<(Id, String, Box<dyn FnOnce() -> Isi + Send>)> = vec![];
        let asal: P3 = std::array::from_fn(|k| (ar.g[2 * k] + ar.g[2 * k + 1]) / 2.0);
        if self.v.dua_d {
            // yang 3D dipertahankan supaya kembali ke 3D langsung tampil
            for (id, (k, _, isi)) in &s.muka {
                let isi = isi.clone();
                o.push((*id, k.clone(), Box::new(move || Isi { asal: isi.asal, ..Default::default() })));
            }
            if let Some(g) = s.orto.clone().filter(|_| u.orto) {
                o.retain(|x| x.0 != Id::Orto2d);
                o.push((Id::Orto2d, format!("{}|{:?}", s.versi_data, ar.off), Box::new(move || bentang(&g, None, asal[2], ar.off, asal, None))));
            }
            return o;
        }
        // atap = blok yang sedang tampil
        let atap = self.v.hasil.clone().filter(|_| u.buka && self.v.tampak).zip(self.v.model().cloned());
        let ka = atap.as_ref().map_or(String::new(), |a| format!("{}|{}", a.0.versi, u.buka_m));
        let tepi = u.buka_m;
        let buat_atap = move |a: Option<(Arc<crate::tampil::Hasil>, Arc<bm_core::model::Model>)>| a.and_then(|(h, m)| Atap::dari(&m, &h.pilihan.idx, ar.off, tepi));
        let bayang = u.bayang;
        if let Some(d) = &s.dasar {
            let topo = [(Id::Topo, u.topo && u.topo_wujud.muka(), &d.tin_topo, u.topo_warna, sp::BUMI), (Id::Pit, u.pit && u.pit_wujud.muka(), &d.tin_pit, u.pit_warna, sp::TANAH)];
            for (id, on, m, w, skala) in topo {
                let Some(m) = m.clone().filter(|_| on) else { continue };
                let (atap, w) = (atap.clone(), if u.gradasi { Warna::Gradasi(skala) } else { Warna::Satu(w) });
                o.push((id, format!("{}|{w:?}|{bayang:?}|{ka}", d.versi), Box::new(move || susun(&m, &sp::bayangan(&m, w, bayang), [0.0; 2], asal, buat_atap(atap).as_ref()))));
            }
            if let Some(g) = s.orto.clone().filter(|_| u.orto) {
                let topo = d.tin_topo.clone().filter(|_| !u.orto_datar);
                let (atap, z) = (atap.clone(), ar.g[5].ceil() + 5.0);
                o.push((Id::Orto, format!("{}|{}|{}|{ka}", d.versi, s.versi_data, topo.is_some()), Box::new(move || bentang(&g, topo.as_deref(), z, ar.off, asal, buat_atap(atap).as_ref()))));
            }
        }
        for (i, m) in s.ruj.muka.iter().enumerate().filter(|m| m.1.tampak && (!self.v.say.potong || u.solid)) {
            // permukaan gabungan Topo × Pit: dua warna menurut asal segitiganya
            if let Some(asal_t) = m.lain.contains_key("gab").then(|| bm_core::topopit::asal(m)).flatten() {
                let g = |c, s| if u.gradasi { Warna::Gradasi(s) } else { Warna::Satu(c) };
                let (wt, wp) = (g(u.topo_warna, sp::GAB_TOPO), g(u.pit_warna, sp::GAB_PIT));
                let (t, atap) = (m.m.clone(), atap.clone());
                let k = format!("gab|{:p}|{wt:?}|{wp:?}|{bayang:?}|{:?}|{ka}", Arc::as_ptr(&t), ar.off);
                let warna = move || {
                    let (a, b) = (sp::bayangan(&t, wt, bayang), sp::bayangan(&t, wp, bayang));
                    let w: Vec<_> = asal_t.iter().zip(a.into_iter().zip(b)).map(|(pit, (a, b))| if *pit { b } else { a }).collect();
                    susun(&t, &w, ar.off, asal, buat_atap(atap).as_ref())
                };
                o.push((Id::Model(i), k, Box::new(warna)));
                continue;
            }
            let (t, w, atap) = (m.m.clone(), Warna::Satu(m.warna), atap.clone().filter(|_| m.permukaan));
            let b = if m.permukaan { bayang } else { Bayang::Lembut };
            let k = format!("{:p}|{w:?}|{b:?}|{:?}|{}", Arc::as_ptr(&t), ar.off, if atap.is_some() { &ka } else { "" });
            o.push((Id::Model(i), k, Box::new(move || susun(&t, &sp::bayangan(&t, w, b), ar.off, asal, buat_atap(atap).as_ref()))));
        }
        o
    }
    /// Lapisan yang digambar sekarang. Desain pit sebelum topografi supaya terlihat di bawahnya.
    pub fn muka_tampil(&self) -> Vec<Muka> {
        let u = &self.sp.atur;
        let g = self.v.say.geom(&self.v.area);
        let mut o: Vec<Muka> = self
            .sp
            .muka
            .iter()
            .filter(|(id, _)| if self.v.dua_d { **id == Id::Orto2d && g.datar } else { **id != Id::Orto2d })
            .map(|(&id, (_, v, isi))| {
                let op = match id {
                    Id::Topo => u.topo_op,
                    Id::Pit => u.pit_op,
                    Id::Orto | Id::Orto2d | Id::Tambang | Id::Vein(_) => u.orto_op,
                    Id::Model(i) => self.sp.ruj.muka.get(i).map_or(0.0, |m| if self.v.say.potong { m.op.min(0.25) } else { m.op }),
                };
                Muka { id, versi: *v, isi: isi.clone(), op: op as f32 }
            })
            .collect();
        // sub-blok as-mined di atas orthofoto (2D) dan sebelum permukaan tembus pandang (3D)
        o.extend(self.tb.gambar.muka.iter().map(|(v, isi, op)| Muka { id: Id::Tambang, versi: *v, isi: isi.clone(), op: *op }));
        if !self.v.dua_d {
            o.extend(self.sv.muka().iter().enumerate().map(|(i, m)| Muka { id: Id::Vein(i), versi: m.versi, isi: m.isi.clone(), op: m.op }));
        }
        o.sort_by_key(|m| match m.id {
            Id::Vein(i) => i as i64 - 1_000_000,
            Id::Model(i) => i as i64,
            Id::Pit => i64::MAX - 3,
            Id::Topo => i64::MAX - 2,
            Id::Orto | Id::Orto2d => i64::MAX - 1,
            Id::Tambang => i64::MIN,
        });
        o
    }

    /// Nama dan warna data yang sedang tampil, untuk legenda.
    pub fn legenda_lapis(&self) -> Vec<(String, [u8; 3])> {
        let (u, r) = (&self.sp.atur, &self.sp.ruj);
        let Some(p) = &self.proyek else { return vec![] };
        let mut o = self.tb.gambar.legenda.clone();
        for (on, w, n, c, garis) in [(u.topo && Spasial::ada_topo(&p.data), u.topo_wujud, "Topografi", u.topo_warna, GARIS_TOPO), (u.pit && Spasial::ada_pit(&p.data), u.pit_wujud, "Desain pit", u.pit_warna, GARIS_PIT)] {
            if on && !self.v.dua_d {
                o.push((n.to_string(), if w.muka() { c } else { garis }));
            }
        }
        for m in r.muka.iter().filter(|m| m.tampak) {
            if m.lain.contains_key("gab") {
                o.extend([("Topografi (gabungan)".into(), u.topo_warna), ("Desain pit (gabungan)".into(), u.pit_warna)]);
            } else {
                o.push((m.m.nama.clone(), m.warna));
            }
        }
        if !self.v.dua_d {
            o.extend(self.garis_gabungan().into_iter().flatten().filter(|l| !l.g.is_empty()).map(|l| (l.nama.to_string(), warna_lin(l.pit).0)));
        }
        if !self.v.dua_d {
            o.extend(self.sv.muka().iter().map(|m| (m.nama.clone(), m.warna)));
        }
        o.extend(r.tali.iter().filter(|m| m.tampak).map(|m| (m.nama.clone(), m.warna)));
        o
    }

    /// Garis dan titik untuk sayatan sekarang.
    pub fn perbarui_potongan(&mut self) {
        let (v, s) = (&self.v, &self.sp);
        let slab = v.slab();
        let g = v.say.geom(&v.area);
        let k = format!("{slab:?}|{g:?}|{}|{}|{}|{:?}|{:?}|{}|{:?}", v.dua_d, v.say.profil, s.versi_ruj, s.atur, s.dasar.as_ref().map(|d| d.versi), v.say.pos, v.area.off);
        if s.potongan.kunci != k {
            let p = potong(&v.area, &s.atur, &s.ruj, s.dasar.as_deref(), v.dua_d, &slab, &v.say.slab(&v.area), v.say.profil, &g, v.say.pos);
            let mut p = p;
            if !v.dua_d {
                for l in self.garis_gabungan().into_iter().flatten() {
                    let (w, tebal) = warna_lin(l.pit);
                    p.ruas.extend(l.g.iter().flat_map(|g| g.windows(2)).map(|q| ([q[0], q[1]], w, tebal)));
                }
            }
            self.sp.potongan = Potongan { kunci: k, ..p };
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn potong(ar: &Area, u: &AturLapis, r: &Rujukan, d: Option<&Dasar>, dua_d: bool, slab: &[Slab], penuh: &[Slab], profil: bool, g: &Geom, pos: f64) -> Potongan {
    let mut o = Potongan::default();
    let l = |p: P3| [p[0] - ar.off[0], p[1] - ar.off[1], p[2]];
    if let Some(d) = d {
        for (on, w, s, warna, tebal) in [(u.topo, u.topo_wujud, &d.topo, GARIS_TOPO, 1.5), (u.pit, u.pit_wujud, &d.pit, GARIS_PIT, 2.5)] {
            if on && w.garis() && !dua_d {
                o.ruas.extend(s.iter().flat_map(|p| p.windows(2)).map(|w| ([w[0], w[1]], warna, tebal)));
            }
        }
        if profil && !g.datar {
            let batas = penuh.get(1).map(|b| [b.lo, b.hi]);
            const PROFIL_TOPO: [u8; 3] = [0x6d, 0x4c, 0x41];
            // permukaan yang tidak bisa disusun (kurang dari satu segitiga): perpotongan string
            match &d.tin_topo {
                Some(m) => o.ruas.extend(sp::profil_muka(m, g, pos, penuh.get(1..).unwrap_or(&[])).into_iter().map(|r| (r, PROFIL_TOPO, 2.5))),
                None => o.ruas.extend(sp::profil(&d.topo, g, pos, batas).windows(2).map(|w| ([w[0], w[1]], PROFIL_TOPO, 2.5))),
            }
            match &d.tin_pit {
                Some(m) => o.ruas.extend(sp::profil_muka(m, g, pos, penuh.get(1..).unwrap_or(&[])).into_iter().map(|r| (r, GARIS_PIT, 2.5))),
                None => o.ruas.extend(sp::profil(&d.pit, g, pos, batas).into_iter().map(|p| ([p, p], GARIS_PIT, 6.0))),
            }
        }
    }
    if !slab.is_empty() {
        for m in r.muka.iter().filter(|m| m.tampak) {
            o.ruas.extend(sp::iris(&m.m, ar.off, slab).into_iter().map(|s| (s, m.warna, 3.0)));
        }
    }
    let rata = u.proyeksi && dua_d && g.datar;
    for t in r.tali.iter().filter(|t| t.tampak) {
        for w in t.g.iter().flat_map(|r| r.p.windows(2)) {
            let s = [l(w[0]), l(w[1])];
            let s = if rata { Some(s.map(|p| [p[0], p[1], pos])) } else if u.proyeksi || slab.is_empty() { Some(s) } else { sp::potong_ruas(s[0], s[1], slab) };
            o.ruas.extend(s.map(|s| (s, t.warna, t.tebal as f32)));
        }
    }
    for (i, t) in r.titik.iter().enumerate().filter(|t| t.1.tampak) {
        let kat = t.t.kategori.get(&t.menurut);
        let ada: Vec<usize> = (0..t.t.x.len()).filter(|&k| { let p = l([t.t.x[k], t.t.y[k], t.t.z[k]]); slab.iter().all(|s| (s.lo..=s.hi).contains(&s.jarak(p))) }).collect();
        let mut nama: Vec<&str> = kat.map(|c| ada.iter().map(|&k| c[k].as_str()).collect::<HashSet<_>>().into_iter().collect()).unwrap_or_default();
        nama.sort();
        let warna = |k: usize| match kat {
            Some(c) if nama.len() <= 12 => rgb(bm_core::rujukan::PALET_TITIK[nama.binary_search(&c[k].as_str()).unwrap_or(0)]),
            _ => t.warna,
        };
        for &k in &ada {
            let p = l([t.t.x[k], t.t.y[k], t.t.z[k]]);
            o.titik.push(Penanda { p, warna: warna(k), besar: t.besar, dari: (i, k) });
            if t.label && ada.len() <= 600 && !t.t.id[k].is_empty() {
                o.label.push((p, t.t.id[k].clone(), warna(k)));
            }
        }
    }
    o
}
impl Potongan {
    /// Ruas untuk kartu grafis, relatif terhadap `asal`.
    pub fn gpu(&self, asal: P3) -> impl Iterator<Item = Ruas> + '_ {
        let t = move |p: P3| -> [f32; 3] { std::array::from_fn(|k| (p[k] - asal[k]) as f32) };
        let w = |c: [u8; 3]| [c[0], c[1], c[2], 255];
        let garis = self.ruas.iter().map(move |(s, c, l)| Ruas { a: t(s[0]), b: t(s[1]), warna: w(*c), tebal: *l });
        let titik = self.titik.iter().flat_map(move |q| {
            let r = |besar: f64, c: [u8; 3]| Ruas { a: t(q.p), b: t(q.p), warna: w(c), tebal: besar as f32 };
            [r(q.besar + 2.0, [255; 3]), r(q.besar, q.warna)]
        });
        garis.chain(titik)
    }
}
