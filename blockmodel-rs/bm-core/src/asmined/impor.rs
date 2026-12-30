//! Impor boundary dan titik pick-up, isian dari nama berkas, dan kelas kadar dari block model (`amPtsFile`, `amnyata.js`).
use super::sampel::{TabelCsv, angka};
use super::{AsMined, Bawaan, Data, Kelas, Register, Syarat, Titik, Tujuan};
use crate::berkas::{baca_garis, ekstensi, pangkal, teks_utf8};
use crate::js;
use crate::model::{KOSONG, Model};
use crate::tin::js_hypot;
use indexmap::IndexMap;
use regex::Regex;
use std::collections::HashMap;
use std::sync::LazyLock;

/// `AMN.nama`: flitch, tanggal, dan pit dari nama berkas, mis. `ACT_SO261106OB_272-5_271_Z3.csv`
pub fn dari_nama(nama: &str) -> Bawaan {
    static RL: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(\d{1,4}(?:-\d{1,2})?)_(\d{1,4}(?:-\d{1,2})?)(_|$)").unwrap());
    static TGL: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[A-Za-z](\d{2})(\d{2})(\d{2})\d?([A-Za-z_]|$)").unwrap());
    static PIT: LazyLock<Regex> = LazyLock::new(|| Regex::new("^[A-Za-z][A-Za-z0-9]{0,7}$").unwrap());
    let b = tanpa_ekstensi(nama);
    let mut o = Bawaan::default();
    let mut akhir = None;
    // pasangan RL yang boleh tumpang tindih; yang terakhir menang
    let awal = std::iter::once(0).chain(b.match_indices('_').map(|(i, _)| i + 1));
    for i in awal {
        if let Some(c) = RL.captures(&b[i..]) {
            let v = [1, 2].map(|k| js::parse_float(&c[k].replacen('-', ".", 1)));
            let (t, d) = (v[0].max(v[1]), v[0].min(v[1]));
            if t - d > 0.0 && t - d <= 12.0 {
                o.b = Some([t, d]);
                akhir = Some(i + c.get(2).unwrap().end());
            }
        }
    }
    if let Some(c) = TGL.captures(b) {
        let (bl, h): (u32, u32) = (c[2].parse().unwrap(), c[3].parse().unwrap());
        if (1..=12).contains(&bl) && (1..=31).contains(&h) {
            o.tanggal = format!("20{}-{}-{}", &c[1], &c[2], &c[3]);
        }
    }
    let ekor = match akhir {
        Some(i) => b[i..].strip_prefix('_').unwrap_or(&b[i..]),
        None if b.contains('_') => b.rsplit('_').next().unwrap(),
        None => "",
    };
    if PIT.is_match(ekor) {
        o.pit = ekor.to_uppercase();
    }
    o
}
fn tanpa_ekstensi(n: &str) -> &str {
    n.rsplit_once('.').filter(|(_, e)| !e.is_empty()).map_or(n, |a| a.0)
}
/// Flitch dan tanggal dari nama berkas, sekali per nama
#[derive(Default)]
pub struct NamaBerkas(HashMap<String, Bawaan>);
impl NamaBerkas {
    fn isi(&mut self, n: &str) -> &Bawaan {
        if !self.0.contains_key(n) {
            self.0.insert(n.into(), dari_nama(n));
        }
        &self.0[n]
    }
    pub fn flitch(&mut self, n: &str) -> Option<[f64; 2]> {
        self.isi(n).b
    }
    pub fn tanggal(&mut self, n: &str) -> &str {
        &self.isi(n).tanggal
    }
}

