//! Kerapian string & permukaan (a11 `tidyGet`, tolok ukur bergelombang a20 / a27) dan **Cari pengaturan yang lebih rapi**
//! (a11 `tidySearch`, kandidat tambahan a19 pola jalan / area tanpa jalan sendiri dan a21 bentuk ujung urat): pit yang sama
//! dirancang ulang dengan beberapa pengaturan, diukur, lalu yang paling rapi dengan lantai & volume setara disarankan.
use super::bangkit::{Akhir, Mesin, road_check};
use super::halus::densify;
use super::klip::{Sudut, hypot, js_angka};
use super::{Hasil, Konteks, Opsi};
use serde_json::Value;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

type P3 = [f64; 3];

/// sambungan jalan staging → jalan pit final beda tinggi (`tidyStep`)
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Anak {
    pub dz: f64,
    pub d: f64,
    pub z: f64,
    pub zf: f64,
}

/// `tidyGet()`: angka kerapian satu desain
#[derive(Clone, Debug, PartialEq)]
pub struct Nilai {
    /// ujung jalan & yang menggantung
    pub ujung: usize,
    pub gantung: usize,
    pub silang: usize,
    pub tak_patuh: usize,
    pub ruas: usize,
    /// string bergelombang / keriting, jumlah gelombang, letak pertama
    pub gelombang: usize,
    pub n_gelombang: usize,
    pub x_gelombang: Option<P3>,
    /// tepi jalan saling silang (road×road) & letak pertama
    pub tepi: usize,
    pub x_tepi: Option<P3>,
    /// jalan melompat tinggi & yang pertama [d, z, z2]
    pub lompat: usize,
    pub x_lompat: Option<[f64; 3]>,
    /// sambungan jalan ≥ 1,15 × lebar
    pub putus: usize,
    pub anak: Option<Anak>,
    pub vol: f64,
    pub z_lantai: f64,
}

impl Nilai {
    /// `tidyScore`
    pub fn skor(&self) -> f64 {
        self.lompat as f64 * 60.0 + self.putus as f64 * 30.0 + self.gantung as f64 * 20.0 + self.silang as f64 + 0.5 * self.tak_patuh as f64 + 0.3 * self.gelombang as f64
    }
    /// semua tolok ukur tercapai
    pub fn rapi(&self) -> bool {
        self.gantung + self.silang + self.tak_patuh + self.lompat + self.putus + self.tepi + self.gelombang == 0 && self.anak.is_none()
    }
}

/// `tidyStep(R)`: ujung bawah jalan staging harus tiba pada RL yang sama dengan jalan pit final di titik itu
fn anak(r: &Akhir, w: f64) -> Option<Anak> {
    let jalan = |fin: bool| r.s.iter().filter(move |s| s.t == "road" && s.pts.len() >= 2 && s.fin == fin);
    let mut e: Option<P3> = None;
    for p in jalan(false).flat_map(|s| [s.pts[0], s.pts[s.pts.len() - 1]]) {
        if e.is_none_or(|q| p[2] < q[2]) {
            e = Some(p);
        }
    }
    let e = e?;
    let (mut bd, mut bz) = (1e9, f64::NAN);
    for s in jalan(true) {
        let (a, b) = s.pts.iter().fold((1e9f64, -1e9f64), |(a, b), p| (a.min(p[2]), b.max(p[2])));
        if b - a < 0.3 {
            continue;
        }
        for p in densify(&s.pts, 1.0) {
            let d = hypot(p[0] - e[0], p[1] - e[1]);
            if d < bd {
                bd = d;
                bz = p[2];
            }
        }
    }
    let dz = e[2] - bz;
    (bd < 1.5 * w && bz.is_finite() && dz.abs() > 1.0).then_some(Anak { dz, d: bd, z: e[2], zf: bz })
}

