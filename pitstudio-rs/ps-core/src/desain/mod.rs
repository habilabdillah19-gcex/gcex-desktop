//! Generator pit "Desain baru" (mode dasar `bot`, tanpa jalan) — port persis Pit Studio HTML 0.1.39.
//!
//! Alur yang diport (lihat `web-src-ps/`): `baseApply` (a3) → `runNew` (a5:149, cabang `BASE.mode==='bot'`) →
//! `startSet` / `genUp` / `benchStep` (a9) + pembungkus aktif (a27 pemoles `genUp`, a62 geoteknik per bench `prmAt`/`pB`/`offS`)
//! → `rlTrim` → `showResult` sampai `benchStrings` (a5:43 + nestFix a27, strSmooth a16, dewiggle a21, dwFinal a26,
//! djFinal/bermFix a27) dan `footOf`. Permukaan & volume (surfOf/pitMesh/volOf) BUKAN bagian modul ini.
//!
//! Fungsi matematika JS: `Math.hypot` = [`crate::tin::js_hypot`]; `Math.exp` = [`klip::js_exp`] (dibulatkan benar seperti Chromium
//! perekam kunci — fdlibm memberi selisih 1 ulp yang merambat ke penghalusan string); tan/acos/atan2/cos/sin = `libm`.
//!
//! Semua geometri poligon memakai [`crate::clipper`] (port identik clipper.js) dengan skala `CS = 100` relatif titik acuan `O`.
//! Variabel global JS `CORNER` menjadi `Mesin::cor` (Cell) yang disimpan / dipulihkan persis di tempat JS mengubahnya.
//!
//! Pembungkus yang TIDAK diport (tidak aktif pada desain dari dasar tanpa jalan, satu area):
//! a11:204 runNew (hanya mode topo), a14:316 runNew/capBuild + rlTrim/rlCap (CAPG hanya bila ≥ 2 area), a23 TER (lantai bertingkat
//! mati), a26 LNK (jalan penghubung mati), a19 benchStep (≥ 2 jalan), a92 genUp (hanya dengan jalan), a17 roadStubs (tanpa jalan
//! tidak membuang apa pun), a14:359 / roadAir (peringatan jalan), a15/a30 showResult (tampilan), smVerify a16 (butuh surfOf —
//! lihat [`Opsi::no_smverify`]).
use crate::clipper::Paths;
use crate::tin_pit::{self, Grid};
use serde_json::Value;
use std::rc::Rc;

pub(crate) mod bangkit;
pub mod cap;
pub mod azimut;
pub mod batas;
pub mod jalan;
pub(crate) mod halus;
pub use halus::CINCIN_RUNTUH_SEPERTI_HTML;
pub mod ketat;
pub mod klip;
mod string;
mod topo;
pub mod sahkan;
pub mod edit;
pub mod edit_resize;
pub mod kt;
pub mod manual;
pub mod teras;
pub mod penghubung;
pub mod ramp_luar;
pub mod front;
pub mod ib;
pub mod muka;
pub mod rancang;
pub mod rapi;
pub use halus::halus_day;

pub use klip::{CS, Sudut};

/// Satu baris OVR (geoteknik per rentang RL / per bench, a4 + a62). Angka: `null` JSON → 0 (perilaku `isFinite(null)` /
/// perbandingan JS), kunci tidak ada → NaN.
#[derive(Clone, Debug)]
pub struct Ovr {
    pub z0: f64,
    pub z1: f64,
    pub a: f64,
    pub b: f64,
    pub n: f64,
    /// `_B` (berm per bench yang diisi tangan)
    pub b_: f64,
    pub bench: bool,
    pub bt: String,
    pub zn: String,
}

/// Zona geoteknik poligon (`SECT`, a9 secAt / offS).
#[derive(Clone, Debug)]
pub struct Sektor {
    pub nm: String,
    pub ring: Vec<[f64; 2]>,
    pub z0: f64,
    pub z1: f64,
    pub a: f64,
    pub b: f64,
    pub n: f64,
}

/// Lereng menurut azimut hadap dinding (`SAZ`, kunci project `saz`), lihat `azimut.rs`.
#[derive(Clone, Debug)]
pub struct SektorAz {
    pub nm: String,
    pub az0: f64,
    pub az1: f64,
    pub z0: f64,
    pub z1: f64,
    pub a: f64,
    pub b: f64,
}

