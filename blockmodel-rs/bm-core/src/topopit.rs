//! Topo × Pit (`topopit_bm.js`): permukaan gabungan yang lebih rendah antara topografi dan desain pit, dan batas permukaan blok.
use crate::js;
use crate::mesh::Mesh;
use crate::model::{Model, baca_ta, ta};
use crate::permukaan::{P3, segitiga_asli};
use crate::poligon::P2;
use crate::reporting::{Fz, Sumber, Asal, lokal32, titik_survei};
use crate::rujukan::{Muka, Rujukan};
use crate::spasial::{Garis, rapat, tin_tampil};
use crate::waktu;
use serde_json::{Map, Value, json};
use std::collections::HashMap;
use std::sync::Arc;

pub const NAMA: &str = "Topo × Pit (gabungan)";
pub const TOPO: &str = "ov:topo";
pub const PIT: &str = "ov:pit";

fn dtm(r: &Rujukan, nama: &str) -> Option<usize> {
    r.muka.iter().position(|m| m.permukaan && !m.lain.contains_key("gab") && m.m.nama == nama)
}
/// Letak permukaan gabungan di Data Referensi
pub fn letak(r: &Rujukan) -> Option<usize> {
    r.muka.iter().position(|m| m.lain.contains_key("gab"))
}
fn ada(g: &Garis) -> bool {
    g.iter().map(Vec::len).sum::<usize>() + g.len() > 2
}
/// Permukaan yang bisa dipilih: kunci dan namanya
pub fn daftar(s: &Sumber) -> Vec<(String, String)> {
    let mut l = vec![];
    if ada(&s.topo) {
        l.push((TOPO.into(), "Data Spasial: topografi".into()));
    }
    if ada(&s.pit) {
        l.push((PIT.into(), "Data Spasial: desain pit".into()));
    }
    for m in s.ruj.muka.iter().filter(|m| m.permukaan && !m.lain.contains_key("gab") && !m.m.t.is_empty()) {
        l.push((format!("md:{}", m.m.nama), format!("{}{}", if m.lain.get("survei").is_some_and(|v| *v == true) { "Survei: " } else { "Permukaan DTM: " }, m.m.nama)));
    }
    l
}
/// `TP.kunci`: sumber terpakai untuk topografi / desain pit. `pilih` = pilihan pengguna, boleh kosong.
pub fn kunci(s: &Sumber, pit: bool, pilih: &str) -> Option<String> {
    let l = daftar(s);
    let ada = |k: &str| l.iter().any(|x| x.0 == k);
    let simpan = letak(&s.ruj).and_then(|i| s.ruj.muka[i].lain["gab"]["src"][if pit { "p" } else { "t" }].as_str().map(String::from)).unwrap_or_default();
    let k = if pilih.is_empty() { simpan } else { pilih.into() };
    let ov = if pit { PIT } else { TOPO };
    if !k.is_empty() && ada(&k) {
        return Some(k);
    }
    if ada(ov) {
        return Some(ov.into());
    }
    let pola: &[&str] = if pit { &["pit", "desain", "design"] } else { &["topo", "asbuilt", "as-built", "survey", "survei"] };
    l.into_iter().map(|x| x.0).find(|k| k.starts_with("md:") && pola.iter().any(|p| k.to_lowercase().contains(p)))
}
pub fn nama(k: Option<&str>) -> &str {
    match k {
        None => "-",
        Some(TOPO) => "topografi Data Spasial",
        Some(PIT) => "desain pit Data Spasial",
        Some(k) => &k[3..],
    }
}
/// `TP.sig`: tanda sumber; data baru = tanda baru
pub fn tanda(s: &Sumber, k: Option<&str>) -> String {
    let Some(k) = k else { return String::new() };
    let garis = |g: &Garis| {
        let n = g.iter().map(Vec::len).sum::<usize>() + g.len().saturating_sub(1);
        // larik datar HTML: string dipisah satu null
        let titik = |mut i: usize| {
            for p in g {
                if i < p.len() {
                    return p[i].map(js::angka).join(",");
                }
                if i == p.len() {
                    return "null,null,null".into();
                }
                i -= p.len() + 1;
            }
            "undefined,undefined,undefined".into()
        };
        let mut t = n.to_string();
        if n > 0 {
            [0, n >> 2, n >> 1, n - 1].iter().for_each(|&i| t += &format!(":{}", titik(i)));
        }
        t
    };
    match k {
        TOPO => format!("{k}{}", garis(&s.topo)),
        PIT => format!("{k}{}", garis(&s.pit)),
        _ => dtm(&s.ruj, &k[3..]).map_or(String::new(), |i| {
            let m = &s.ruj.muka[i].m;
            format!("{k}:{}:{}:{}:{}", m.v.len(), m.t.len(), m.v.first().map_or("undefined".into(), |p| js::angka(p[0])), m.v.last().map_or("undefined".into(), |p| js::angka(p[2])))
        }),
    }
}
/// Topografi / desain pit sudah berganti sejak digabungkan.
pub fn usang(s: &Sumber, m: &Muka) -> bool {
    let g = &m.lain["gab"];
    let k = |a: &str, b: &str| g["src"][a].as_str().unwrap_or(b).to_string();
    g["t"] != tanda(s, Some(&k("t", TOPO))).as_str() || g["p"] != tanda(s, Some(&k("p", PIT))).as_str()
}
fn tin(s: &Sumber, k: &str) -> Option<Mesh> {
    match k {
        TOPO => tin_tampil(&rapat(&s.topo, 2.0)),
        PIT => tin_tampil(&rapat(&s.pit, 2.0)),
        _ => {
            let m = &s.ruj.muka[dtm(&s.ruj, k.get(3..)?)?].m;
            Some(Mesh { v: lokal32(m, s.off), t: m.t.clone(), ..Default::default() })
        }
    }
}