/// median nilai mutlak satu kolom di 200 baris pertama
fn besar(r: &[Vec<String>], c: usize) -> f64 {
    let mut v: Vec<f64> = r.iter().take(200).map(|r| angka(r.get(c)).abs()).filter(|v| v.is_finite()).collect();
    v.sort_by(f64::total_cmp);
    v.get(v.len() / 2).copied().unwrap_or(f64::NAN)
}
/// Kolom X: dua kolom berdampingan yang sama-sama besar adalah Easting dan Northing
fn kolom_xy(r: &[Vec<String>], n: usize) -> Option<usize> {
    let b: Vec<f64> = (0..n).map(|c| besar(r, c)).collect();
    (0..n.saturating_sub(1)).find(|&c| b[c] >= 1000.0 && b[c + 1] >= 1000.0)
}
fn lebar(r: &[Vec<String>]) -> usize {
    r.iter().map(Vec::len).max().unwrap_or(0)
}

/// Titik pick-up CSV (`amPtsFile`): menurut judul kolom; tanpa judul menurut besarnya nilai
fn titik_csv(t: &str, berkas: &str) -> Vec<Titik> {
    let pola = |p: &str| Regex::new(&format!("(?i)^({p})$")).unwrap();
    let T { h, mut r } = TabelCsv::baca(t).into();
    let k = |p: &str| h.iter().position(|c| pola(p).is_match(c));
    let (mut x, mut y, mut z) = (k("x|east|easting|e"), k("y|north|northing|n"), k("z|rl|elev|elevation|h|height"));
    let (mut id, mut kode) = (k("id|pt|point|ptid|point_?id|name|no|nama"), k("code|kode|desc|description|keterangan|ket|remark|layer"));
    if x.is_none() || y.is_none() {
        if h.iter().filter(|v| angka(Some(v)).is_finite()).count() >= 3 {
            r.push(h);
        }
        let n = lebar(&r);
        if let Some(j) = kolom_xy(&r, n) {
            (x, y) = (Some(j), Some(j + 1));
            z = (j + 2 < n && besar(&r, j + 2).is_finite()).then_some(j + 2);
            kode = (j + 3 < n).then_some(j + 3);
            id = (j > 0).then(|| j - 1);
        } else {
            let a: Vec<bool> = r.first().into_iter().flatten().map(|v| angka(Some(v)).is_finite()).collect();
            let a = |i: usize| a.get(i) == Some(&true);
            (x, y, z) = (Some(0), Some(1), Some(2));
            if a(0) && a(1) && a(2) && !a(3) {
                kode = Some(3);
            } else if !a(0) {
                (id, x, y, z, kode) = (Some(0), Some(1), Some(2), Some(3), Some(4));
            }
        }
    }
    r.iter()
        .filter_map(|r| {
            let g = |i: Option<usize>| i.map_or(f64::NAN, |i| angka(r.get(i)));
            let t = |i: Option<usize>| i.and_then(|i| r.get(i)).cloned().unwrap_or_default();
            let p = [g(x), g(y), g(z)];
            (p[0].is_finite() && p[1].is_finite()).then(|| Titik { p, id: t(id), kode: t(kode), berkas: berkas.into() })
        })
        .collect()
}
struct T {
    h: Vec<String>,
    r: Vec<Vec<String>>,
}
impl From<TabelCsv> for T {
    fn from(t: TabelCsv) -> T {
        T { h: t.h, r: t.r }
    }
}
/// Titik pick-up dari CSV, STR, atau DXF
pub fn titik(isi: &[u8], nama: &str, yx: bool) -> Result<Vec<Titik>, String> {
    if !matches!(ekstensi(nama).as_str(), "str" | "dxf") {
        return Ok(titik_csv(&teks_utf8(isi), nama));
    }
    let kode = tanpa_ekstensi(nama);
    Ok(baca_garis(isi, nama, yx)?.into_iter().flat_map(|r| r.p).map(|p| Titik { p, id: String::new(), kode: kode.into(), berkas: nama.into() }).collect())
}