/// Bentuk awal (`BASE`) — satu area.
#[derive(Clone, Debug)]
pub struct Base {
    /// `line` (garis urat, dibuffer selebar `vw`) atau `poly`
    pub kind: String,
    pub src: Vec<[f64; 2]>,
    /// batas topo yang dirapatkan (`BASE.src3`; kosong = titik `src`)
    pub src3: Vec<[f64; 2]>,
    pub z: f64,
    pub mode: String,
    pub vein: bool,
    pub w: f64,
    pub z_top: f64,
    pub z_bot: f64,
    /// arah jalan tarikan (Tarik arah jalan): titik awal `rs` & vektor `rv` (keduanya ada → `dirFromVec`)
    pub rs: Option<[f64; 2]>,
    pub rv: Option<[f64; 2]>,
    /// jalan berikutnya (a85, maks 2 dipakai): titik awal, vektor, `flip` (putar berlawanan)
    pub rx: Vec<([f64; 2], [f64; 2], bool)>,
    /// pintu masuk jalan terkunci di `rs` (`BASE.lockEntry`, dari a18 ramp di luar poligon cara B)
    pub lock_entry: bool,
    /// titik sambung jalan utama (`BASE.pref`) dan RL berhenti drop cut (`BASE.rzmax`): hanya front bulanan a12
    pub pref: Option<[f64; 2]>,
    pub rzmax: f64,
    /// `noRamp` (area / urat tanpa jalan sendiri)
    pub no_ramp: bool,
    /// area tambahan (`BASE.extra`, a3 "Tambah area pit lain" / "Tambah urat lain"); kosong = satu area
    pub extra: Vec<Base>,
}

impl Base {
    /// titik batas yang ditempel ke topografi (mode Batas topo)
    pub fn batas_topo(&self) -> &[[f64; 2]] {
        if self.src3.is_empty() { &self.src } else { &self.src3 }
    }
}

/// Isian project yang dipakai generator (setara keadaan HTML sesudah `$('pjo').onchange`, a7_out.js:108-112).
#[derive(Clone)]
pub struct Konteks {
    pub o: [f64; 3],
    /// nilai isian teks (`prm` + psm psb pss ptf rL rR), dibaca seperti `+$(id).value`
    pub isian: Vec<(String, String)>,
    pub ron: bool,
    /// pola jalan (`rpat()`, tombol a9 — tidak tersimpan di .pit.json): "zig" (lurus + switchback, bawaan), "spiral", "free"
    pub rpat: String,
    /// "Tolak lipatan jalan di ujung pit yang sempit" (`#rFold`)
    pub lipatan: bool,
    /// ujung garis urat dibulatkan (`#vrnd`, a21; bawaan tercentang)
    pub ujung_bulat: bool,
    /// arah jalan (`rdir()`, tombol ⟲/⟳ dari `pj.dir`): 1 atau −1
    pub rdir: f64,
    /// arah jalan dibalik (`RFLIP` = −1, hasil Rancang Otomatis; hanya mode Batas topo; kunci native `rFlip`)
    pub balik: bool,
    pub ovr: Vec<Ovr>,
    /// lebar berm tipe Standar / Catch yang diisi sendiri (kunci native `gbh: [m, m]`; di HTML tersimpan per komputer)
    pub gbh: Option<[f64; 2]>,
    pub sect: Vec<Sektor>,
    pub saz: Vec<SektorAz>,
    /// panjang transisi antarzona / antarsektor di sepanjang dinding (kunci project `sazl`; 0 = batas tegas seperti versi lama)
    pub transisi: f64,
    pub corner: Sudut,
    /// sudut (`CORNER`) saat cache `topoMask` (TMK) & `topoAbove` (BASE._ta) pertama dihitung di sesi HTML;
    /// bawaan = `corner`. Cache itu tidak pernah dikosongkan di HTML, jadi pada sesi yang sama nilainya dari hitungan pertama.
    pub sudut_cache: Sudut,
    pub base: Base,
    /// grid topografi aktif (`TP[i].on`) — `gridOf(tinFrom(L,0))`
    pub topo: Vec<Grid>,
    /// string pit final tersimpan (`pj.fin.L`) → batas staging `FIN` (a8 `finFromL`)
    pub fin_l: Vec<Vec<[f64; 3]>>,
    /// jarak tangkap ke final (`+$("sfsnap").value||0`, bawaan isian 12)
    pub snap: f64,
    /// teks isian jarak tangkap (`$("sfsnap").value`, dipakai apa adanya di peringatan)
    pub snap_teks: String,
    /// bentuk awal staging tersimpan (`pj.stg`: base + isian RL atas `zmax`)
    pub stg: Option<(Base, String)>,
    /// mode Staging (MODE === "stage"): bentuk awal = `stg`, dijepit pit final
    pub stage: bool,
    /// kotak "Jalan staging menuju jalan pit final" (`#sfroad`); HTML tidak menyimpannya, native menambah kunci `sfroad`
    pub sfroad: bool,
    /// a23 Lantai bertingkat + jalan tengah (aktif); jalan biasa (rOn) dimatikan pemanggil saat aktif
    pub ter: Option<teras::Teras>,
    /// a26 jalan penghubung dua lantai (keadaan sesi, tidak tersimpan di .pit.json)
    pub lnk: Option<penghubung::Penghubung>,
    /// permukaan kerja (`WS`, front bulanan a12): grid galian yang sudah ada; `topoZ` = terendah dari topografi dan semuanya
    pub ws: Vec<std::sync::Arc<Grid>>,
    /// `window.__BOXY` (a12 dinding runcing): proyeksi batas topo dari satu RL acuan (garis bench lurus & sejajar)
    pub kotak: bool,
}