/// `tidyGet()` atas keadaan akhir *Buat pit*
pub(crate) fn nilai(m: &Mesin, r: &Akhir) -> Nilai {
    let c = super::sahkan::conn(m, &r.s, r.surf.as_ref().map(|q| &q.tin), &r.foot);
    let (g1, g2) = (super::ketat::wv_all(m, &r.s), super::ketat::st_wave(m, &r.s));
    let w = m.ramp_wg().0;
    let q = r.surf.as_ref().and_then(|s| road_check(&r.b, &s.g, w)).map(|mut q| {
        m.lnk_saring(&r.b, &mut q.gaps);
        q
    });
    let tepi: Vec<P3> = c.xz.iter().filter(|x| x.3.starts_with("road×road")).map(|x| [x.0, x.1, x.2]).collect();
    Nilai {
        ujung: c.ends,
        gantung: c.dang,
        silang: c.cross_dz,
        tak_patuh: c.no_reason,
        ruas: c.seg,
        gelombang: g1.ns + g2.ns,
        n_gelombang: g1.ne + g2.ne,
        x_gelombang: g1.x.or(g2.x),
        tepi: tepi.len(),
        x_tepi: tepi.first().copied(),
        lompat: q.as_ref().map_or(0, |q| q.zj),
        x_lompat: q.as_ref().and_then(|q| q.zj0),
        putus: q.as_ref().map_or(0, |q| q.gaps.iter().filter(|&&x| x >= 1.15 * w).count()),
        anak: anak(r, w),
        vol: r.vol,
        z_lantai: r.zmin,
    }
}

/// *Buat pit* beserta angka kerapiannya (`showResult` → `tidyNote`)
pub fn buat_dinilai(k: &Konteks, op: &Opsi) -> Result<(Hasil, Option<Nilai>), String> {
    let m = Mesin::new(k, op);
    m.simpan_akhir.set(true);
    let h = m.run_new(&mut |_| {})?;
    let n = m.akhir.borrow().as_ref().map(|r| nilai(&m, r));
    Ok((h, n))
}

/// satu pengaturan yang diuji (`tidySet`)
#[derive(Clone, Debug, PartialEq)]
pub struct Setelan {
    /// penghalusan poligon (`psm`) & sudut
    pub psm: String,
    pub sudut: Sudut,
    /// pakai jalan pit final (staging)
    pub sf: bool,
    /// tolak lipatan jalan
    pub lipatan: bool,
    pub arah: f64,
    pub pola: String,
    /// nomor area tanpa jalan sendiri
    pub tanpa_jalan: Vec<usize>,
    /// ujung urat bulat
    pub ujung_bulat: bool,
    /// boleh mengubah volume s.d. 40 % bila desain awal belum rapi
    pub besar: bool,
}

/// tombol Tajam / Bulat (a4) mengubah penghalusan: Bulat butuh ≥ 6 m (→ 8), Tajam dari 8 → 1. Sama dengan project dibuka ulang.
pub fn psm_efektif(psm: &str, sudut: Sudut) -> String {
    let v = super::klip::js_num(psm);
    let v = if v.is_nan() { 0.0 } else { v };
    match sudut {
        Sudut::Round if v < 6.0 => "8".into(),
        Sudut::Miter if v == 8.0 => "1".into(),
        _ => psm.into(),
    }
}