// ---------- tumpang-susun ----------
fn luas(p: &[P2]) -> f64 {
    (0..p.len()).fold(0.0, |s, i| {
        let j = (i + 1) % p.len();
        s + (p[i][0] * p[j][1] - p[j][0] * p[i][1])
    }) / 2.0
}
/// Bagian poligon dengan f ≤ 0
fn potong(p: &[P2], f: impl Fn(P2) -> f64) -> Vec<P2> {
    let n = p.len();
    let mut o = Vec::with_capacity(n + 1);
    for i in 0..n {
        let (c, q) = (p[i], p[(i + n - 1) % n]);
        let (dc, dp) = (f(c), f(q));
        let t = dp / (dp - dc);
        let silang = [q[0] + (c[0] - q[0]) * t, q[1] + (c[1] - q[1]) * t];
        if dc <= 0.0 {
            if dp > 0.0 {
                o.push(silang);
            }
            o.push(c);
        } else if dp <= 0.0 {
            o.push(silang);
        }
    }
    o
}
struct Segi {
    q: [P2; 3],
    /// titik acuan dan normal bidangnya; `None` = tegak
    z: Option<(P3, P3)>,
    b: [f64; 4],
}
impl Segi {
    /// positif = di luar sisi ke-`e`
    fn sisi(&self, e: usize, q: P2) -> f64 {
        let (a, b) = (self.q[e], self.q[(e + 1) % 3]);
        -((b[0] - a[0]) * (q[1] - a[1]) - (b[1] - a[1]) * (q[0] - a[0]))
    }
    fn irisan(&self, a: &[P2]) -> Vec<P2> {
        let mut a = a.to_vec();
        for e in 0..3 {
            if a.is_empty() {
                break;
            }
            a = potong(&a, |q| self.sisi(e, q));
        }
        a
    }
    /// bagian `a` di luar segitiga ini
    fn kurang(&self, a: &[P2], out: &mut Vec<Vec<P2>>) {
        let mut a = a.to_vec();
        for e in 0..3 {
            if a.len() <= 2 {
                break;
            }
            let l = potong(&a, |q| -self.sisi(e, q));
            if l.len() > 2 && luas(&l).abs() > 1e-9 {
                out.push(l);
            }
            a = potong(&a, |q| self.sisi(e, q));
        }
    }
}
fn z_bidang((a, n): (P3, P3), q: P2) -> f64 {
    a[2] - (n[0] * (q[0] - a[0]) + n[1] * (q[1] - a[1])) / n[2]
}
fn segi(m: &Mesh) -> Vec<Option<Segi>> {
    m.t.iter()
        .map(|t| {
            let [a, b, c] = t.map(|i| m.v[i as usize]);
            let mut q = [a, b, c].map(|p| [p[0], p[1]]);
            if luas(&q) < 0.0 {
                q.reverse();
            }
            if luas(&q).abs() < 1e-9 {
                return None;
            }
            let (u, v): (P3, P3) = (std::array::from_fn(|k| b[k] - a[k]), std::array::from_fn(|k| c[k] - a[k]));
            let n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
            let mm = |k: usize| [q[0][k].min(q[1][k]).min(q[2][k]), q[0][k].max(q[1][k]).max(q[2][k])];
            let ([x0, x1], [y0, y1]) = (mm(0), mm(1));
            Some(Segi { q, z: (n[2].abs() >= 1e-12).then_some((a, n)), b: [x0, x1, y0, y1] })
        })
        .collect()
}
struct Indeks {
    k: [f64; 4],
    cs: f64,
    n: [i64; 2],
    sel: HashMap<i64, Vec<u32>>,
}
impl Indeks {
    fn baru(l: &[Option<Segi>]) -> Indeks {
        let (mut k, mut s, mut n) = ([1e18, -1e18, 1e18, -1e18], 0.0, 0usize);
        for t in l.iter().flatten() {
            k = [f64::min(k[0], t.b[0]), f64::max(k[1], t.b[1]), f64::min(k[2], t.b[2]), f64::max(k[3], t.b[3])];
            s += (t.b[1] - t.b[0]) + (t.b[3] - t.b[2]);
            n += 1;
        }
        let mut o = Indeks { k, cs: 1.0, n: [0; 2], sel: HashMap::new() };
        if n == 0 {
            return o;
        }
        o.cs = (s / n as f64 / 2.0).max(0.5);
        loop {
            o.n = [((k[1] - k[0]) / o.cs).floor() as i64 + 1, ((k[3] - k[2]) / o.cs).floor() as i64 + 1];
            if (o.n[0] * o.n[1]) as f64 <= 4e6 {
                break;
            }
            o.cs *= 1.5;
        }
        for (i, t) in l.iter().enumerate() {
            let Some(t) = t else { continue };
            for u in o.kolom(t.b[0], 0)..=o.kolom(t.b[1], 0) {
                for w in o.kolom(t.b[2], 1)..=o.kolom(t.b[3], 1) {
                    o.sel.entry(w * o.n[0] + u).or_default().push(i as u32);
                }
            }
        }
        o
    }
    fn kolom(&self, v: f64, s: usize) -> i64 {
        ((v - self.k[2 * s]) / self.cs).floor() as i64
    }
    /// Segitiga yang kotaknya menindih `b`, masing-masing sekali, menurut urutan sel.
    fn cari(&self, l: &[Option<Segi>], b: [f64; 4], cap: &mut [u32], ke: &mut u32, o: &mut Vec<u32>) {
        o.clear();
        *ke += 1;
        if b[1] < self.k[0] || b[0] > self.k[1] || b[3] < self.k[2] || b[2] > self.k[3] {
            return;
        }
        for u in self.kolom(b[0], 0).max(0)..=self.kolom(b[1], 0).min(self.n[0] - 1) {
            for w in self.kolom(b[2], 1).max(0)..=self.kolom(b[3], 1).min(self.n[1] - 1) {
                for &q in self.sel.get(&(w * self.n[0] + u)).into_iter().flatten() {
                    if std::mem::replace(&mut cap[q as usize], *ke) == *ke {
                        continue;
                    }
                    let t = l[q as usize].as_ref().unwrap().b;
                    if !(t[1] < b[0] || t[0] > b[1] || t[3] < b[2] || t[2] > b[3]) {
                        o.push(q);
                    }
                }
            }
        }
    }
}
/// Z sumber di (x, y) lokal (`TP.zf`): Data Spasial dan survei = TIN yang dipakai Reporting; DTM = segitiganya sendiri, terendah bila bertumpuk.
pub fn z(s: &Sumber, k: &str) -> Option<Fz> {
    match k {
        TOPO => return s.z(Asal::Topo, true),
        PIT => return s.z(Asal::Pit, false),
        _ => {}
    }
    let i = dtm(&s.ruj, k.get(3..)?)?;
    if titik_survei(&s.ruj.muka[i]).is_some()
        && let Some(f) = s.z(Asal::Muka(i), true)
    {
        return Some(f);
    }
    let l = segi(&tin(s, k)?);
    let q = Indeks::baru(&l);
    Some(Arc::new(move |x, y| {
        if !(x >= q.k[0] && x <= q.k[1] && y >= q.k[2] && y <= q.k[3]) {
            return None;
        }
        let sel = q.sel.get(&(q.kolom(y, 1) * q.n[0] + q.kolom(x, 0)))?;
        let di = sel.iter().filter_map(|&t| l[t as usize].as_ref()).filter(|t| (0..3).all(|e| t.sisi(e, [x, y]) <= 1e-9));
        di.filter_map(|t| t.z.map(|b| z_bidang(b, [x, y]))).reduce(|a, b| if b < a { b } else { a })
    }))
}