/// Flag uji HTML (`window.__NO...`). Bawaan: semua perapian aktif.
#[derive(Clone, Debug, Default)]
pub struct Opsi {
    pub no_sms: bool,
    pub no_dw: bool,
    pub no_dwf: bool,
    pub no_dj: bool,
    pub no_bermfix: bool,
    pub no_pol: bool,
    pub no_nest3: bool,
    pub no_nest2: bool,
    pub no_despike: bool,
    pub no_dedup: bool,
    /// a17 roadStubs (tanpa jalan tidak berpengaruh)
    pub no_stub: bool,
    pub no_stub2: bool,
    /// a21 cutPieces (hanya tampilan / ekspor; tidak berpengaruh di sini)
    pub no_hook: bool,
    /// smVerify (a16) tidak diport (butuh permukaan surfOf + __PS3.conn). Selalu dilewati; flag ini hanya dokumentasi.
    pub no_smverify: bool,
    /// a5 nestFix: pita jalan (`__NORIB`, `__NORIB2`)
    pub no_rib: bool,
    pub no_rib2: bool,
    /// a5 benchStrings: garis tutup ujung jalan (`__NOCAP`), roadMono (`__NOMONO`), roadTidy (`__NORT`)
    pub no_cap: bool,
    pub no_mono: bool,
    pub no_rt: bool,
    /// a92 pengaman jalan bersudut (`__NOSHFB`)
    pub no_shfb: bool,
    /// a27 genDown: crest dijepit ke toe bench atas (`__NODNEST`)
    pub no_dnest: bool,
    /// a9 startSet staging: lantai dijepit ke batas pit final di atasnya (`__NOFLC`)
    pub no_flc: bool,
    /// a9 smBelow (`__NOPSB`)
    pub no_psb: bool,
    /// kotak "Pakai jalan pit final" (`#sfroad`) TIDAK dicentang: stgRamps tidak merencanakan pintu masuk ke jalan final
    pub no_sfroad: bool,
}

impl Opsi {
    /// semua perapian mati (flag uji skenario `k_mentah`)
    pub fn mentah() -> Self {
        Opsi {
            no_sms: true,
            no_dw: true,
            no_dwf: true,
            no_dj: true,
            no_bermfix: true,
            no_pol: true,
            no_nest3: true,
            no_nest2: true,
            no_despike: true,
            no_dedup: true,
            no_stub: true,
            no_stub2: true,
            no_hook: true,
            no_smverify: true,
            ..Default::default()
        }
    }
}

/// Satu bench hasil (`curR().B`).
#[derive(Clone, Debug)]
pub struct Bench {
    pub zt: f64,
    pub zc: f64,
    pub berm: bool,
    pub a: f64,
    pub toe: Paths,
    pub crest: Paths,
}