/// `csvPts`: boundary CSV, titik berurutan ID,X,Y,Z,kode
pub fn boundary_csv(t: &str) -> Vec<Titik> {
    let t = t.strip_prefix('\u{feff}').unwrap_or(t);
    let l: Vec<&str> = t.split('\n').map(|l| l.strip_suffix('\r').unwrap_or(l)).filter(|l| !l.trim().is_empty()).collect();
    let Some(a) = l.first() else { return vec![] };
    let mut d = (0, ',');
    for c in [',', ';', '\t'] {
        let n = a.matches(c).count() + 1;
        if n > d.0 {
            d = (n, c);
        }
    }
    let lepas = |v: &str| {
        let v = v.trim();
        let v = v.strip_prefix('"').unwrap_or(v);
        v.strip_suffix('"').unwrap_or(v).to_string()
    };
    let mut r: Vec<Vec<String>> = l.iter().map(|l| l.split(d.1).map(lepas).collect()).collect();
    if r[0].iter().any(|v| !v.is_empty() && !angka(Some(v)).is_finite()) {
        r.remove(0);
    }
    let n = lebar(&r);
    let j = kolom_xy(&r, n).unwrap_or((n >= 4) as usize);
    r.iter()
        .filter_map(|r| {
            let p = [j, j + 1, j + 2].map(|i| angka(r.get(i)));
            let t = |i: Option<usize>| i.and_then(|i| r.get(i)).cloned().unwrap_or_default();
            (p[0].is_finite() && p[1].is_finite()).then(|| Titik { p, id: t(j.checked_sub(1)), kode: t(Some(j + 3)), berkas: String::new() })
        })
        .collect()
}
/// garis tepi memotong dirinya sendiri
fn memotong(p: &[[f64; 3]]) -> bool {
    let n = p.len();
    let x = |a: [f64; 3], b: [f64; 3], c: [f64; 3], d: [f64; 3]| {
        let (r, s) = ([b[0] - a[0], b[1] - a[1]], [d[0] - c[0], d[1] - c[1]]);
        let den = r[0] * s[1] - r[1] * s[0];
        if den.abs() < 1e-12 {
            return false;
        }
        let q = [c[0] - a[0], c[1] - a[1]];
        let di = |t: f64| t > 1e-9 && t < 1.0 - 1e-9;
        di((q[0] * s[1] - q[1] * s[0]) / den) && di((q[0] * r[1] - q[1] * r[0]) / den)
    };
    (0..n).any(|i| (i + 2..n).any(|k| !(i == 0 && k == n - 1) && x(p[i], p[(i + 1) % n], p[k], p[(k + 1) % n])))
}