#[derive(Default)]
pub struct Gabungan {
    /// koordinat lapangan
    pub v: Vec<P3>,
    pub t: Vec<[u32; 3]>,
    /// asal tiap segitiga: 0 topografi, 1 desain pit
    pub asal: Vec<u8>,
    /// potongan segitiga yang dilalui garis potong
    pub n_potong: usize,
}
#[derive(Default)]
struct Susun {
    g: Gabungan,
    no: HashMap<[i64; 3], u32>,
}
impl Susun {
    fn simpan(&mut self, p: &[P2], b: (P3, P3), asal: u8) {
        if p.len() < 3 || luas(p).abs() < 1e-6 {
            return;
        }
        let id: Vec<u32> = p
            .iter()
            .map(|&q| {
                let t = [q[0], q[1], z_bidang(b, q)];
                *self.no.entry(t.map(|v| (v * 1000.0 + 0.5).floor() as i64)).or_insert_with(|| {
                    self.g.v.push(t);
                    self.g.v.len() as u32 - 1
                })
            })
            .collect();
        for w in id[1..].windows(2) {
            if id[0] != w[0] && w[0] != w[1] && id[0] != w[1] {
                self.g.t.push([id[0], w[0], w[1]]);
                self.g.asal.push(asal);
            }
        }
    }
}
/// `TP.bangun`: tumpang-susun tepat dua TIN; di tiap potongan dipakai bidang yang lebih rendah.
pub fn bangun(s: &Sumber, topo: &str, pit: &str) -> Result<Gabungan, String> {
    let (a, b) = tin(s, topo).zip(tin(s, pit)).ok_or("topografi / desain pit belum bisa ditriangulasi")?;
    let (lt, lp) = (segi(&a), segi(&b));
    let (qt, qp) = (Indeks::baru(&lt), Indeks::baru(&lp));
    let mut o = Susun::default();
    let mut c = vec![];
    let (mut cap, mut ke) = (vec![0u32; lp.len()], 0);
    for t in lt.iter().flatten() {
        let Some(zt) = t.z else { continue };
        qp.cari(&lp, t.b, &mut cap, &mut ke, &mut c);
        let mut sisa = vec![t.q.to_vec()];
        for p in c.iter().map(|&i| lp[i as usize].as_ref().unwrap()) {
            let Some(zp) = p.z else { continue };
            let mut baru = vec![];
            for a in sisa {
                let i = p.irisan(&a);
                if i.len() > 2 && luas(&i).abs() > 1e-9 {
                    let d = |q: P2| z_bidang(zt, q) - z_bidang(zp, q);
                    let (bt, bp) = (potong(&i, d), potong(&i, |q| -d(q)));
                    if bt.len() > 2 && bp.len() > 2 && luas(&bt).abs() > 1e-6 && luas(&bp).abs() > 1e-6 {
                        o.g.n_potong += 1;
                    }
                    o.simpan(&bt, zt, 0);
                    o.simpan(&bp, zp, 1);
                    p.kurang(&a, &mut baru);
                } else {
                    baru.push(a);
                }
            }
            sisa = baru;
            if sisa.is_empty() {
                break;
            }
        }
        sisa.iter().for_each(|a| o.simpan(a, zt, 0));
    }
    // bagian desain pit di luar cakupan topografi
    let (mut cap, mut ke) = (vec![0u32; lt.len()], 0);
    for p in lp.iter().flatten() {
        let Some(zp) = p.z else { continue };
        qt.cari(&lt, p.b, &mut cap, &mut ke, &mut c);
        let mut sisa = vec![p.q.to_vec()];
        for t in c.iter().map(|&i| lt[i as usize].as_ref().unwrap()) {
            if sisa.is_empty() {
                break;
            }
            let mut baru = vec![];
            sisa.iter().for_each(|a| t.kurang(a, &mut baru));
            sisa = baru;
        }
        sisa.iter().for_each(|a| o.simpan(a, zp, 1));
    }
    let mut g = o.g;
    if g.v.len() < 3 || g.t.is_empty() {
        return Err("permukaan gabungan kosong".into());
    }
    g.v.iter_mut().for_each(|p| *p = [p[0] + s.off[0], p[1] + s.off[1], p[2]]);
    Ok(g)
}
/// `TP.gabung`: hasilnya sebagai butir Data Referensi; `lama` = permukaan gabungan sebelumnya (warna, opasitas, dan setelannya dipertahankan).
pub fn muka(s: &Sumber, topo: &str, pit: &str, g: Gabungan, ms: i64, lama: Option<&Muka>, warna: [u8; 3]) -> Muka {
    let m = Mesh { nama: lama.map_or(NAMA.into(), |m| m.m.nama.clone()), v: g.v, t: g.t, buang: 0 };
    let mut o = lama.cloned().unwrap_or_else(|| Muka { warna, op: 1.0, ..Muka::baru(Mesh::default(), true, 0) });
    (o.m, o.permukaan, o.tampak) = (Arc::new(m), true, true);
    o.lain.insert("fsrc".into(), ta("Uint8Array", &g.asal));
    o.lain.insert("gab".into(), json!({"t": tanda(s, Some(topo)), "p": tanda(s, Some(pit)), "src": {"t": topo, "p": pit}, "at": waktu::iso(waktu::sekarang()), "nC": g.n_potong, "ms": ms}));
    o
}
/// Asal tiap segitiga permukaan gabungan: `true` = desain pit
pub fn asal(m: &Muka) -> Option<Vec<bool>> {
    let a: Vec<bool> = baca_ta(m.lain.get("fsrc")?).ok()?.iter().map(|v| *v != 0.0).collect();
    (a.len() == m.m.t.len()).then_some(a)
}
pub fn garis_tampil(m: &Muka) -> bool {
    m.lain.get("gab").is_some_and(|g| g["garis"] != false)
}