/// Satu string (`curR().S`): `t` = crest / toe / floor.
#[derive(Clone, Debug, PartialEq)]
pub struct Str {
    pub t: String,
    pub z: f64,
    pub pts: Vec<[f64; 3]>,
}

pub struct Hasil {
    pub base_p: Paths,
    pub bench: Vec<Bench>,
    pub s: Vec<Str>,
    /// `footOf(S)` = cincin dunia [E,N] (ringOf, berlawanan jarum jam)
    pub foot: Vec<Vec<[f64; 2]>>,
    pub warn: Vec<String>,
    pub zmin: f64,
    /// permukaan pit akhir yang dihitung `smVerify` (None bila tidak ada string halus: dihitung pemanggil)
    pub surf: Option<crate::permukaan_pit::Permukaan>,
    /// keluaran tiap panggilan `conn()` selama smVerify (untuk uji paritas)
    pub smv: Vec<sahkan::Conn>,
    /// a14 CAPG (≥ 2 area dengan RL atas): `topoZ` dijepit ke permukaan ini (juga untuk volume / garis potong)
    pub cap: Option<cap::CapG>,
    /// pesan informasi panel hasil (bukan peringatan), mis. perbaikan otomatis jalan terlipat (a11 FOLD)
    pub info: Vec<String>,
    /// Staging dengan batas pit final (a8/a66 `stgInfo`)
    pub stg: Option<InfoStaging>,
    /// badan jalan pit (bukan pinjaman pit final) per bench: (tepi dalam, tepi luar) — titik awal Hauling Road
    pub jalan: Vec<(Vec<[f64; 3]>, Vec<[f64; 3]>)>,
    /// a14 `airAdvice`: saran terukur untuk badan jalan di atas topografi (dipakai bila peringatannya ada)
    pub saran_udara: Option<String>,
}

/// `stgInfo`: hubungan staging dengan batas pit final
#[derive(Clone, Debug, Default, PartialEq)]
pub struct InfoStaging {
    /// RL yang menempel / dipotong pit final (`FIN.hits`, urut naik)
    pub kena: Vec<f64>,
    /// titik batas staging yang ikut string pit final: (n, dari N)
    pub sektor: Option<(usize, usize)>,
    /// RL cincin pit final yang tidak utuh (`FIN.secOff`): ikut per sektor dimatikan
    pub tak_utuh: Vec<f64>,
}

/// Masukan & keluaran satu panggilan `benchStep` (untuk jejak paritas).
pub struct Jejak<'a> {
    pub up: bool,
    pub z: f64,
    pub p: &'a Paths,
    pub pend: usize,
    pub stop: Option<&'a str>,
    pub toe: Option<&'a Paths>,
    pub crest: Option<&'a Paths>,
    pub berm: Option<bool>,
    pub next: Option<&'a Paths>,
    pub warn: &'a [String],
    /// badan jalan pit final yang diadopsi bench sebelumnya (`st.FC`, staging) dan hasil langkah ini (`r.next.FC`)
    pub fc: Option<&'a Paths>,
    pub next_fc: Option<&'a Paths>,
}

fn js_teks(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Null => "null".into(),
        Value::Number(n) => {
            let x = n.as_f64().unwrap_or(f64::NAN);
            klip::js_angka(x)
        }
        Value::Bool(b) => b.to_string(),
        _ => String::new(),
    }
}

/// angka OVR/SECT: null & tidak ada → NaN, teks → `+teks`
fn ang(v: Option<&Value>) -> f64 {
    match v {
        // `null` = NaN yang disimpan JSON, jadi isian kosong. (HTML: isFinite(null) = true → terbaca 0; MIGRASI.md)
        None | Some(Value::Null) => f64::NAN,
        Some(Value::Number(n)) => n.as_f64().unwrap_or(f64::NAN),
        Some(Value::String(s)) => klip::js_num(s),
        Some(Value::Bool(b)) => f64::from(u8::from(*b)),
        Some(_) => f64::NAN,
    }
}

#[cfg(test)]
mod uji_kosong {
    use super::*;