/// Laporan impor boundary satu berkas
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Hasil {
    /// nomor poligon yang ditambahkan
    pub baru: Vec<usize>,
    pub teks: String,
    pub awas: bool,
}
impl AsMined {
    /// `amBndFile`: STR / DXF = semua string ≥ 3 titik; CSV = satu poligon yang titiknya sekaligus jadi titik atap
    pub fn impor_boundary(&mut self, isi: &[u8], nama: &str, yx: bool, b: [f64; 2], id: &mut dyn FnMut() -> String) -> Hasil {
        let gagal = |t: String| Hasil { teks: format!("{nama}: {t}"), awas: true, ..Default::default() };
        let rl = |b: [f64; 2]| format!("{}–{}", crate::tonase::fmt(b[0]), crate::tonase::fmt(b[1]));
        let polos = tanpa_ekstensi(pangkal(nama));
        if !matches!(ekstensi(nama).as_str(), "csv" | "txt") {
            let l = match baca_garis(isi, nama, yx) {
                Ok(l) => l,
                Err(e) => return gagal(e),
            };
            let (mut baru, mut buang, mut per) = (vec![], 0, IndexMap::<String, usize>::new());
            for (j, r) in l.iter().enumerate() {
                if r.p.len() < 3 {
                    buang += 1;
                    continue;
                }
                let n = if l.len() > 1 { format!("{polos} #{}", j + 1) } else { polos.into() };
                if let Some(i) = self.tambah(&r.p, &n, &Bawaan::default(), b, id()) {
                    *per.entry(rl(self.data.poligon[i].b)).or_default() += 1;
                    baru.push(i);
                }
            }
            let mut t = format!("{nama}: {} boundary ditambahkan", baru.len());
            if !per.is_empty() {
                t += &format!(": {}", per.iter().map(|(k, n)| format!("flitch RL {k} ({n})")).collect::<Vec<_>>().join(", "));
            }
            if buang > 0 {
                t += &format!(" · {buang} string bukan poligon dilewati");
            }
            let lain: usize = per.iter().filter(|p| *p.0 != rl(b)).map(|p| p.1).sum();
            if lain > 0 {
                t += &format!(". {lain} boundary masuk ke flitch lain menurut elevasinya");
            }
            return Hasil { awas: baru.is_empty() || lain > 0, baru, teks: t };
        }
        let q = boundary_csv(&teks_utf8(isi));
        let mut p: Vec<[f64; 3]> = vec![];
        for t in &q {
            if p.last().is_none_or(|a| js_hypot(t.p[0] - a[0], t.p[1] - a[1]) > 0.02) {
                p.push(t.p);
            }
        }
        if p.len() > 3 && js_hypot(p[0][0] - p[p.len() - 1][0], p[0][1] - p[p.len() - 1][1]) < 0.02 {
            p.pop();
        }
        if p.len() < 3 {
            return gagal("kurang dari 3 titik".into());
        }
        let bw = Bawaan { sumber: nama.into(), ..dari_nama(nama) };
        let Some(i) = self.tambah(&p, polos, &bw, b, id()) else { return gagal("poligon yang sama sudah ada di flitch itu".into()) };
        if self.reg.pit.is_empty() {
            self.reg.pit = bw.pit.clone();
        }
        self.data.atap.retain(|t| t.berkas != nama);
        self.data.atap.extend(q.into_iter().filter(|t| t.p[2].is_finite()).map(|t| Titik { berkas: nama.into(), ..t }));
        let mut t = format!("{nama}: 1 poligon {} titik ke flitch RL {}", p.len(), rl(self.data.poligon[i].b));
        t += if bw.b.is_some() { " (dari nama berkas)" } else { " (nama berkas tanpa RL)" };
        for (l, v) in [("tanggal", &bw.tanggal), ("pit", &bw.pit)] {
            if !v.is_empty() {
                t += &format!(" · {l} {v}");
            }
        }
        t += " · titiknya juga jadi titik atap";
        let silang = memotong(&p);
        if silang {
            t += ". Urutan titik membuat poligon memotong dirinya sendiri: berkas ini mungkin berisi lebih dari satu dig block. Periksa di plan, perbaiki dengan Edit bentuk atau digit ulang";
        }
        Hasil { baru: vec![i], awas: silang || bw.b.is_none(), teks: t }
    }
    /// `amPtsFile`: hasil = jumlah titik yang ditambahkan
    pub fn impor_titik(&mut self, isi: &[u8], nama: &str, yx: bool, atap: bool) -> Result<usize, String> {
        let t = titik(isi, nama, yx)?;
        let n = t.len();
        if atap { &mut self.data.atap } else { &mut self.data.lantai }.extend(t);
        Ok(n)
    }
}