pub struct Lin {
    pub nama: &'static str,
    pub pit: bool,
    pub g: Garis,
}
/// `TP.garis`: kontur topografi dan garis jenjang pit di atas permukaan gabungan, dipotong di bagian yang tidak terpakai.
pub fn garis(s: &Sumber, m: &Muka) -> Vec<Lin> {
    let src = &m.lain["gab"]["src"];
    let (Some(t), Some(p)) = (src["t"].as_str(), src["p"].as_str()) else { return vec![] };
    let potong = |g: &Garis, lain: Option<Fz>, pit: bool| {
        let mut o: Garis = vec![];
        for l in g {
            let mut c: Vec<P3> = vec![];
            for w in l.windows(2) {
                let q: P3 = std::array::from_fn(|k| (w[0][k] + w[1][k]) / 2.0);
                let zo = lain.as_ref().and_then(|f| f(q[0], q[1]));
                if zo.is_none_or(|z| if pit { q[2] < z - 0.05 } else { q[2] <= z + 0.05 }) {
                    let n = |p: P3| [p[0], p[1], p[2] + 0.08];
                    if c.is_empty() {
                        c.push(n(w[0]));
                    }
                    c.push(n(w[1]));
                } else if !c.is_empty() {
                    o.push(std::mem::take(&mut c));
                }
            }
            if !c.is_empty() {
                o.push(c);
            }
        }
        o
    };
    // awan titik dan segitiga 3DFACE bukan garis
    let layak = |g: &Garis| g.len() > 1 && !segitiga(g);
    let mut o = vec![];
    if t == TOPO && layak(&s.topo) {
        o.push(Lin { nama: "Kontur topografi", pit: false, g: potong(&s.topo, z(s, p), false) });
    }
    if p == PIT && layak(&s.pit) {
        o.push(Lin { nama: "Garis jenjang pit", pit: true, g: potong(&rapat(&s.pit, 2.0), z(s, t), true) });
    }
    o
}
fn segitiga(g: &Garis) -> bool {
    let n = g.iter().filter(|p| p.len() == 3 || (p.len() == 4 && p[0][..2] == p[3][..2])).count();
    g.len() >= 50 && n as f64 / g.len() as f64 > 0.6 || segitiga_asli(g).is_some()
}
/// `TP.ekspor`: nama tanpa ekstensi, isi `.str`, isi `.dtm`
pub fn ekspor(m: &Mesh) -> (String, String, String) {
    let n = crate::reporting::nama_berkas(&m.nama);
    let n = Some(n.trim_matches('_')).filter(|n| !n.is_empty()).unwrap_or("TopoPit").to_string();
    let mut s = vec![format!("{n},{},,ssi_styles:styles.ssi", waktu::surpac(waktu::sekarang())), "0, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000".into()];
    s.extend(m.v.iter().map(|p| format!("1, {}, {}, {},", js::to_fixed(p[1], 3), js::to_fixed(p[0], 3), js::to_fixed(p[2], 3))));
    s.extend(["0, 0.000, 0.000, 0.000,".into(), "0, 0.000, 0.000, 0.000, END".into()]);
    let mut d = vec![format!("{n}.str,"), "0, 0.000, 0.000, 0.000, END".into(), "OBJECT, 1,".into(), "TRISOLATION, 1, neighbours=no, validated=true, closed=no".into()];
    d.extend(m.t.iter().enumerate().map(|(i, t)| format!("{}, {}, {}, {}, 0, 0, 0,", i + 1, t[0] + 1, t[1] + 1, t[2] + 1)));
    d.push("END".into());
    (n, s.join("\r\n") + "\r\n", d.join("\r\n") + "\r\n")
}