    #[test]
    fn isian_null_dari_project_html_dibaca_kosong() {
        let mut p = crate::proyek_pit::susun(None, "x", &[], None);
        p["base"] = serde_json::json!({"kind": "poly", "src": [[0, 0], [50, 0], [50, 50]], "z": 10, "zTop": null, "mode": "bot",
            "extra": [{"kind": "poly", "src": [[90, 0], [99, 0], [99, 50]], "z": null}]});
        p["sect"] = serde_json::json!([{"nm": "Z", "ring": [[0, 0], [9, 0], [9, 9]], "A": 45, "B": null, "N": null, "z0": null, "z1": null}]);
        p["ovr"] = serde_json::json!([{"z0": 10, "z1": 20, "A": 55, "B": null, "N": null, "bench": true, "bt": "", "zn": ""}]);
        let k = Konteks::dari_pit(&p).unwrap();
        // berm baris bench yang dikosongkan ikut berm umum, bukan 0 m
        assert!(k.ovr[0].b.is_nan() && k.ovr[0].a == 55.0);
        assert!(k.base.extra[0].z.is_nan() && k.base.z_top.is_nan());
        assert!(k.sect[0].z1.is_nan() && k.sect[0].b.is_nan() && k.sect[0].a == 45.0);
    }
}

fn truthy(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().is_some_and(|x| x != 0.0 && !x.is_nan()),
        Some(Value::String(s)) => !s.is_empty(),
        Some(_) => true,
    }
}

fn teks_opt(v: Option<&Value>) -> String {
    match v {
        Some(Value::String(s)) => s.clone(),
        _ => String::new(),
    }
}

/// titik [x,y] (null / bukan larik → None)
fn p2_opt(v: &Value) -> Option<[f64; 2]> {
    let a = v.as_array()?;
    Some([ang(a.first()), ang(a.get(1))])
}

fn titik2(v: &Value) -> Vec<[f64; 2]> {
    v.as_array().map(|a| a.iter().filter_map(|p| p.as_array().map(|p| [ang(p.first()), ang(p.get(1))])).collect()).unwrap_or_default()
}

