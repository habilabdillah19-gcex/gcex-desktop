//! Ekspor dig block dan string (STR teks / biner + .ssi, DXF), CSV, dan pemeriksaan dig block sebelum dig plan terbit.
use crate::flitch::{calon, tebal};
use crate::js::{self, angka, to_fixed};
use crate::model::Model;
use crate::pilih::{Atur, IndeksZ};
use crate::poligon::{P2, dalam, di_garis, lebar_min, potong_sendiri, pusat};
use crate::satuan::{el_met, el_met_u, el_unit};
use crate::setelan::Setelan;
use crate::strdb::Garis;
use crate::tonase::{Butir, Cincin, Hitung, butir, fmt, lubang, rl_nama};
use crate::{digblock, waktu, warna};
use std::collections::BTreeMap;

/// Nama dan isi file hasil ekspor.
pub type Hasil = (String, Vec<u8>);

/// Bahan ekspor sebuah project.
#[derive(Clone, Copy)]
pub struct Bahan<'a> {
    pub m: &'a Model,
    pub u: &'a Atur,
    pub s: &'a Setelan,
    pub zix: Option<&'a IndeksZ>,
    pub l: &'a [Garis],
    pub off: P2,
    pub zona: &'a str,
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Bentuk {
    StrTeks,
    StrBiner,
    Dxf,
}

/// Nama file aman: selain huruf, angka, `_`, dan `-` menjadi satu `_`
pub fn aman(t: &str) -> String {
    let mut o = String::new();
    for c in t.chars() {
        if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
            o.push(c);
        } else if !o.ends_with('\u{1}') {
            o.push('\u{1}');
        }
    }
    o.replace('\u{1}', "_")
}
fn nama_dig(zona: &str, b: [f64; 2]) -> String {
    format!("DigPlan_{}_{}-{}", aman(zona), rl_nama(b[0]), rl_nama(b[1]))
}
fn f3(v: f64) -> String {
    to_fixed(v, 3)
}

/// `dxfLengkap`: DXF R12 utuh. Tiap string = POLYLINE di layer bernama nomornya, berwarna ACI terdekat.
/// `z_kepala` = elevasi string ikut ditulis di kepala POLYLINE (as-mined)
pub(crate) fn dxf(l: &[&Garis], off: P2, z_kepala: bool) -> Vec<u8> {
    let mut e: Vec<String> = vec![];
    let (mut lapis, mut k) = (indexmap::IndexMap::<i64, i64>::new(), crate::spasial::KOTAK_KOSONG);
    for s in l {
        let (ly, w) = (s.no.to_string(), warna::aci(&s.warna));
        lapis.entry(s.no).or_insert(w);
        let z = s.titik.first().filter(|_| z_kepala).map_or("0.0".into(), |q| f3(q[2]));
        e.extend(["0", "POLYLINE", "8", &ly, "62", &w.to_string(), "66", "1", "70", if s.tutup { "9" } else { "8" }, "10", "0.0", "20", "0.0", "30", &z].map(String::from));
        for q in &s.titik {
            let p = [q[0] + off[0], q[1] + off[1], q[2]].map(f3);
            crate::spasial::perluas(&mut k, std::array::from_fn(|i| js::number(&p[i])));
            e.extend(["0", "VERTEX", "8", &ly, "10", &p[0], "20", &p[1], "30", &p[2], "70", "32"].map(String::from));
        }
        e.extend(["0", "SEQEND", "8", &ly].map(String::from));
    }
    dxf_bungkus(lapis.iter().map(|(n, w)| (n.to_string(), *w)), k, e)
}
/// `dxfLengkap`: kepala, tabel lapisan (nama, warna ACI), dan penutup di sekeliling entitas `e`
pub(crate) fn dxf_bungkus(lapis: impl ExactSizeIterator<Item = (String, i64)>, mut k: [f64; 6], e: Vec<String>) -> Vec<u8> {
    if k[1] < k[0] {
        k = [0.0; 6];
    }
    let k = k.map(f3);
    let mut o: Vec<String> = [
        "0", "SECTION", "2", "HEADER", "9", "$ACADVER", "1", "AC1009", "9", "$INSBASE", "10", "0.0", "20", "0.0", "30", "0.0", "9", "$EXTMIN", "10", &k[0], "20", &k[2], "30", &k[4], "9", "$EXTMAX", "10", &k[1], "20",
        &k[3], "30", &k[5], "0", "ENDSEC", "0", "SECTION", "2", "TABLES", "0", "TABLE", "2", "LTYPE", "70", "1", "0", "LTYPE", "2", "CONTINUOUS", "70", "64", "3", "Solid line", "72", "65", "73", "0", "40", "0.0", "0",
        "ENDTAB", "0", "TABLE", "2", "LAYER", "70", &(lapis.len() + 1).to_string(), "0", "LAYER", "2", "0", "70", "0", "62", "7", "6", "CONTINUOUS",
    ]
    .map(String::from)
    .into();
    for (n, w) in lapis.filter(|x| x.0 != "0") {
        o.extend(["0", "LAYER", "2", &n, "70", "0", "62", &w.to_string(), "6", "CONTINUOUS"].map(String::from));
    }
    o.extend(
        ["0", "ENDTAB", "0", "TABLE", "2", "STYLE", "70", "1", "0", "STYLE", "2", "STANDARD", "70", "0", "40", "0.0", "41", "1.0", "50", "0.0", "71", "0", "42", "0.2", "3", "txt", "4", "", "0", "ENDTAB", "0", "ENDSEC", "0", "SECTION", "2", "BLOCKS", "0", "ENDSEC", "0", "SECTION", "2", "ENTITIES"]
            .map(String::from),
    );
    o.extend(e);
    o.extend(["0", "ENDSEC", "0", "EOF"].map(String::from));
    (o.join("\r\n") + "\r\n").into_bytes()
}
/// .ssi pasangan file .str
pub(crate) fn ssi(s: &Setelan, l: &[&Garis], nama: &str) -> Option<Hasil> {
    let mut m = BTreeMap::new();
    for q in l.iter().filter(|q| q.no > 0) {
        m.entry(q.no).or_insert(q.warna.to_lowercase());
    }
    (s.ssi_ikut && !m.is_empty()).then(|| (format!("{nama}.ssi"), s.gaya().tulis(&m).into_bytes()))
}
fn titik_str<'a>(s: &'a Garis, off: P2) -> impl Iterator<Item = [f64; 3]> + 'a {
    // N, E, Z; string tertutup kembali ke titik pertama
    s.titik.iter().chain(s.titik.first().filter(|_| s.tutup)).map(move |q| [q[1] + off[1], q[0] + off[0], q[2]])
}