// ---------- batas permukaan blok ----------
pub const BAWAH: u8 = 1;
pub const ANTARA: u8 = 2;
/// `TP.mask` menurut titik pusat blok: `BAWAH` = di bawah permukaan gabungan, `ANTARA` = di antara desain pit dan topografi.
pub fn topeng(s: &Sumber, m: &Model, topo: Option<&str>, pit: Option<&str>) -> Vec<u8> {
    let Some(t) = topo.and_then(|k| z(s, k)) else { return vec![0; m.n] };
    let p = pit.filter(|p| topo != Some(p)).and_then(|k| z(s, k));
    (0..m.n)
        .map(|i| {
            let (x, y, z) = (m.x[i] - s.off[0], m.y[i] - s.off[1], m.z[i]);
            if !t(x, y).is_some_and(|t| z <= t) {
                return 0;
            }
            match p.as_ref().and_then(|p| p(x, y)) {
                Some(p) if z >= p => ANTARA,
                _ => BAWAH,
            }
        })
        .collect()
}

/// `RPX.keRef`: titik survei menjadi butir Data Referensi bersama titik aslinya, supaya hitungannya tetap memakai titik itu.
pub fn survei(nama: &str, p: Vec<P3>, off: [f64; 2]) -> Muka {
    let mut m = tin_tampil(std::slice::from_ref(&p)).unwrap_or_default();
    m.nama = nama.into();
    m.v.iter_mut().for_each(|q| *q = [q[0] + off[0], q[1] + off[1], q[2]]);
    let kol = |k: usize| ta("Float64Array", &p.iter().flat_map(|q| q[k].to_le_bytes()).collect::<Vec<_>>());
    let mut lain = Map::new();
    lain.insert("survei".into(), Value::Bool(true));
    lain.insert("pts".into(), json!({"x": kol(0), "y": kol(1), "z": kol(2)}));
    Muka { warna: [0xb0, 0x8d, 0x57], op: 0.55, tampak: false, lain, ..Muka::baru(m, true, 0) }
}
