//! Solid Vein Aktual: tubuh vein yang benar-benar tergali, dibangun dari poligon per flitch dan titik pick-up atap (`svein_bm.js`,
//! `svbool_bm.js`, `svrek_bm.js`). Datanya di project ada di `bx.ui.sv`; geometri solid tidak disimpan, dibangun ulang saat perlu.
//! Poligon dalam koordinat lokal (dunia − titik asal project), titik atap dalam koordinat dunia.
mod bangun;
pub mod boolean;
pub mod geometri;
pub mod laporan;
pub use bangun::{Bangun, Pulau, Tampal, Uni, bangun};

use crate::berkas::P3;
use crate::asmined::{Titik, impor, teks};
use crate::berkas::{ekstensi, teks_utf8};
use crate::js::{self, to_fixed};
use crate::poligon::P2;
use crate::setelan::angka;
use geometri::{Cara, bersih, garis_luar};
use indexmap::IndexMap;
use serde_json::{Map, Value, json};
use std::collections::BTreeSet;

pub const PALET: [&str; 8] = ["#c0392b", "#8e44ad", "#d35400", "#16a085", "#2980b9", "#7f8c8d", "#27ae60", "#f39c12"];

/// `f2`: paling banyak dua desimal, tanpa nol di belakang
pub fn f2(v: f64) -> String {
    js::angka(js::r_fixed(v, 2))
}
fn sisa(v: &Value, dikenal: &[&str]) -> Map<String, Value> {
    v.as_object().into_iter().flatten().filter(|(k, _)| !dikenal.contains(&k.as_str())).map(|(k, v)| (k.clone(), v.clone())).collect()
}
fn gabung(o: Value, lain: &Map<String, Value>) -> Value {
    let Value::Object(mut o) = o else { return o };
    lain.iter().for_each(|(k, v)| drop(o.insert(k.clone(), v.clone())));
    Value::Object(o)
}
fn larik(v: &Value) -> impl Iterator<Item = &Value> {
    v.as_array().into_iter().flatten()
}
fn daftar_teks(v: &Value) -> Vec<String> {
    larik(v).map(|x| teks(Some(x))).collect()
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ZAtap {
    Tin,
    Idw,
    Datar,
}
/// Parameter solid satu periode
#[derive(Debug, Clone, PartialEq)]
pub struct Param {
    /// jarak sambung maksimum antar flitch
    pub jarak: f64,
    /// sisi terpanjang garis luar otomatis
    pub sisi: f64,
    pub z: ZAtap,
    pub radius: f64,
    /// pita RL titik tanpa flitch
    pub tol: f64,
    pub atap_titik: bool,
    pub cara: Cara,
    pub sg: f64,
    pub daftar: bool,
    pub snap: bool,
    pub gabung: bool,
    pub kumulatif: bool,
    pub satukan: bool,
    lain: Map<String, Value>,
}
const KUNCI_PAR: [&str; 13] = ["dmax", "aEdge", "zMode", "rIdw", "zTol", "capPts", "method", "sg", "reg", "snap", "gab", "kum", "uni"];
impl Param {
    /// `tebal` = tinggi flitch aktif, `sg` = SG block model
    pub fn dari(v: &Value, tebal: f64, sg: f64) -> Param {
        let f = |k: &str, d: f64| match v.get(k) {
            None => d,
            x => angka(x).unwrap_or(0.0),
        };
        let b = |k: &str| v[k] != false;
        let tebal = js::r_fixed(tebal, 3);
        let tebal = if tebal.is_finite() && tebal != 0.0 { tebal } else { 1.5 };
        Param {
            jarak: f("dmax", 3.0),
            sisi: f("aEdge", 12.0),
            z: match v["zMode"].as_str() {
                Some("idwr") => ZAtap::Idw,
                Some("flat") => ZAtap::Datar,
                _ => ZAtap::Tin,
            },
            radius: f("rIdw", 6.0),
            tol: f("zTol", js::r_fixed(tebal / 2.0, 3)),
            atap_titik: b("capPts"),
            cara: match v["method"].as_str() {
                Some("equi") => Cara::Equi,
                Some("prop") => Cara::Prop,
                _ => Cara::Min,
            },
            sg: f("sg", if sg > 0.0 { sg } else { 2.6 }),
            daftar: b("reg"),
            snap: b("snap"),
            gabung: b("gab"),
            kumulatif: v["kum"] == true,
            satukan: b("uni"),
            lain: sisa(v, &KUNCI_PAR),
        }
    }
    fn ke(&self) -> Value {
        let z = match self.z {
            ZAtap::Tin => "idw",
            ZAtap::Idw => "idwr",
            ZAtap::Datar => "flat",
        };
        let cara = match self.cara {
            Cara::Min => "min",
            Cara::Equi => "equi",
            Cara::Prop => "prop",
        };
        let n = js::nilai;
        let o = json!({"dmax": n(self.jarak), "aEdge": n(self.sisi), "zMode": z, "rIdw": n(self.radius), "zTol": n(self.tol), "capPts": self.atap_titik, "method": cara,
            "sg": n(self.sg), "reg": self.daftar, "snap": self.snap, "gab": self.gabung, "kum": self.kumulatif, "uni": self.satukan});
        gabung(o, &self.lain)
    }
    /// Sisi terpanjang yang dipakai: isian kosong / nol = 12 m
    pub fn tol_pakai(&self) -> f64 {
        if self.tol.is_finite() && self.tol != 0.0 { self.tol } else { 0.75 }
    }
    pub fn sisi_pakai(&self) -> f64 {
        if self.sisi != 0.0 { self.sisi } else { 12.0 }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Poligon {
    pub id: String,
    pub nama: String,
    pub b: [f64; 2],
    pub p: Vec<P2>,
    /// `digit`, `am`, `db`, `auto`
    pub sumber: String,
    pub aktif: bool,
    kunci: String,
    lain: Map<String, Value>,
}
fn kunci_bentuk(p: &[P2]) -> String {
    p.iter().map(|q| to_fixed(q[0], 2) + "," + &to_fixed(q[1], 2)).collect::<Vec<_>>().join(";")
}
impl Poligon {
    fn dari(v: &Value) -> Option<Poligon> {
        Some(Poligon {
            id: teks(v.get("id")),
            nama: teks(v.get("name")),
            b: [angka(v.get("top"))?, angka(v.get("bot"))?],
            p: larik(&v["pts"]).filter_map(|q| Some([angka(q.get(0))?, angka(q.get(1))?])).collect(),
            sumber: teks(v.get("src")),
            aktif: v["on"] != false,
            kunci: teks(v.get("key")),
            lain: sisa(v, &["id", "top", "bot", "pts", "key", "src", "name", "on"]),
        })
    }
    fn ke(&self) -> Value {
        let p: Vec<Vec<Value>> = self.p.iter().map(|q| js::larik(q)).collect();
        gabung(json!({"id": self.id, "top": js::nilai(self.b[0]), "bot": js::nilai(self.b[1]), "pts": p, "key": self.kunci, "src": self.sumber, "name": self.nama, "on": self.aktif}), &self.lain)
    }
    pub fn label(&self) -> &str {
        if self.nama.is_empty() { &self.id } else { &self.nama }
    }
    pub fn luas(&self) -> f64 {
        crate::poligon::luas(&self.p)
    }
    pub fn asal(&self) -> &str {
        match self.sumber.as_str() {
            "am" => "as-mined",
            "db" => "dig block",
            "auto" => "garis luar",
            s => s,
        }
    }
}

/// Ringkasan solid yang disimpan (tanpa geometri)
#[derive(Debug, Clone, PartialEq)]
pub struct Hasil {
    pub waktu: String,
    pub n_tri: usize,
    pub awas: Vec<String>,
    pub info: Vec<String>,
    pub tampal: Vec<Tampal>,
    pub pulau: Vec<Pulau>,
    pub uni: Option<Uni>,
}
impl Hasil {
    fn dari(v: &Value) -> Option<Hasil> {
        v.is_object().then(|| Hasil {
            waktu: teks(v.get("date")),
            n_tri: js::parse_float(&teks(v.get("nTri"))) as usize,
            awas: daftar_teks(&v["warn"]),
            info: daftar_teks(&v["info"]),
            tampal: larik(&v["ovl"]).map(Tampal::dari).collect(),
            pulau: larik(&v["IS"]).map(Pulau::dari).collect(),
            uni: Uni::dari(&v["uni"]),
        })
    }
    fn ke(&self) -> Value {
        json!({"date": self.waktu, "nTri": self.n_tri, "warn": self.awas, "info": self.info, "ovl": self.tampal.iter().map(Tampal::ke).collect::<Vec<_>>(),
            "IS": self.pulau.iter().map(Pulau::ke).collect::<Vec<_>>(), "uni": self.uni.as_ref().map(Uni::ke)})
    }
    /// Volume pulau yang tertutup; volume pulau terbuka tidak berarti (HTML ikut menjumlahkannya)
    pub fn volume(&self) -> f64 {
        self.pulau.iter().filter(|p| p.tertutup).fold(0.0, |s, p| s + p.vol)
    }
}

/// Pilihan rekonsiliasi dengan wireframe model
#[derive(Debug, Clone, PartialEq)]
pub struct Rek {
    pub model: Vec<String>,
    /// lebar zona penilaian ore loss
    pub lebar: f64,
    /// tampilkan: tergali, dilusi, ore loss
    pub tampak: [bool; 3],
}
impl Rek {
    fn dari(v: &Value) -> Rek {
        Rek { model: daftar_teks(&v["mods"]), lebar: angka(v.get("buf")).filter(|b| *b >= 0.0).unwrap_or(3.0), tampak: laporan::BAGIAN.map(|b| v["show"][b.kode] != false) }
    }
    fn ke(&self) -> Value {
        let t: Map<String, Value> = laporan::BAGIAN.iter().zip(self.tampak).map(|(b, t)| (b.kode.into(), t.into())).collect();
        json!({"mods": self.model, "buf": js::nilai(self.lebar), "show": t})
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Periode {
    pub id: String,
    pub nama: String,
    pub dari: String,
    pub sampai: String,
    pub poligon: Vec<Poligon>,
    pub par: Param,
    pub hasil: Option<Hasil>,
    /// poligon / parameter berubah sesudah solid dibangun
    pub basi: bool,
    pub rek: Rek,
    pub hasil_rek: Option<laporan::Rekon>,
    lain: Map<String, Value>,
}
impl Periode {
    fn baru(id: String, nama: String, tebal: f64, sg: f64) -> Periode {
        Periode::dari(&json!({"id": id, "name": nama}), tebal, sg)
    }
    fn dari(v: &Value, tebal: f64, sg: f64) -> Periode {
        Periode {
            id: teks(v.get("id")),
            nama: teks(v.get("name")),
            dari: teks(v.get("from")),
            sampai: teks(v.get("to")),
            poligon: larik(&v["polys"]).filter_map(Poligon::dari).collect(),
            par: Param::dari(&v["par"], tebal, sg),
            hasil: Hasil::dari(&v["res"]),
            basi: v["stale"] == true,
            rek: Rek::dari(&v["rek"]),
            hasil_rek: laporan::Rekon::dari(&v["rekRes"]),
            lain: sisa(v, &["id", "name", "from", "to", "polys", "par", "res", "stale", "rek", "rekRes"]),
        }
    }
    fn ke(&self) -> Value {
        let o = json!({"id": self.id, "name": self.nama, "from": self.dari, "to": self.sampai, "polys": self.poligon.iter().map(Poligon::ke).collect::<Vec<_>>(), "par": self.par.ke(),
            "res": self.hasil.as_ref().map(Hasil::ke), "stale": self.basi, "rek": self.rek.ke(), "rekRes": self.hasil_rek.as_ref().map(laporan::Rekon::ke)});
        gabung(o, &self.lain)
    }
    /// `addPoly`: `false` = kurang dari 3 titik atau bentuk & flitch yang sama sudah ada
    pub fn tambah(&mut self, p: &[P2], b: [f64; 2], sumber: &str, nama: String, id: String) -> bool {
        let p = bersih(p);
        let kunci = kunci_bentuk(&p);
        if p.len() < 3 || self.poligon.iter().any(|x| x.kunci == kunci && (x.b[0] - b[0]).abs() < 1e-6) {
            return false;
        }
        self.poligon.push(Poligon { id, nama, b: b.map(|v| js::r_fixed(v, 4)), p, sumber: sumber.into(), aktif: true, kunci, lain: Map::new() });
        self.basi = true;
        true
    }
    /// Bentuk hasil sunting; poligon garis luar otomatis menjadi hasil digit. `false` = kurang dari 3 titik
    pub fn ubah_bentuk(&mut self, id: &str, p: &[P2]) -> bool {
        let p = bersih(p);
        let Some(x) = self.poligon.iter_mut().find(|x| x.id == id).filter(|_| p.len() >= 3) else { return false };
        x.kunci = kunci_bentuk(&p);
        x.p = p;
        if x.sumber == "auto" {
            x.sumber = "digit".into();
        }
        self.basi = true;
        true
    }
}

/// Berkas titik atap: banyak titik, rentang Z, flitch
#[derive(Debug, Clone, PartialEq)]
pub struct Berkas {
    pub nama: String,
    pub n: usize,
    pub z: Option<[f64; 2]>,
    pub b: Option<[f64; 2]>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Saring {
    /// berkas yang dimatikan
    pub mati: BTreeSet<String>,
    /// flitch isian tangan per berkas
    pub flitch: IndexMap<String, [Option<f64>; 2]>,
    pub z: [Option<f64>; 2],
    lain: Map<String, Value>,
}

/// `BX.ui.sv`
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Vein {
    pub periode: Vec<Periode>,
    pub aktif: String,
    pub saring: Saring,
    pub titik: Vec<Titik>,
    /// flitch kerja milik menu ini sendiri
    pub flitch: Option<[f64; 2]>,
    lain: Map<String, Value>,
}

/// `flParse`: RL flitch dari nama berkas, mis. `ACT_SO261108OB_235-5_234_Z4.csv` = 235,5–234
pub fn flitch_nama(n: &str) -> Option<[f64; 2]> {
    impor::dari_nama(n).b
}
/// `fname`
pub fn berkas(q: &Titik) -> &str {
    [&q.berkas, &q.kode].into_iter().find(|s| !s.is_empty()).map_or("(tanpa nama)", String::as_str)
}
fn pendek(n: &str) -> String {
    let n = n.rsplit_once('.').filter(|(_, e)| !e.is_empty()).map_or(n, |a| a.0);
    if n.chars().count() > 22 { n.chars().take(20).collect::<String>() + "…" } else { n.into() }
}

impl Vein {
    pub fn dari(v: Option<&Value>, tebal: f64, sg: f64) -> Vein {
        let z = Value::Null;
        let v = v.unwrap_or(&z);
        let f = &v["filt"];
        let b = [angka(v["lv"].get("top")), angka(v["lv"].get("bot"))];
        let isian = |k: &str| f.get(k).map(|x| x.as_f64().unwrap_or_else(|| js::parse_float(&teks(Some(x))))).filter(|x| x.is_finite());
        Vein {
            periode: larik(&v["per"]).map(|p| Periode::dari(p, tebal, sg)).collect(),
            aktif: teks(v.get("cur")),
            saring: Saring {
                mati: f["off"].as_object().into_iter().flatten().filter(|(_, v)| !(v.is_null() || **v == false || **v == 0)).map(|(k, _)| k.clone()).collect(),
                flitch: f["fl"].as_object().into_iter().flatten().map(|(k, o)| (k.clone(), ["top", "bot"].map(|x| angka(o.get(x))))).collect(),
                z: [isian("z0"), isian("z1")],
                lain: sisa(f, &["off", "fl", "z0", "z1"]),
            },
            titik: larik(&v["pts"]).filter_map(Titik::dari).collect(),
            flitch: if let [Some(t), Some(d)] = b { Some([t, d]).filter(|_| t > d) } else { None },
            lain: sisa(v, &["per", "cur", "filt", "pts", "lv"]),
        }
    }
    /// Belum pernah dipakai: tidak perlu ditulis ke project
    pub fn kosong(&self) -> bool {
        *self == Vein::default()
    }
    pub fn ke(&self) -> Value {
        let isi = |v: Option<f64>| v.map_or(json!(""), js::nilai);
        let s = &self.saring;
        let mati: Map<String, Value> = s.mati.iter().map(|k| (k.clone(), json!(1))).collect();
        let fl: Map<String, Value> = s.flitch.iter().map(|(k, b)| (k.clone(), json!({"top": isi(b[0]), "bot": isi(b[1])}))).collect();
        let filt = gabung(json!({"off": mati, "fl": fl, "z0": isi(s.z[0]), "z1": isi(s.z[1])}), &s.lain);
        let mut o = json!({"per": self.periode.iter().map(Periode::ke).collect::<Vec<_>>(), "cur": self.aktif, "filt": filt, "pts": self.titik.iter().map(Titik::ke).collect::<Vec<_>>()});
        if let Some(b) = self.flitch {
            o["lv"] = json!({"top": js::nilai(b[0]), "bot": js::nilai(b[1])});
        }
        gabung(o, &self.lain)
    }

    // ---------- periode ----------
    /// Nomor periode aktif; tanpa pilihan = yang pertama
    pub fn i_aktif(&self) -> Option<usize> {
        self.periode.iter().rposition(|p| p.id == self.aktif).or((!self.periode.is_empty()).then_some(0))
    }
    pub fn per(&self) -> Option<&Periode> {
        self.i_aktif().map(|i| &self.periode[i])
    }
    pub fn per_mut(&mut self) -> Option<&mut Periode> {
        self.i_aktif().map(|i| &mut self.periode[i])
    }
    pub fn tambah_periode(&mut self, nama: &str, id: String, tebal: f64, sg: f64) {
        let nama = if nama.is_empty() { format!("Periode {}", self.periode.len() + 1) } else { nama.into() };
        self.aktif = id.clone();
        self.periode.push(Periode::baru(id, nama, tebal, sg));
    }
    pub fn hapus_periode(&mut self, id: &str) {
        self.periode.retain(|p| p.id != id);
        if self.aktif == id {
            self.aktif = self.periode.first().map_or(String::new(), |p| p.id.clone());
        }
    }
    /// `polysOf`: kumulatif = poligon periode-periode sebelumnya ikut
    pub fn poligon(&self, i: usize) -> Vec<&Poligon> {
        let awal = if self.periode[i].par.kumulatif { 0 } else { i };
        self.periode[awal..=i].iter().flat_map(|p| &p.poligon).collect()
    }
    /// `levels`: poligon per flitch, RL atas tertinggi dulu
    pub fn tingkat(&self, i: usize) -> Vec<([f64; 2], Vec<&Poligon>)> {
        let mut g: IndexMap<String, ([f64; 2], Vec<&Poligon>)> = IndexMap::new();
        for x in self.poligon(i) {
            g.entry(to_fixed(x.b[0], 3)).or_insert((x.b, vec![])).1.push(x);
        }
        let mut o: Vec<_> = g.into_iter().map(|(k, v)| (js::number(&k), v)).collect();
        o.sort_by(|a, b| b.0.total_cmp(&a.0));
        o.into_iter().map(|(_, v)| v).collect()
    }

    /// Sidik jari semua masukan solid periode ke-`i`: berubah = solidnya harus dibangun lagi
    pub fn cap(&self, i: usize) -> u64 {
        self.cap_dari(i, &self.sidik_titik())
    }
    /// `cap` semua periode; titik atap cukup dibaca sekali
    pub fn cap_semua(&self) -> Vec<u64> {
        let s = self.sidik_titik();
        (0..self.periode.len()).map(|i| self.cap_dari(i, &s)).collect()
    }
    /// Per berkas menurut nama: urutan impor tidak mengubah solid. Berkas tanpa flitch disaring per titik.
    fn sidik_titik(&self) -> Vec<(Option<[f64; 2]>, u64, Vec<P3>)> {
        use std::hash::{DefaultHasher, Hash, Hasher};
        let mut o: std::collections::BTreeMap<&str, (Option<[f64; 2]>, DefaultHasher, Vec<P3>)> = Default::default();
        let mut akhir = None;
        for q in self.titik_pakai() {
            // titik satu berkas berurutan, jadi namanya cukup dicari saat berganti
            let n = berkas(q);
            if akhir.as_ref().is_none_or(|(a, _): &(&str, _)| *a != n) {
                if let Some((a, r)) = akhir.take() {
                    o.insert(a, r);
                }
                akhir = Some((n, o.remove(n).unwrap_or_else(|| (self.flitch_berkas(n), DefaultHasher::new(), vec![]))));
            }
            let r = &mut akhir.as_mut().unwrap().1;
            match r.0 {
                Some(_) => q.p.iter().for_each(|v| v.to_bits().hash(&mut r.1)),
                None => r.2.push(q.p),
            }
        }
        o.extend(akhir);
        o.into_values().map(|(b, h, p)| (b, h.finish(), p)).collect()
    }
    fn cap_dari(&self, i: usize, titik: &[(Option<[f64; 2]>, u64, Vec<P3>)]) -> u64 {
        use std::hash::{DefaultHasher, Hash, Hasher};
        let mut h = DefaultHasher::new();
        let mut n = |v: f64| v.to_bits().hash(&mut h);
        let q = &self.periode[i].par;
        let tol = q.tol_pakai();
        [q.jarak, q.z as u8 as f64, q.radius, tol, q.cara as u8 as f64].into_iter().for_each(&mut n);
        [q.atap_titik, q.gabung, q.kumulatif, q.satukan].into_iter().for_each(|v| n(f64::from(v)));
        for (b, l) in self.tingkat(i) {
            for x in l.into_iter().filter(|x| x.aktif) {
                x.b.into_iter().chain(x.p.iter().flatten().copied()).for_each(&mut n);
            }
            for (f, s, p) in titik {
                match f {
                    Some(f) if (f[0] - b[0]).abs() < 1e-3 => n(f64::from_bits(*s)),
                    None => p.iter().filter(|p| (p[2] - b[0]).abs() <= tol).flatten().copied().for_each(&mut n),
                    _ => {}
                }
            }
        }
        h.finish()
    }

    // ---------- titik atap ----------
    /// `fileFl`: isian tangan yang lengkap, atau RL dari nama berkas
    pub fn flitch_berkas(&self, n: &str) -> Option<[f64; 2]> {
        match self.saring.flitch.get(n) {
            Some([Some(t), Some(b)]) if t > b => Some([*t, *b]),
            _ => flitch_nama(n),
        }
    }
    pub fn daftar_berkas(&self) -> Vec<Berkas> {
        let mut o: IndexMap<&str, (usize, [f64; 2])> = IndexMap::new();
        for q in &self.titik {
            let r = o.entry(berkas(q)).or_insert((0, [1e18, -1e18]));
            r.0 += 1;
            if q.p[2].is_finite() {
                r.1 = [r.1[0].min(q.p[2]), r.1[1].max(q.p[2])];
            }
        }
        o.into_iter().map(|(c, (n, z))| Berkas { nama: c.into(), n, z: (z[1] >= z[0]).then_some(z), b: self.flitch_berkas(c) }).collect()
    }
    /// `ptsLv`: titik milik flitch ber-RL atas `top`; berkas tanpa flitch = titik yang Z-nya dalam ±tol
    pub fn titik_flitch(&self, top: f64, tol: f64) -> Vec<&Titik> {
        let tol = if tol.is_finite() { tol } else { 0.75 };
        let mut c: IndexMap<&str, Option<[f64; 2]>> = IndexMap::new();
        self.titik_pakai()
            .filter(|q| match c.entry(berkas(q)).or_insert_with_key(|n| self.flitch_berkas(n)) {
                Some(b) => (b[0] - top).abs() < 1e-3,
                None => (q.p[2] - top).abs() <= tol,
            })
            .collect()
    }
    /// Titik ber-Z dari berkas yang tidak dimatikan
    fn titik_pakai(&self) -> impl Iterator<Item = &Titik> {
        self.titik.iter().filter(|q| q.p[2].is_finite() && !self.saring.mati.contains(berkas(q)))
    }
    pub fn pita_manual(&self) -> bool {
        self.saring.z.iter().any(Option::is_some)
    }
    /// `band`: pita RL titik yang tampil
    pub fn pita(&self, b: Option<[f64; 2]>) -> [f64; 2] {
        let s = self.saring.z;
        [s[0].or(b.map(|b| b[1] - (b[0] - b[1]))).unwrap_or(-1e9), s[1].or(b.map(|b| b[0] + (b[0] - b[1]))).unwrap_or(1e9)]
    }
    /// `ptsOn`: titik untuk snap dan gambar di flitch kerja `b`
    pub fn titik_layar(&self, b: Option<[f64; 2]>) -> Vec<&Titik> {
        match b {
            _ if self.pita_manual() => {
                let p = self.pita(b);
                self.titik_pakai().filter(|q| q.p[2] >= p[0] && q.p[2] <= p[1]).collect()
            }
            Some(b) => self.titik_flitch(b[0], b[0] - b[1]),
            None => self.titik_pakai().collect(),
        }
    }
    /// `SV.importFiles` satu berkas: titik berkas bernama sama diganti. Hasil: titik terbaca, titik lama yang diganti
    pub fn impor(&mut self, isi: &[u8], nama: &str, yx: bool) -> Result<(usize, usize), String> {
        let q = if matches!(ekstensi(nama).as_str(), "str" | "dxf") {
            impor::titik(isi, nama, yx)?.into_iter().map(|q| Titik { kode: String::new(), ..q }).collect()
        } else {
            baca_csv(&teks_utf8(isi), nama)
        };
        if q.is_empty() {
            return Err("tidak ada titik terbaca".into());
        }
        let n0 = self.titik.len();
        self.titik.retain(|t| t.berkas != nama);
        let r = (q.len(), n0 - self.titik.len());
        self.titik.extend(q);
        Ok(r)
    }

    // ---------- poligon dari titik ----------
    /// `SV.auto`: garis luar tiap berkas ber-flitch yang menyala. Hasil: poligon baru, berkas dipakai, berkas dilewati
    pub fn garis_luar_otomatis(&mut self, off: P2, id: &mut dyn FnMut() -> String) -> (usize, usize, usize) {
        let semua = self.daftar_berkas();
        let f: Vec<(String, [f64; 2])> = semua.iter().filter(|f| !self.saring.mati.contains(&f.nama)).filter_map(|f| Some((f.nama.clone(), f.b?))).collect();
        let titik: Vec<Vec<P2>> = f.iter().map(|(n, _)| self.titik.iter().filter(|q| berkas(q) == n && q.p[2].is_finite()).map(|q| [q.p[0] - off[0], q.p[1] - off[1]]).collect()).collect();
        let Some(p) = self.per_mut().filter(|_| !f.is_empty()) else { return (0, 0, semua.len()) };
        p.poligon.retain(|x| x.sumber != "auto");
        let sisi = p.par.sisi_pakai();
        let mut n = 0;
        for ((nama, b), q) in f.iter().zip(titik) {
            for (i, l) in garis_luar(&q, sisi).iter().enumerate() {
                n += usize::from(p.tambah(l, *b, "auto", format!("{} #{}", pendek(nama), i + 1), id()));
            }
        }
        p.basi = true;
        (n, f.len(), semua.len() - f.len())
    }
    /// `SV.dariTitikAtap`: garis luar titik atap as-mined per berkas. `b` = flitch aktif as-mined. Hasil: baru, sudah ada, berkas di flitch lain
    pub fn dari_titik_atap(&mut self, atap: &[Titik], b: Option<[f64; 2]>, semua: bool, off: P2, id: &mut dyn FnMut() -> String) -> [usize; 3] {
        let mut g: IndexMap<&str, Vec<&Titik>> = IndexMap::new();
        for q in atap.iter().filter(|q| q.p[2].is_finite()) {
            g.entry([&q.berkas, &q.kode].into_iter().find(|s| !s.is_empty()).map_or("-", String::as_str)).or_default().push(q);
        }
        let mut o = [0; 3];
        let Some(p) = self.per_mut() else { return o };
        for (k, q) in g {
            let f = match (flitch_nama(k), b) {
                (Some(f), _) => f,
                (None, Some(b)) if b[0] > b[1] => {
                    // RL dari Z titik tengah: atap kira-kira di RL atas flitchnya
                    let mut z: Vec<f64> = q.iter().map(|q| q.p[2]).collect();
                    z.sort_by(f64::total_cmp);
                    let fh = b[0] - b[1];
                    let j = ((b[0] - z[z.len() / 2]) / fh + 0.5).floor();
                    b.map(|v| js::r_fixed(v - j * fh, 4))
                }
                _ => continue,
            };
            if !semua && !b.is_some_and(|b| (f[0] - b[0]).abs() < 1e-6 && (f[1] - b[1]).abs() < 1e-6) {
                o[2] += 1;
                continue;
            }
            let t: Vec<P2> = q.iter().map(|q| [q.p[0] - off[0], q.p[1] - off[1]]).collect();
            for (i, l) in garis_luar(&t, p.par.sisi_pakai()).iter().enumerate() {
                o[usize::from(!p.tambah(l, f, "am", format!("{} #{}", pendek(k), i + 1), id()))] += 1;
            }
        }
        o
    }
    /// `SV.dariAM`: salinan poligon as-mined (koordinat dunia). Hasil: baru, sudah ada
    pub fn dari_asmined<'a>(&mut self, l: impl IntoIterator<Item = (&'a [P2], [f64; 2], &'a str)>, off: P2, id: &mut dyn FnMut() -> String) -> [usize; 2] {
        let mut o = [0; 2];
        let Some(p) = self.per_mut() else { return o };
        for (q, b, nama) in l {
            let q: Vec<P2> = q.iter().map(|q| [q[0] - off[0], q[1] - off[1]]).collect();
            o[usize::from(!p.tambah(&q, b, "am", nama.into(), id()))] += 1;
        }
        o
    }
}

/// `bacaCsv` Solid Vein: kolom dari judul, atau tanpa judul dari besarnya angka
pub fn baca_csv(t: &str, nama: &str) -> Vec<Titik> {
    let l: Vec<&str> = t.trim_start_matches('\u{feff}').split('\n').map(|l| l.strip_suffix('\r').unwrap_or(l)).filter(|l| !l.trim().is_empty()).collect();
    let Some(pertama) = l.first() else { return vec![] };
    let mut dl = ',';
    let mut bn = 0;
    for c in [',', ';', '\t'] {
        let n = pertama.split(c).count();
        if n > bn {
            (bn, dl) = (n, c);
        }
    }
    // tanpa baris judul, koma desimal ikut terhitung sebagai pemisah: bila dipisah ; atau tab sudah memberi dua isian yang
    // seluruhnya angka, itulah pemisahnya
    let utuh = |v: &str| {
        let v = v.trim();
        let v = v.strip_prefix('"').unwrap_or(v);
        let v = v.strip_suffix('"').unwrap_or(v).trim();
        let (a, b) = v.strip_prefix(['+', '-']).unwrap_or(v).split_once(['.', ',']).map_or((v.strip_prefix(['+', '-']).unwrap_or(v), "0"), |q| q);
        [a, b].iter().all(|t| !t.is_empty() && t.bytes().all(|c| c.is_ascii_digit()))
    };
    for c in [';', '\t'] {
        if dl != c && pertama.split(c).filter(|v| utuh(v)).count() >= 2 {
            dl = c;
        }
    }
    // isian berkutip boleh memuat pemisahnya ("236,2")
    let pecah = |l: &&str| {
        let (mut o, mut t, mut q) = (vec![], String::new(), false);
        let mut k = l.chars().peekable();
        while let Some(c) = k.next() {
            if c == '"' && (q || t.trim().is_empty()) {
                if q && k.next_if_eq(&'"').is_some() {
                    t.push('"');
                } else {
                    q = !q;
                    if q {
                        t.clear();
                    }
                }
            } else if c == dl && !q {
                o.push(std::mem::take(&mut t).trim().to_string());
            } else {
                t.push(c);
            }
        }
        o.push(t.trim().to_string());
        o
    };
    let r: Vec<Vec<String>> = l.iter().map(pecah).collect();
    let num = |v: Option<&String>| v.map_or(f64::NAN, |v| js::parse_float(&v.replacen(',', ".", 1)));
    let h = &r[0];
    let kol = |n: &[&str]| h.iter().position(|v| n.contains(&v.to_lowercase().as_str()));
    // (E, N, Z, ID, kode), baris pertama isi
    let mut k = None;
    if h.iter().any(|v| !v.is_empty() && !num(Some(v)).is_finite())
        && let (Some(x), Some(y)) = (kol(&["x", "east", "easting", "e"]), kol(&["y", "north", "northing", "n"]))
    {
        let z = kol(&["z", "rl", "elev", "elevation", "h", "height"]);
        let id = kol(&["id", "pt", "point", "ptid", "pointid", "point_id", "name", "no", "nama"]);
        k = Some((x, y, z, id, kol(&["code", "kode", "desc", "description", "keterangan", "ket", "remark", "layer"]), 1));
    }
    let (x, y, z, id, c, awal) = k.unwrap_or_else(|| {
        let nc = r.iter().map(Vec::len).max().unwrap_or(0);
        let kolom = |c: usize| r.iter().take(200).map(move |r| num(r.get(c))).filter(|v| v.is_finite());
        let med: Vec<f64> = (0..nc)
            .map(|c| {
                let mut v: Vec<f64> = kolom(c).map(f64::abs).collect();
                v.sort_by(f64::total_cmp);
                v.get(v.len() / 2).copied().unwrap_or(f64::NAN)
            })
            .collect();
        let besar = |c: usize| med.get(c).is_some_and(|m| *m >= 1000.0);
        // tiga kolom besar berurutan dan yang pertama bulat semua: kolom pertama itu nomor titik
        let j = (0..nc.saturating_sub(1)).find(|&c| besar(c) && besar(c + 1) && !(besar(c + 2) && kolom(c).all(|t| t == (t + 0.5).floor())));
        let j = j.unwrap_or(if nc >= 4 { 1 } else { 0 });
        let ada = |c: usize| (c < nc).then_some(c);
        let judul = !num(h.get(j)).is_finite() || !num(h.get(j + 1)).is_finite();
        (j, j + 1, ada(j + 2), j.checked_sub(1), ada(j + 3), usize::from(judul))
    });
    r[awal..]
        .iter()
        .filter_map(|r| {
            let s = |k: Option<usize>| k.and_then(|k| r.get(k)).cloned().unwrap_or_default();
            let p = [num(r.get(x)), num(r.get(y)), z.map_or(f64::NAN, |z| num(r.get(z)))];
            (p[0].is_finite() && p[1].is_finite()).then(|| Titik { p, id: s(id), kode: s(c), berkas: nama.into() })
        })
        .collect()
}