impl Konteks {
    /// Bangun konteks dari project `.pit.json` (sudah di-parse) seperti HTML membukanya.
    pub fn dari_pit(pj: &Value) -> Result<Konteks, String> {
        let isi = crate::proyek_pit::isi(pj);
        let mut isian: Vec<(String, String)> = isi.prm.clone();
        for k in ["psm", "psb", "pss", "ptf", "rL", "rR"] {
            if let Some(v) = pj.get(k).filter(|v| !v.is_null()) {
                isian.retain(|(a, _)| a != k);
                isian.push((k.to_string(), js_teks(v)));
            }
        }
        let ron = pj.get("rOn") != Some(&Value::Bool(false));
        let rdir = match pj.get("dir") {
            Some(v) if !v.is_null() => {
                let d = klip::js_num(&js_teks(v));
                if d.is_nan() || d == 0.0 { 1.0 } else { d } // `+(pj.dir||1)`
            }
            _ => 1.0,
        };
        let ovr = pj["ovr"]
            .as_array()
            .map(|a| {
                a.iter()
                    .map(|o| Ovr {
                        z0: ang(o.get("z0")),
                        z1: ang(o.get("z1")),
                        a: ang(o.get("A")),
                        b: ang(o.get("B")),
                        n: ang(o.get("N")),
                        b_: ang(o.get("_B")),
                        bench: truthy(o.get("bench")),
                        bt: teks_opt(o.get("bt")),
                        zn: teks_opt(o.get("zn")),
                    })
                    .collect()
            })
            .unwrap_or_default();
        let gbh = pj["gbh"].as_array().map(|a| [ang(a.first()), ang(a.get(1))]).filter(|g| g.iter().all(|v| *v >= 0.0));
        let sect = pj["sect"]
            .as_array()
            .map(|a| {
                a.iter()
                    .map(|s| Sektor {
                        nm: teks_opt(s.get("nm")),
                        ring: s.get("ring").map(titik2).unwrap_or_default(),
                        z0: ang(s.get("z0")),
                        z1: ang(s.get("z1")),
                        a: ang(s.get("A")),
                        b: ang(s.get("B")),
                        n: ang(s.get("N")),
                    })
                    .collect()
            })
            .unwrap_or_default();
        let saz = pj["saz"]
            .as_array()
            .map(|a| {
                a.iter()
                    .map(|s| SektorAz { nm: teks_opt(s.get("nm")), az0: ang(s.get("az0")), az1: ang(s.get("az1")), z0: ang(s.get("z0")), z1: ang(s.get("z1")), a: ang(s.get("A")), b: ang(s.get("B")) })
                    .collect()
            })
            .unwrap_or_default();
        let transisi = Some(ang(pj.get("sazl"))).filter(|v| *v > 0.0).unwrap_or(0.0);
        let corner = match pj.get("cor").and_then(Value::as_str) {
            Some("round") => Sudut::Round,
            _ => Sudut::Miter,
        };
        // tombol Tajam/Bulat (a4 pcor, diklik saat project dibuka bila `cor` ada): Bulat dengan radius penghalusan
        // (+psm||0) < 6 → 8; Tajam dengan psm === 8 → 1
        if truthy(pj.get("cor")) {
            let psm = isian.iter().find(|(k, _)| k == "psm").map_or(0.0, |(_, v)| klip::js_num(v));
            let p0 = if psm.is_nan() { 0.0 } else { psm };
            let ganti = match corner {
                Sudut::Round if p0 < 6.0 => Some("8"),
                Sudut::Miter if psm == 8.0 => Some("1"),
                _ => None,
            };
            if let Some(g) = ganti {
                isian.retain(|(a, _)| a != "psm");
                isian.push(("psm".into(), g.into()));
            }
        }
        // pola jalan / tolak lipatan / ujung urat: HTML tidak menyimpannya; aplikasi native menambah kunci rpat, rFold, vrnd, rFlip
        let rpat = match pj.get("rpat").and_then(Value::as_str) {
            Some(p @ ("spiral" | "free")) => p.to_string(),
            _ => "zig".into(),
        };
        let base = base_dari(pj.get("base").filter(|v| v.is_object()).ok_or("project tanpa bentuk awal (base)")?)?;
        let mut topo = Vec::new();
        for t in &isi.topo {
            let tin = tin_pit::tin_from(&t.l, 0.0, false, isi.o)?;
            if t.tampil {
                topo.push(tin_pit::grid_of(&tin, None));
            }
        }
        let fin_l: Vec<Vec<[f64; 3]>> = pj
            .get("fin")
            .and_then(|f| f.get("L"))
            .and_then(Value::as_array)
            .map(|a| a.iter().filter_map(|s| s.as_array().map(|q| q.iter().filter_map(|p| Some([p.get(0)?.as_f64()?, p.get(1)?.as_f64()?, p.get(2)?.as_f64()?])).collect())).collect())
            .unwrap_or_default();
        let snap_teks = match pj.get("snap") {
            Some(v) if !v.is_null() => js_teks(v),
            _ => "12".to_string(), // a66: isian bawaan 10 diganti 12
        };
        let snap = klip::js_num(&snap_teks);
        let snap = if snap.is_nan() { 0.0 } else { snap };
        let stg = match pj.get("stg").filter(|v| v.is_object()) {
            Some(g) => match g.get("base").filter(|v| v.is_object()) {
                Some(b) => Some((base_dari(b)?, g.get("zmax").map(js_teks).unwrap_or_default())),
                None => None,
            },
            None => None,
        };
        // tanpa batas pit final Staging sama dengan desain baru (finClamp → null)
        let stage = crate::proyek_pit::staging_aktif(pj) && !fin_l.is_empty();
        Ok(Konteks { o: isi.o, isian, ron, rpat, lipatan: truthy(pj.get("rFold")), ujung_bulat: pj.get("vrnd") != Some(&Value::Bool(false)), rdir, balik: truthy(pj.get("rFlip")), ovr, gbh, sect, saz, transisi, corner, sudut_cache: corner, base, topo, fin_l, snap, snap_teks, stg, stage, sfroad: pj.get("sfroad") != Some(&Value::Bool(false)), ter: None, lnk: None, ws: Vec::new(), kotak: false })
    }

    /// Konteks mode Staging (`MODE = "stage"`, modeLoad): bentuk awal = `pj.stg.base`, isian RL atas = `pj.stg.zmax`;
    /// batas = pit final `pj.fin`.
    pub fn staging(mut self) -> Result<Konteks, String> {
        let (b, zmax) = self.stg.clone().ok_or("project tanpa bentuk awal staging (stg)")?;
        if self.fin_l.is_empty() {
            return Err("staging tanpa batas pit final belum didukung".into());
        }
        self.base = b;
        self.set_isian("pZmax", &zmax);
        self.stage = true;
        Ok(self)
    }