impl Setelan {
    pub fn kini(k: &Konteks, op: &Opsi) -> Setelan {
        let mut area = vec![&k.base];
        area.extend(&k.base.extra);
        Setelan {
            psm: js_angka(k.num("psm")),
            sudut: k.corner,
            sf: !op.no_sfroad && k.sfroad,
            lipatan: k.lipatan,
            arah: k.rdir,
            pola: k.rpat.clone(),
            tanpa_jalan: area.iter().enumerate().filter(|a| a.1.no_ramp).map(|a| a.0).collect(),
            ujung_bulat: k.ujung_bulat,
            besar: false,
        }
    }
    /// pengaturan yang sama (tanpa melihat `besar`)
    pub fn sama(&self, b: &Setelan) -> bool {
        Setelan { besar: b.besar, ..self.clone() } == *b
    }
    /// simpan ke project `.pit.json` (tombol Pakai)
    pub fn ke_project(&self, pj: &mut Value) {
        pj["psm"] = self.psm.clone().into();
        pj["cor"] = if self.sudut == Sudut::Round { "round" } else { "miter" }.into();
        pj["dir"] = if self.arah < 0.0 { -1 } else { 1 }.into();
        pj["rpat"] = self.pola.clone().into();
        pj["rFold"] = self.lipatan.into();
        pj["vrnd"] = self.ujung_bulat.into();
        // hanya ditulis bila berbeda dari bawaan, supaya project tanpa staging tidak berubah
        if !self.sf || pj.get("sfroad").is_some() {
            pj["sfroad"] = self.sf.into();
        }
        let tandai = |a: &mut Value, i: usize| {
            if let Some(o) = a.as_object_mut() {
                if self.tanpa_jalan.contains(&i) {
                    o.insert("noRamp".into(), true.into());
                } else {
                    o.remove("noRamp");
                }
            }
        };
        tandai(&mut pj["base"], 0);
        for (i, a) in pj["base"].get_mut("extra").and_then(Value::as_array_mut).into_iter().flatten().enumerate() {
            tandai(a, i + 1);
        }
    }
    /// `tidyApply`
    pub fn terapkan(&self, k: &Konteks, op: &Opsi) -> (Konteks, Opsi) {
        let (mut k, mut op) = (k.clone(), op.clone());
        k.set_isian("psm", &self.psm);
        k.corner = self.sudut;
        k.sudut_cache = self.sudut;
        k.lipatan = self.lipatan;
        k.rdir = self.arah;
        k.rpat = self.pola.clone();
        k.ujung_bulat = self.ujung_bulat;
        k.base.no_ramp = self.tanpa_jalan.contains(&0);
        for (i, a) in k.base.extra.iter_mut().enumerate() {
            a.no_ramp = self.tanpa_jalan.contains(&(i + 1));
        }
        op.no_sfroad = !self.sf;
        k.sfroad = self.sf;
        (k, op)
    }
}

/// pengaturan yang tersimpan di project (tanpa membangun topografinya)
pub fn setelan_project(pj: &Value) -> Result<Setelan, String> {
    if !pj["base"].is_object() {
        return Err("project tanpa bentuk awal (base)".into());
    }
    let mut q = serde_json::Map::new();
    for k in ["O", "prm", "base", "psm", "cor", "dir", "rOn", "rpat", "rFold", "vrnd", "rFlip", "sfroad"] {
        if let Some(v) = pj.get(k) {
            q.insert(k.into(), v.clone());
        }
    }
    Ok(Setelan::kini(&Konteks::dari_pit(&Value::Object(q))?, &Opsi::default()))
}

/// peringatan yang butuh tindakan (bukan keterangan ℹ, *Cek jalan* bersih, atau *Batas RL atas*)
pub fn perlu_saran(w: &str) -> bool {
    if w.trim_start().starts_with('ℹ') {
        return false;
    }
    let isi = w.trim_start_matches(['⚠', ' ']);
    !((isi.starts_with("Cek jalan") || isi.starts_with("Batas RL atas")) && !isi.contains('⚠'))
}

/// `warnSaran(w)`: saran untuk peringatan yang belum membawa saran sendiri (`f` lebar & `fa` luas lantai minimum)
pub fn saran_peringatan(w: &str, f: f64, fa: f64) -> Option<String> {
    if w.contains("Saran") {
        return None;
    }
    let angka = |s: &str| -> String { s.chars().take_while(|c| c.is_ascii_digit() || *c == '.').collect::<String>().trim_end_matches('.').into() };
    if let (Some((_, a)), Some(i)) = (w.split_once("RL bawah "), w.find("tidak tercapai"))
        && let Some((_, b)) = w[i..].split_once("lantai RL ")
    {
        let (z, zf) = (angka(a), angka(b));
        return Some(format!(
            "Saran: isi RL bawah galian = {zf} (dasar yang benar-benar bisa dicapai; desain tidak berubah dan peringatan ini hilang). Bila dasar RL {z} memang harus dicapai, perluas batas pit di sekitar dasar. Menurunkan Lebar lantai min. ({} m) / Luas lantai min. ({} m²) bisa menambah bench, tetapi bench sesempit itu sering membuat string saling silang: periksa baris Kerapian setelah mencobanya.",
            js_angka(f),
            js_angka(fa)
        ));
    }
    let sempit = w.contains("lantai lebih sempit dari") || w.find("luas <").is_some_and(|i| w[i..].contains("dihentikan"));
    sempit.then(|| "Saran: bagian bench yang lebih sempit dari lantai minimum sengaja tidak dibuat. Bila bagian itu perlu digali, perluas batas pit di tempat itu; menurunkan lantai minimum tidak disarankan karena bench yang terlalu sempit cenderung membuat string saling silang.".into())
}