impl Bahan<'_> {
    fn hitung(&self, b: [f64; 2]) -> Vec<Butir> {
        butir(&Hitung::baru(self.m, self.u, self.s, self.zix, b), self.l, self.off, self.zona)
    }
    /// `dbStrings`: dig block tercentang di flitch `b` beserta garis gandanya
    pub fn string_dig(&self, b: [f64; 2]) -> Vec<usize> {
        let mut o = vec![];
        for (i, g) in self.l.iter().enumerate().filter(|(_, g)| g.di_flitch(b) && self.s.cetak.get(&g.kunci()) != Some(&false)) {
            o.push(i);
            o.extend((0..self.l.len()).filter(|&j| self.l[j].induk.as_ref().is_some_and(|p| *p == g.id && !p.is_empty())));
        }
        o
    }
    /// `dbExport`: nomor-warna yang bentrok sudah diputuskan pemanggil. Kosong = tidak ada dig block.
    pub fn dig(&self, b: [f64; 2], x: Bentuk, ms: i64) -> Vec<Hasil> {
        let l: Vec<&Garis> = self.string_dig(b).into_iter().map(|i| &self.l[i]).collect();
        if l.is_empty() {
            return vec![];
        }
        let n = nama_dig(self.zona, b);
        if x == Bentuk::Dxf {
            return vec![(format!("{n}.dxf"), dxf(&l, self.off, false))];
        }
        let gaya = if x == Bentuk::StrTeks && self.s.ssi_ikut { n.as_str() } else { "styles" };
        let kepala = format!("{n},{},,SSI_STYLES:{gaya}.ssi\r\n0,           0.000,           0.000,           0.000,           0.000,           0.000,           0.000\r\n", waktu::surpac(ms));
        if x == Bentuk::StrBiner {
            let mut o: Vec<u8> = kepala.chars().map(|c| c as u32 as u8).collect();
            o.extend([0; 4]);
            for s in &l {
                for p in titik_str(s, self.off) {
                    o.push(0);
                    o.extend((s.no as i32).to_be_bytes());
                    p.iter().for_each(|v| o.extend(v.to_be_bytes()));
                }
                o.extend([0; 29]);
            }
            o.extend([0; 29]);
            o.extend(b"END\0");
            return vec![(format!("{n}.str"), o)];
        }
        let ke: std::collections::HashMap<String, String> = if self.s.keterangan_str { self.hitung(b).into_iter().filter(|q| !self.l[q.i].id.is_empty()).map(|q| (self.l[q.i].id.clone(), q.tujuan)).collect() } else { Default::default() };
        let mut t = kepala;
        for s in &l {
            let tujuan = ke.get(&s.id).filter(|t| !t.is_empty()).or(s.induk.as_ref().and_then(|p| ke.get(p))).map_or("", String::as_str);
            for p in titik_str(s, self.off) {
                t += &format!("{}, {}, {}, {}", s.no, f3(p[0]), f3(p[1]), f3(p[2]));
                if self.s.keterangan_str {
                    t += &format!(", {}, {}", s.ket.replace(',', " "), tujuan.replace(',', " "));
                }
                t += "\r\n";
            }
            t += "0, 0.000, 0.000, 0.000,\r\n";
        }
        t += "0, 0.000, 0.000, 0.000, END\r\n";
        let mut o = vec![(format!("{n}.str"), t.into_bytes())];
        o.extend(ssi(self.s, &l, &n));
        o
    }
    /// `dgExport`: semua string yang tampil
    pub fn string(&self, x: Bentuk, ms: i64) -> Vec<Hasil> {
        let l: Vec<&Garis> = self.l.iter().filter(|s| s.tampil).collect();
        if l.is_empty() {
            return vec![];
        }
        let n = format!("String_{}", aman(self.zona));
        if x == Bentuk::Dxf {
            return vec![(format!("{n}.dxf"), dxf(&l, self.off, false))];
        }
        let mut t = format!("{n},{},,SSI_STYLES:{}.ssi\r\n0, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000\r\n", waktu::surpac(ms), if self.s.ssi_ikut { &n } else { "styles" });
        for s in &l {
            for p in titik_str(s, self.off) {
                t += &format!("{}, {}, {}, {}", s.no, f3(p[0]), f3(p[1]), f3(p[2]));
                if !s.ket.is_empty() {
                    t += &format!(", {}", s.ket.replace(',', " "));
                }
                t += "\r\n";
            }
            t += "0, 0.000, 0.000, 0.000,\r\n";
        }
        t += "0, 0.000, 0.000, 0.000, END\r\n";
        let mut o = vec![(format!("{n}.str"), t.into_bytes())];
        o.extend(ssi(self.s, &l, &n));
        o
    }

    /// `flGroups`: flitch yang punya dig block, dari atas ke bawah, beserta nomor stringnya
    pub fn flitch(&self) -> Vec<([f64; 2], Vec<usize>)> {
        daftar_flitch(self.l)
    }
    /// `flCalc`
    pub fn hitung_flitch(&self, b: [f64; 2]) -> Vec<Butir> {
        self.hitung([b[0], b[0] - js::r_fixed(b[0] - b[1], 3)])
    }
    fn elemen(&self) -> Vec<String> {
        crate::elemen::daftar(self.m, &self.u.sg_kol, self.u.utama(self.m), &self.u.centang(self.m))
    }
    /// `lyCsv`: ringkasan dig block tercentang di flitch `b`
    pub fn ringkasan_csv(&self, b: [f64; 2]) -> Hasil {
        let (el, su) = (self.elemen(), self.u.satuan());
        let metal: Vec<&String> = el.iter().filter(|a| !el_met_u(a, &su).is_empty()).collect();
        let mut k: Vec<String> = ["Nama", "Material", "Tujuan", "RL_atas", "RL_bawah", "Luas_m2", "Volume_m3", "Ton"].map(String::from).into();
        k.extend(el.iter().map(|a| kolom(a, &el_unit(a, &su))));
        k.extend(metal.iter().map(|a| format!("Metal_{a}_{}", el_met_u(a, &su))));
        let mut t = k.join(",") + "\r\n";
        let it = self.hitung(b);
        for o in digblock::dicetak(self.s, self.l, &it) {
            let q = o.ton.clone().unwrap_or_default();
            let mut v = vec![o.nama.clone(), self.l[o.i].ket.clone(), o.tujuan.clone(), angka(b[0]), angka(b[1]), to_fixed(o.luas, 2), to_fixed(q.vol, 2), to_fixed(q.ton, 2)];
            v.extend(el.iter().map(|a| hingga(q.kadar_el(a), 4)));
            v.extend(metal.iter().map(|a| hingga(el_met(a, q.kadar_el(a), q.berat_el(a), &su), 3)));
            t += &(v.iter().map(|v| bila_perlu(v)).collect::<Vec<_>>().join(",") + "\r\n");
        }
        (format!("Ringkasan_DigBlock_{}.csv", aman(self.zona)), t.into_bytes())
    }
    /// `flCsvAll`: satu baris per dig block di semua flitch
    pub fn rekap_csv(&self) -> Hasil {
        let (el, su, utama) = (self.elemen(), self.u.satuan(), self.u.utama(self.m));
        let metal: Vec<&String> = el.iter().filter(|a| !el_met_u(a, &su).is_empty()).collect();
        let mut k: Vec<String> = ["RL_atas", "RL_bawah", "Nama", "Material", "Tujuan", "Luas_m2", "Ton"].map(String::from).into();
        k.extend(el.iter().map(|a| kolom(a, &el_unit(a, &su))));
        k.extend(metal.iter().map(|a| format!("Metal_{a}")));
        k.extend(["Centroid_X", "Centroid_Y", "Flag"].map(String::from));
        let mut r = vec![k.join(",")];
        let l: Vec<([f64; 2], Vec<Butir>)> = self.flitch().into_iter().map(|(b, _)| (b, self.hitung_flitch(b))).collect();
        for (b, it) in sekali(self.l, &l) {
            for o in it {
                let s = &self.l[o.i];
                let q = o.ton.clone().unwrap_or_default();
                let kadar = |a: &str| Some(q.kadar_el(a)).filter(|v| v.is_finite()).unwrap_or(if a == utama { q.kadar } else { f64::NAN });
                let mut v = vec![angka(b[0]), angka(b[1]), kutip(&o.nama), bila_perlu(&s.ket), bila_perlu(&o.tujuan), to_fixed(o.luas, 2), to_fixed(q.ton, 2)];
                v.extend(el.iter().map(|a| hingga(kadar(a), 4)));
                v.extend(metal.iter().map(|a| hingga(el_met(a, kadar(a), q.berat_el(a), &su), 3)));
                let c = pusat(&s.cincin(self.off)).unwrap_or([f64::NAN; 2]);
                v.extend([hingga(c[0], 2), hingga(c[1], 2), kutip(&q.flag.join("; "))]);
                r.push(v.join(","));
            }
        }
        ("GCEx_RekapDigBlock_SemuaFlitch.csv".into(), format!("\u{feff}{}", r.join("\r\n")).into_bytes())
    }
    /// `lyAuditCsv`: rincian tiap blok di dig block tercentang, cara presisi dan cara Surpac berdampingan
    pub fn audit_csv(&self, b: [f64; 2]) -> Option<Hasil> {
        let (m, u, s) = (self.m, self.u, self.s);
        let semua = self.hitung(b);
        let it = digblock::dicetak(s, self.l, &semua);
        if it.is_empty() {
            return None;
        }
        let h = Hitung::baru(m, u, s, self.zix, b);
        let fh = b[0] - b[1];
        let koma = |v: f64, d: usize| if v.is_finite() { to_fixed(v, d).replace('.', ",") } else { String::new() };
        let teks = |t: &str| if t.contains(';') { format!("\"{t}\"") } else { t.to_string() };
        let (g, sga) = (m.num.get(&h.utama), m.num.get(&u.sg_kol));
        let sg = u.sg_blok(m);
        let r: Vec<Cincin> = it.iter().map(|o| Cincin::baru(self.l[o.i].cincin(self.off))).collect();
        let kolom_sg = if u.sg_kol.is_empty() { "SG" } else { &u.sg_kol };
        let mut o = vec![format!("Poligon;Nama;X;Y;Z;DX;DY;DZ;{};{kolom_sg} (asli);Luas terpotong m2;Tebal di flitch m;Vol presisi m3;SG dipakai;Ton presisi;Metal presisi g;Titik tengah masuk (Surpac);Vol Surpac m3;Ton Surpac;Metal Surpac g;Catatan", h.utama)];
        let mut jumlah = vec![];
        let blok = calon(m, self.zix, b);
        for (k, q) in it.iter().enumerate() {
            let (p, ex) = (&r[k], lubang(&r, k));
            let pm = p.di_model(m);
            let xm: Vec<Cincin> = ex.iter().map(|q| q.di_model(m)).collect();
            let xm: Vec<&Cincin> = xm.iter().collect();
            // vp tp mp vs ts ms luas
            let (mut j, mut n0) = ([0.0f64; 7], 0);
            for i in blok.iter().map(|i| *i as usize) {
                let (hx, hy, x, y, z) = (m.sx[i] as f64 / 2.0, m.sy[i] as f64 / 2.0, m.x[i], m.y[i], m.z[i]);
                let [mx, my] = m.pusat(i);
                if mx + hx < pm.b[0] || mx - hx > pm.b[1] || my + hy < pm.b[2] || my - hy > pm.b[3] {
                    continue;
                }
                let ov = tebal(m, i, b, s.komposit);
                let ar = if ov > 0.0 { h.luas_potong(i, &pm, &xm) } else { 0.0 };
                let masuk = z > b[1] + 1e-9 && z <= b[0] + 1e-9 && (di_garis(&p.p, x, y) || dalam(&p.p, x, y)) && !ex.iter().any(|q| dalam(&q.p, x, y) && !di_garis(&q.p, x, y));
                if ar == 0.0 && !masuk {
                    continue;
                }
                let raw = sga.map_or(f64::NAN, |a| a[i] as f64);
                let gb = g.map_or(f64::NAN, |g| g[i] as f64);
                let (vp, vs) = (ar * ov, if masuk { m.sx[i] as f64 * m.sy[i] as f64 * m.sz[i] as f64 } else { 0.0 });
                let (tp, ts) = (vp * sg(i), vs * sg(i));
                for (j, v) in j.iter_mut().zip([vp, tp, if gb.is_finite() { tp * gb } else { 0.0 }, vs, ts, if gb.is_finite() { ts * gb } else { 0.0 }, ar * ov / fh]) {
                    *j += v;
                }
                let nol = sga.is_some() && !(raw.is_finite() && raw > 0.0);
                n0 += nol as usize;
                let mut v = vec![(k + 1).to_string(), teks(&q.nama), koma(x, 3), koma(y, 3), koma(z, 3)];
                v.extend([m.sx[i] as f64, m.sy[i] as f64, m.sz[i] as f64, gb, raw, ar, ov, vp, sg(i), tp, tp * gb].map(|v| koma(v, 4)));
                v.push(if masuk { "Ya" } else { "Tidak" }.into());
                v.extend([vs, ts, ts * gb].map(|v| koma(v, 4)));
                v.push(if nol { "SG<=0" } else { "" }.into());
                o.push(v.join(";"));
            }
            jumlah.push((j, n0));
        }
        let (wsg, wg) = (s.waste_sg.unwrap_or(u.sg), s.waste_kadar);
        o.push(String::new());
        o.push("RINGKASAN;Nama;Vol presisi m3;Ton presisi;Kadar presisi;Waste pengisi m2;Vol waste pengisi m3;Ton waste pengisi;Vol presisi + waste m3;Ton presisi + waste;Vol Surpac m3;Ton Surpac;Kadar Surpac;Blok SG<=0;Metode aktif".into());
        for (k, (j, n0)) in jumlah.iter().enumerate() {
            let wa = if s.waste { (r[k].a - j[6]).max(0.0) } else { 0.0 };
            let (wv, wt) = (wa * fh, wa * fh * wsg);
            let bagi = |a: f64, b: f64| if b != 0.0 { a / b } else { f64::NAN };
            let v = [(j[0], 2), (j[1], 2), (bagi(j[2], j[1]), 4), (wa, 2), (wv, 2), (wt, 2), (j[0] + wv, 2), (j[1] + wt, 2), (j[3], 2), (j[4], 2), (bagi(j[5], j[4]), 4)].map(|(v, d)| koma(v, d));
            o.push(format!("{};{};{};{n0};{}", k + 1, it[k].nama, v.join(";"), if s.surpac { "Seperti Surpac" } else { "Presisi GC-Ex" }));
        }
        let waste = if s.waste { format!("MENYALA; SG {}, kadar {}", koma(wsg, 3), koma(wg, 4)) } else { "MATI (tidak dihitung)".into() };
        o.extend([String::new(), format!("Waste pengisi = area poligon tanpa blok BM x tebal flitch x SG waste;{waste}")]);
        o.push("Metode Seperti Surpac TIDAK memuat waste pengisi: kolom Ton Surpac hanya blok yang titik tengahnya masuk.;Kolom \"Ton presisi + waste\" itulah yang cocok dengan tonase di panel Dig block saat metode Presisi GC-Ex dipakai.".into());
        let sg = if u.sg_kol.is_empty() {
            format!("tetap {}", angka(u.sg))
        } else {
            format!("kolom {}; blok <=0 = {}{}", u.sg_kol, angka(u.sg_kosong(m)), if u.sg_cara() == "rep" { " (SG pengganti, cara GC-Ex)" } else { " (seperti Surpac)" })
        };
        o.extend([String::new(), format!("Flitch RL {} - {};Kadar {};SG {sg};Sayatan BM {}", fmt(b[0]), fmt(b[1]), h.utama, if s.komposit { "komposit tebal flitch" } else { "bidang tengah" })]);
        Some((format!("Audit_Blok_{}_{}-{}.csv", aman(self.zona), rl_nama(b[0]), rl_nama(b[1])), format!("\u{feff}{}\r\n", o.join("\r\n")).into_bytes()))
    }

    /// `qcRun`: pemeriksaan dig block; `b` = satu flitch, `None` = semua
    pub fn periksa(&self, b: Option<[f64; 2]>) -> Periksa {
        let mut r = Periksa { b, ..Default::default() };
        let mut nama = indexmap::IndexMap::<String, usize>::new();
        for (f, _) in self.flitch().into_iter().filter(|f| b.is_none_or(|b| crate::strdb::sama(f.0, b))) {
            r.flitch += 1;
            for o in self.hitung_flitch(f) {
                r.dig += 1;
                let (s, q) = (&self.l[o.i], o.ton.clone().unwrap_or_default());
                let mut t = |cegah: bool, apa: String, saran: &'static str| r.temuan.push(Temuan { cegah, flitch: format!("RL {}–{}", id(f[0], 1), id(f[1], 1)), nama: o.nama.clone(), apa, saran });
                if o.tujuan.trim().is_empty() {
                    t(true, "tanpa tujuan material".into(), "isi Tujuan pada dig block, atau lengkapi aturan tujuan di Preset");
                }
                if !(q.ton > 0.0) {
                    t(true, "tonase nol".into(), "poligon tidak memuat blok model: periksa posisi / flitch / filter atribut");
                } else if !q.kadar.is_finite() {
                    t(false, "kadar kosong".into(), "blok di dalamnya berkadar −99 atau atribut kadar belum dipilih");
                }
                let p: Vec<P2> = s.titik.iter().map(|q| [q[0], q[1]]).collect();
                if self.s.lebar > 0.0 {
                    let w = lebar_min(&p);
                    if w < self.s.lebar {
                        t(true, format!("lebar minimum {} m < batas {} m", id(w, 2), id(self.s.lebar, 2)), "tidak praktis digali: gabungkan dengan blok sebelah, atau lebarkan");
                    }
                }
                if self.s.luas_min > 0.0 && o.luas < self.s.luas_min {
                    t(false, format!("luas {} m² < ambang {} m²", id(o.luas, 1), id(self.s.luas_min, 1)), "blok sangat kecil; pertimbangkan digabung");
                }
                let n = potong_sendiri(&p);
                if n > 0 {
                    t(true, format!("garis saling memotong ({n} tempat)"), "perbaiki bentuknya: luas dan tonase tidak bisa dipercaya");
                }
                let k = o.nama.trim().to_uppercase();
                if !k.is_empty() {
                    *nama.entry(k).or_default() += 1;
                }
            }
        }
        for (k, n) in nama.into_iter().filter(|x| x.1 > 1) {
            r.temuan.push(Temuan { cegah: false, flitch: "-".into(), nama: k, apa: format!("nama dipakai {n} kali"), saran: "beri nama berbeda supaya tidak tertukar di dispatch & register" });
        }
        r
    }
}
/// Isi CSV selalu berkutip
fn kutip(v: &str) -> String {
    format!("\"{}\"", v.replace('"', "\"\""))
}
fn bila_perlu(v: &str) -> String {
    if v.contains(['"', ',', '\r', '\n']) { kutip(v) } else { v.into() }
}
/// Tiap string sekali saja. String tertutup tanpa tanda flitch juga masuk hitungan flitch lain yang memuat Z-nya; yang dipakai
/// hitungan di flitch miliknya sendiri (posisi dan tebal bidangnya), dan bila di sana tidak ada bloknya, di flitch teratas yang berisi.
pub fn sekali<'a>(garis: &[Garis], semua: &'a [([f64; 2], Vec<Butir>)]) -> Vec<([f64; 2], Vec<&'a Butir>)> {
    let d = daftar_flitch(garis);
    let mut pakai = std::collections::HashMap::<usize, (u8, usize)>::new();
    for (k, (b, l)) in semua.iter().enumerate() {
        let punya = d.iter().find(|x| x.0 == *b).map_or(&[][..], |x| &x.1);
        for o in l {
            let n = 2 * u8::from(o.ton.as_ref().is_some_and(|t| t.ton > 0.0)) + u8::from(punya.contains(&o.i));
            let p = pakai.entry(o.i).or_insert((n, k));
            if n > p.0 {
                *p = (n, k);
            }
        }
    }
    semua.iter().enumerate().map(|(k, (b, l))| (*b, l.iter().filter(|o| pakai[&o.i].1 == k).collect())).collect()
}
pub fn daftar_flitch(l: &[Garis]) -> Vec<([f64; 2], Vec<usize>)> {
    let mut o = indexmap::IndexMap::<String, ([f64; 2], Vec<usize>)>::new();
    for (i, q) in l.iter().enumerate().filter(|(_, q)| q.induk.is_none()) {
        let b = match q.db {
            Some(b) => b,
            None => {
                let Some(pos) = q.bidang["pos"].as_f64().filter(|_| q.tutup && q.bidang["m"] == "H") else { continue };
                let t = q.bidang["thick"].as_f64().unwrap_or(0.0);
                [pos + t / 2.0, pos - t / 2.0]
            }
        };
        o.entry(format!("{}|{}", f3(b[0]), f3(b[1]))).or_insert((b, vec![])).1.push(i);
    }
    let mut o: Vec<_> = o.into_values().collect();
    o.sort_by(|a, b| b.0[0].total_cmp(&a.0[0]));
    o
}
fn kolom(a: &str, u: &str) -> String {
    if u.is_empty() { a.into() } else { format!("{a}_{}", u.replacen('/', "p", 1).replacen('%', "pct", 1)) }
}
fn hingga(v: f64, d: usize) -> String {
    if v.is_finite() { to_fixed(v, d) } else { String::new() }
}
/// Angka gaya Indonesia: 1.234,50
pub fn id(v: f64, d: usize) -> String {
    if !v.is_finite() {
        return "-".into();
    }
    let t = to_fixed(v.abs(), d);
    let (a, b) = t.split_once('.').unwrap_or((&t, ""));
    let nol = t.bytes().all(|c| c == b'0' || c == b'.');
    format!("{}{}{}{b}", if v < 0.0 && !nol { "-" } else { "" }, js::ribuan(a.parse().unwrap_or(0)), if d > 0 { "," } else { "" })
}