    /// `+$(id).value` (isian kosong = 0)
    pub fn num(&self, id: &str) -> f64 {
        self.isian.iter().find(|(k, _)| k == id).map_or(0.0, |(_, v)| klip::js_num(v))
    }

    /// `parseFloat($(id).value)`
    pub fn pfloat(&self, id: &str) -> f64 {
        self.isian.iter().find(|(k, _)| k == id).map_or(f64::NAN, |(_, v)| klip::js_parse_float(v))
    }

    /// ganti nilai isian (mis. `pss` = 0 untuk skenario tanpa topo)
    pub fn set_isian(&mut self, id: &str, v: &str) {
        self.isian.retain(|(k, _)| k != id);
        self.isian.push((id.to_string(), v.to_string()));
    }
}


/// `pj.base` / `pj.stg.base` → [`Base`] (satu area, mode dari dasar)
fn base_dari(b: &Value) -> Result<Base, String> {
    let mut base = area_dari(b, None);
    base.extra = b.get("extra").and_then(Value::as_array).map_or(Vec::new(), |a| a.iter().map(|x| area_dari(x, Some(&base))).collect());
    if !matches!(base.mode.as_str(), "bot" | "top" | "topo") {
        return Err(format!("mode bentuk awal '{}' belum didukung (hanya dari dasar / puncak pit / batas topo)", base.mode));
    }
    Ok(base)
}

/// Satu area `BASE` / `BASE.extra[i]` (area tambahan mewarisi mode BASE; z kosong = NaN → `areaZ` memakai BASE.z).
fn area_dari(b: &Value, induk: Option<&Base>) -> Base {
    Base {
        kind: teks_opt(b.get("kind")),
        src: b.get("src").map(titik2).unwrap_or_default(),
        src3: b.get("src3").map(titik2).unwrap_or_default(),
        z: ang(b.get("z")),
        mode: induk.map_or_else(|| b.get("mode").and_then(Value::as_str).unwrap_or("bot").to_string(), |i| i.mode.clone()),
        vein: truthy(b.get("vein")),
        w: ang(b.get("w")),
        z_top: ang(b.get("zTop")),
        z_bot: ang(b.get("zBot")),
        rs: b.get("rs").and_then(p2_opt),
        rv: b.get("rv").and_then(p2_opt),
        rx: b
            .get("rx")
            .and_then(Value::as_array)
            .map(|a| {
                // rampsInit: (a.rx||[]).slice(0,2), hanya yang punya rs & rv
                a.iter().take(2).filter_map(|x| Some((x.get("rs").and_then(p2_opt)?, x.get("rv").and_then(p2_opt)?, truthy(x.get("flip"))))).collect()
            })
            .unwrap_or_default(),
        lock_entry: truthy(b.get("lockEntry")),
        pref: None,
        rzmax: f64::NAN,
        no_ramp: truthy(b.get("noRamp")),
        extra: Vec::new(),
    }
}

pub(crate) type Poli = Rc<Paths>;

/// Buat pit (Desain baru dari dasar). Lihat [`buat_pit_jejak`] untuk kait jejak `benchStep`.
pub fn buat_pit(k: &Konteks, op: &Opsi) -> Result<Hasil, String> {
    buat_pit_jejak(k, op, &mut |_| {})
}

/// Seperti [`buat_pit`], dengan kait yang dipanggil sesudah setiap `benchStep`.
pub fn buat_pit_jejak(k: &Konteks, op: &Opsi, kait: &mut dyn FnMut(&Jejak)) -> Result<Hasil, String> {
    let m = bangkit::Mesin::new(k, op);
    m.run_new(kait)
}

/// `Math.cos` Chromium (dibulatkan benar, [`crate::jsmath`]).
pub fn js_cos(x: f64) -> f64 {
    crate::jsmath::cos(x)
}
/// `Math.sin` — lihat [`js_cos`]
pub fn js_sin(x: f64) -> f64 {
    crate::jsmath::sin(x)
}