/// `raFixes` (a14): saran peringatan yang bisa diterapkan langsung → (isian, nilai baru). `prm` = isian sekarang.
pub fn perbaikan(warn: &[String], prm: impl Fn(&str) -> String) -> Vec<(&'static str, String)> {
    let angka = |s: &str| -> String { s.chars().take_while(|c| c.is_ascii_digit() || *c == '.').collect::<String>().trim_end_matches('.').into() };
    let mut out: Vec<(&'static str, String)> = Vec::new();
    for w in warn {
        if w.contains("RL bawah ")
            && let Some((_, b)) = w.split_once("tidak tercapai").and_then(|q| q.1.split_once("lantai RL "))
            && angka(b) != prm("pZmin")
        {
            out.push(("pZmin", angka(b)));
        }
        if let Some((_, b)) = w.split_once("naikkan kemiringan jalan ke ")
            && prm("rG").parse().unwrap_or(0.0) < angka(b).parse().unwrap_or(0.0)
        {
            out.push(("rG", angka(b)));
        }
    }
    out.dedup();
    out
}

/// daftar pengaturan yang diuji; pertama = pengaturan sekarang. Pengaturan yang sesudah [`psm_efektif`] kembar hanya diuji sekali.
pub fn kandidat(k: &Konteks, op: &Opsi) -> Vec<Setelan> {
    let o0 = Setelan::kini(k, op);
    let mut c = vec![o0.clone()];
    let mut tambah = |o: Setelan| {
        if !c.iter().any(|x| x.sama(&o)) {
            c.push(o);
        }
    };
    for psm in ["1", "3", "6"] {
        for sudut in [Sudut::Miter, Sudut::Round] {
            tambah(Setelan { psm: psm_efektif(psm, sudut), sudut, ..o0.clone() });
        }
    }
    if k.stage && o0.sf {
        tambah(Setelan { sf: false, ..o0.clone() });
    }
    tambah(Setelan { lipatan: !o0.lipatan, ..o0.clone() });
    let banyak = !k.base.extra.is_empty();
    let lain: Vec<usize> = (1..=k.base.extra.len()).collect();
    if k.ron {
        tambah(Setelan { arah: -o0.arah, ..o0.clone() });
        // a19: pola jalan lain, area tambahan tanpa jalan sendiri
        if matches!(o0.pola.as_str(), "zig" | "spiral") {
            tambah(Setelan { pola: if o0.pola == "zig" { "spiral" } else { "zig" }.into(), besar: true, ..o0.clone() });
        }
        if banyak {
            tambah(Setelan { tanpa_jalan: lain.clone(), besar: true, ..o0.clone() });
            if o0.pola == "zig" {
                tambah(Setelan { tanpa_jalan: lain.clone(), pola: "spiral".into(), besar: true, ..o0.clone() });
            }
        }
    }
    // a21: bentuk ujung urat yang lain
    if k.base.kind == "line" || k.base.extra.iter().any(|a| a.kind == "line") {
        let b = Setelan { ujung_bulat: !o0.ujung_bulat, besar: true, ..o0.clone() };
        tambah(b.clone());
        if banyak && o0.pola == "zig" {
            tambah(Setelan { pola: "spiral".into(), tanpa_jalan: lain, ..b });
        }
    }
    c
}

pub struct Baris {
    pub set: Setelan,
    pub nilai: Result<Nilai, String>,
}

/// hasil pencarian; `terbaik` 0 = pengaturan sekarang
pub struct Cari {
    pub baris: Vec<Baris>,
    pub terbaik: usize,
}

fn pilih(b: &[Baris], zt: f64) -> usize {
    let Some(b0) = b.first().and_then(|r| r.nilai.as_ref().ok()) else { return 0 };
    let mut best = 0;
    let mut nb = b0;
    for (i, r) in b.iter().enumerate().skip(1) {
        let Ok(n) = &r.nilai else { continue };
        // lantai lebih dalam yang tidak melewati RL bawah yang diminta = lebih dekat ke target, boleh dipilih
        let dalam = n.z_lantai < b0.z_lantai - 0.01 && zt.is_finite() && zt > 0.0 && n.z_lantai >= zt - 0.01;
        let batas = if r.set.besar && b0.skor() > 0.0 { 0.4 } else { 0.02 };
        if n.z_lantai > b0.z_lantai + 0.01 || (!dalam && ((n.z_lantai - b0.z_lantai).abs() > 0.01 || (n.vol - b0.vol).abs() > batas * b0.vol)) {
            continue;
        }
        let (sb, sr) = (nb.skor(), n.skor());
        if sr < 0.85 * sb || (sr <= sb && n.z_lantai < nb.z_lantai - 0.01) {
            best = i;
            nb = n;
        }
    }
    best
}

/// `tidySearch()`: uji semua [`kandidat`] (`utas` sekaligus). `maju` = jumlah yang sudah selesai (bilah kemajuan); `batal` = berhenti
/// sesudah pengaturan yang sedang diuji (hasilnya sebagian).
pub fn cari(k: &Konteks, op: &Opsi, utas: usize, maju: &AtomicUsize, batal: &AtomicBool) -> Cari {
    let c = kandidat(k, op);
    let urut = AtomicUsize::new(0);
    let mut hasil: Vec<(usize, Result<Nilai, String>)> = std::thread::scope(|t| {
        let h: Vec<_> = (0..utas.max(1))
            .map(|_| {
                t.spawn(|| {
                    let mut o = Vec::new();
                    loop {
                        let i = urut.fetch_add(1, Ordering::Relaxed);
                        let Some(s) = c.get(i).filter(|_| !batal.load(Ordering::Relaxed)) else { return o };
                        let (k2, op2) = s.terapkan(k, op);
                        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| buat_dinilai(&k2, &op2)));
                        o.push((i, r.unwrap_or_else(|_| Err("galat internal".into())).and_then(|(_, n)| n.ok_or_else(|| "tidak ada hasil".into()))));
                        maju.fetch_add(1, Ordering::Relaxed);
                    }
                })
            })
            .collect();
        h.into_iter().flat_map(|h| h.join().unwrap_or_default()).collect()
    });
    hasil.sort_by_key(|q| q.0);
    let baris: Vec<Baris> = hasil.into_iter().map(|(i, nilai)| Baris { set: c[i].clone(), nilai }).collect();
    let terbaik = pilih(&baris, k.num("pZmin"));
    Cari { baris, terbaik }
}

#[cfg(test)]
mod uji_perbaikan {
    #[test]
    fn dari_peringatan() {
        let w = [
            "⚠ RL bawah 200 tidak tercapai: ruang habis, lantai RL 215.5. Lanjut".to_string(),
            "⚠ Jalan berhenti di RL 230. Saran: naikkan kemiringan jalan ke 12.5% di langkah 3".to_string(),
            "peringatan lain".to_string(),
        ];
        let p = |k: &str| if k == "rG" { "10".into() } else { "200".into() };
        assert_eq!(super::perbaikan(&w, p), [("pZmin", "215.5".to_string()), ("rG", "12.5".to_string())]);
        let q = |k: &str| if k == "rG" { "14".into() } else { "215.5".into() };
        assert!(super::perbaikan(&w, q).is_empty());
    }
}