#[derive(Debug, Clone, PartialEq)]
pub struct Temuan {
    /// jangan diterbitkan sebelum dibereskan; `false` = perlu dilihat
    pub cegah: bool,
    pub flitch: String,
    pub nama: String,
    pub apa: String,
    pub saran: &'static str,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Periksa {
    pub b: Option<[f64; 2]>,
    pub temuan: Vec<Temuan>,
    pub dig: usize,
    pub flitch: usize,
}
impl Periksa {
    pub fn csv(&self, s: &Setelan, ms: i64) -> Hasil {
        let q = |v: &str| if v.contains(['"', ',', '\n']) { format!("\"{}\"", v.replace('"', "\"\"")) } else { v.to_string() };
        let mut l = vec![format!("Pemeriksaan dig block,{}", q(&waktu::tampil(ms))), format!("Dig block diperiksa,{}", self.dig), format!("Lebar minimum alat (m),{}", angka(s.lebar)), String::new(), "Tingkat,Flitch,Dig block,Temuan,Saran".into()];
        l.extend(self.temuan.iter().map(|t| [if t.cegah { "CEGAH" } else { "PERIKSA" }, &t.flitch, &t.nama, &t.apa, t.saran].map(q).join(",")));
        ("GCEx_PemeriksaanDigBlock.csv".into(), format!("\u{feff}{}", l.join("\r\n")).into_bytes())
    }
}