/// `AMN.kelasModel`: kelas dari atribut kalkulasi `IIF(au>=…,"KODE",…)`, atau kadar terendah tiap kategori material
pub type KelasModel = (String, f64, Option<f64>, Option<Syarat>);
pub fn kelas_model(m: &Model, attr: &str) -> Option<(Vec<KelasModel>, String)> {
    let v: String = attr.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '_').collect();
    let mut r: Option<(Vec<_>, String)> = None;
    if !v.is_empty() {
        let ada = Regex::new(&format!(r"(?i-u:\b){v}(?-u:\b)")).ok()?;
        let re = Regex::new(&format!(r#"(?i)(?-u:\b){v}\s*>=\s*([0-9.]+)\s*(?:AND\s+{v}\s*<\s*([0-9.]+)\s*)?,\s*"([^"]+)""#)).ok()?;
        let syarat = Regex::new(r"(?i)^\s*([a-z_]\w*)\s*(>=|<=|>|<)\s*([0-9.]+)\s*AND\s*$").unwrap();
        for (n, e) in m.mdl["expr"].as_object().into_iter().flatten() {
            let Some(e) = e.as_str().filter(|e| ada.is_match(&e.to_lowercase()) || ada.is_match(e)) else { continue };
            let l: Vec<_> = re
                .captures_iter(e)
                .map(|c| {
                    // syarat atribut lain di antara `IIF(` dan kadar
                    let depan = &e[..c.get(0).unwrap().start()];
                    let depan = &depan[depan.rfind('(').map_or(0, |i| i + 1)..];
                    let sy = syarat.captures(depan).map(|s| (s[1].to_string(), s[2].to_string(), js::number(&s[3])));
                    (c[3].to_uppercase(), js::number(&c[1]), c.get(2).map(|h| js::number(h.as_str())), sy)
                })
                .collect();
            if l.len() >= 2 && r.as_ref().is_none_or(|b| l.len() > b.0.len()) {
                r = Some((l, format!("aturan kolom {n} di block model")));
            }
        }
    }
    if r.is_some() {
        return r;
    }
    let re = Regex::new("(?i)mat|class|kelas|ore").unwrap();
    let (n, c) = m.kat.iter().find(|k| re.is_match(k.0))?;
    let g = m.num.get(attr)?;
    let mut lo: IndexMap<String, f64> = IndexMap::new();
    for i in (0..m.n).step_by((m.n / 200_000).max(1)) {
        let (k, g) = (c.kode[i], g[i] as f64);
        if k != KOSONG && g.is_finite() {
            let q = lo.entry(c.kamus[k as usize].clone()).or_insert(g);
            *q = q.min(g);
        }
    }
    crate::lembar::urut_kunci(&mut lo);
    let mut l: Vec<(String, f64)> = lo.into_iter().map(|(k, v)| (k.to_uppercase(), js::r_fixed(v, 2))).filter(|q| q.1 > 0.0).collect();
    l.sort_by(|a, b| a.1.total_cmp(&b.1));
    (l.len() >= 2).then(|| {
        let atas: Vec<f64> = l.iter().map(|q| q.1).collect();
        (l.into_iter().enumerate().map(|(i, (k, v))| (k, v, atas.get(i + 1).copied(), None)).collect(), format!("kadar terendah tiap kategori kolom {n} (perkiraan dari data)"))
    })
}
/// `AMN.pakaiKelas`: `false` = block model tidak membawa aturan kelas
pub fn pakai_kelas_model(m: &Model, attr: &str, r: &mut Register, d: &mut Data) -> bool {
    let Some((l, sumber)) = kelas_model(m, attr) else { return false };
    let mut no = 19;
    let lama = std::mem::take(&mut r.kelas);
    for (k, lo, hi, syarat) in l {
        if ["WASTE", "WS", "BLANK"].contains(&k.as_str()) {
            continue;
        }
        let (n, w) = lama.iter().rev().find(|q| q.kode == k).map(|q| (q.no, q.warna.clone())).unwrap_or_else(|| {
            let (n, w) = match k.as_str() {
                "MO" => (13, "#ffd43b"),
                "LG" => (14, "#4caf50"),
                "HG" => (17, "#ff1a1a"),
                "SG" | "VHG" => (18, "#c2185b"),
                _ => {
                    no += 1;
                    (no - 1, "#7048e8")
                }
            };
            (n, w.into())
        });
        r.kelas.push(Kelas { kode: k, lo: Some(lo), hi, no: n, warna: w, syarat });
    }
    lengkapi_tujuan(r);
    (r.sumber_kelas, r.kelas_cek) = (sumber, 2);
    let kunci: Vec<bool> = d.poligon.iter().map(|x| d.terkunci(x)).collect();
    d.poligon.iter_mut().zip(kunci).filter(|q| !q.1).for_each(|(x, _)| x.ore.clear());
    true
}
/// Kolom sulfur di rumus block model yang menghasilkan "OX", mis. `stot` di `IIF(stot<0.6,"OX",…)`
pub(super) fn kolom_oksidasi(m: &Model) -> Option<String> {
    let re = Regex::new(r#"(?i)([a-z_]\w*)\s*<=?\s*[0-9.]+\s*,\s*"OX"#).unwrap();
    let n = m.mdl["expr"].as_object()?.values().filter_map(|e| re.captures(e.as_str()?).map(|c| c[1].to_string())).next()?;
    m.num.keys().find(|k| k.eq_ignore_ascii_case(&n)).cloned()
}
/// Kelas project lama yang batasnya masih sama dengan rumus block model diberi syarat rumus itu
pub(super) fn lengkapi_syarat(m: &Model, attr: &str, r: &mut Register) {
    if !r.sumber_kelas.starts_with("aturan kolom") {
        return;
    }
    for (k, lo, hi, sy) in kelas_model(m, attr).into_iter().flat_map(|l| l.0) {
        if let Some(q) = r.kelas.iter_mut().find(|q| q.kode == k && q.lo == Some(lo) && q.hi == hi) {
            q.syarat = sy;
        }
    }
}
/// Kelas tanpa aturan sendiri: setinggi HG ke atas ikut tujuan HG, di bawahnya bila sulfida atau transisi ikut LGSF, kecuali LGTR ke ROM (pemilik). Aturan `WS*` harus
/// mendahului `*OX`, kalau tidak waste oksida ke stockpile.
pub(super) fn lengkapi_tujuan(r: &mut Register) {
    let cari = |r: &Register, p: &str| r.tujuan.iter().position(|t| t.pola.eq_ignore_ascii_case(p));
    if let (Some(o), Some(w)) = (cari(r, "*OX"), cari(r, "WS*"))
        && w > o
    {
        let t = r.tujuan.remove(w);
        r.tujuan.insert(o, t);
    }
    let hg = r.kelas.iter().find(|q| q.kode == "HG").and_then(|q| q.lo);
    for (k, lo) in r.kelas.iter().map(|q| (q.kode.clone(), q.lo)).collect::<Vec<_>>() {
        let sendiri = |x: &str| r.tujuan.iter().any(|t| !t.pola.starts_with('*') && super::cocok(&t.pola, &format!("{k}{x}")));
        let (sf, tr, ada) = (sendiri("SF"), sendiri("TR"), sendiri("SF") || sendiri("OX"));
        let tinggi = lo.zip(hg).is_none_or(|(a, b)| a >= b);
        let contoh = |p: &str| r.tujuan.iter().find(|t| t.pola.to_uppercase().starts_with(p)).cloned();
        if tinggi && !ada && let Some(h) = contoh("HG") {
            r.tujuan.insert(0, Tujuan { pola: format!("{k}*"), ..h });
        } else if !tinggi && let Some(l) = contoh("LGSF") {
            for (x, _) in [("SF", sf), ("TR", tr || k == "LG")].into_iter().filter(|q| !q.1) {
                r.tujuan.insert(0, Tujuan { pola: format!("{k}{x}"), ..l.clone() });
            }
        }
    }
    if r.tujuan_untuk("LGTR").is_none() && let Some(h) = r.tujuan.iter().find(|t| t.pola.to_uppercase().starts_with("HG")).cloned() {
        r.tujuan.insert(0, Tujuan { pola: "LGTR".into(), ..h });
    }
}
