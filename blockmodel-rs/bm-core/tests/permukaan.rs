//! Sub-blok di batas permukaan (docs/BATAS_PERMUKAAN_SUBBLOK.md): S1–S5 pada berkas uji emas, dan model acak lawan hitungan kasar per sub-blok.
use bm_core::berkas::Ruas;
use bm_core::mdl::{OpsiMdl, Sentuh, baca_kepala, baca_mdl, sentuh};
use bm_core::mesh::{Mesh, baca};
use bm_core::model::Model;
use bm_core::permukaan::Grid;
use bm_core::pilih::Atur as AturBlok;
use bm_core::reporting::{Atur, Batas, Calon, Grup, Hasil, Kelompok, Sumber, hitung, poligon_tersedia, total};
use bm_core::ringkas;
use bm_core::rujukan::{Muka, Rujukan, Tali};
use serde_json::{Value, json};

const EMAS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../uji_emas/permukaan/");
fn isi(n: &str) -> Vec<u8> {
    std::fs::read(format!("{EMAS}{n}")).unwrap()
}
fn mdl(n: &str) -> Model {
    let mut f = std::fs::File::open(format!("{EMAS}{n}")).unwrap();
    let k = baca_kepala(&mut f, n).unwrap();
    baca_mdl(&mut f, &k, &OpsiMdl::default(), &mut |_, _, _| true).unwrap()
}
/// tiap segitiga sebagai garis tertutup, seperti DTM di Data Spasial
fn dtm(n: &str) -> Vec<Vec<[f64; 3]>> {
    let (m, _) = baca(&[(format!("{n}.dtm"), isi(&format!("{n}.dtm"))), (format!("{n}.str"), isi(&format!("{n}.str")))], true).unwrap();
    m[0].t.iter().map(|t| [t[0], t[1], t[2], t[0]].map(|i| m[0].v[i as usize]).to_vec()).collect()
}
fn kosong() -> Sumber {
    Sumber { topo: Default::default(), pit: Default::default(), ruj: Default::default(), off: [0.0; 2], poligon: vec![], memo: Default::default() }
}
fn lapor(m: &Model, s: &Sumber, batas: Batas, cut: &str, bench: bool, kolom: usize) -> Hasil {
    let u = AturBlok::bawaan(m);
    assert_eq!(u.sg_kol, "sg");
    let mut o = Atur::bawaan(m, &u, None, true);
    (o.kadar, o.atribut, o.cutoff, o.batas) = ("au".into(), vec!["au".into()], cut.into(), batas);
    (o.grup, o.tinggi, o.acuan) = (if bench { Kelompok::Bench } else { Kelompok::Tanpa }, 5.0, 0.0);
    (o.proporsi, o.kolom) = (kolom > 0, kolom);
    hitung(m, &u, &o, s, None).unwrap()
}
#[test]
fn emas_s1_sampai_s5() {
    let j: Value = serde_json::from_slice(&isi("jawaban_permukaan.json")).unwrap();
    let s = Sumber { topo: dtm("uji_c_topo").into(), pit: dtm("uji_c_pit").into(), ..kosong() };
    let cari = |awal: &str| j.as_object().unwrap().iter().find(|x| x.0.starts_with(awal)).unwrap().1;
    let dekat = |a: f64, b: f64, tol: f64| (a - b).abs() <= tol * b.abs().max(1.0);
    let sama = |kasus: &str, cara: &str, h: Hasil, tol: f64| {
        let k = cari(kasus).as_object().unwrap().iter().find(|x| x.0.starts_with(cara)).unwrap().1;
        let t = total(&h.baris[0]);
        let [v, w, a] = ["volume", "ton", "au"].map(|n| k[n].as_f64().unwrap());
        assert!(dekat(t.vol, v, tol) && dekat(t.ton, w, tol) && dekat(t.s[0][0] / t.s[0][1], a, tol), "{kasus}: {} m3 {} t, harap {v} m3 {w} t", t.vol, t.ton);
        assert!(tol > 1e-6 || t.n as u64 == k["blok"].as_u64().unwrap(), "{kasus}: {} blok", t.n);
    };
    let m = mdl("uji_c.mdl");
    sama("S1", "M1", lapor(&m, &s, Batas::Topo, "0", false, 0), 1e-6);
    sama("S2", "M1", lapor(&m, &s, Batas::Pit, "0", false, 0), 1e-6);
    sama("S3", "M1", lapor(&m, &s, Batas::Pit, "1", false, 0), 1e-6);
    for n in [4, 8] {
        sama("S2", "M4", lapor(&m, &s, Batas::Pit, "0", false, n), 0.01);
    }
    let h = lapor(&m, &s, Batas::Pit, "0", true, 0);
    let s5 = cari("S5").as_object().unwrap();
    assert_eq!(h.baris[0].len(), s5.len());
    for (k, v) in s5 {
        let rl: i64 = k[3..].split('-').next().unwrap().parse().unwrap();
        let g = &h.baris[0][&Grup::Bench(rl / 5)];
        assert!((g.vol - v[0].as_f64().unwrap()).abs() < 1e-6 && dekat(g.ton, v[1].as_f64().unwrap(), 1e-6), "S5 {k}");
    }
    // hanya blok induk yang termuat; ukuran minimumnya dari kepala berkas
    sama("S4", "M1", lapor(&mdl("uji_c_barat.mdl"), &s, Batas::Pit, "0", false, 0), 1e-6);
}

// ---------- model acak ----------
const O: [f64; 3] = [300000.0, 9100000.0, 200.0];
struct Acak(u64);
impl Acak {
    fn n(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (self.0 >> 33) as usize % n
    }
}
fn model(b: &[([f64; 3], [f64; 3])]) -> Model {
    let mut m = Model { nama: "acak".into(), n: b.len(), ..Default::default() };
    for (i, (c, s)) in b.iter().enumerate() {
        (m.x.push(c[0]), m.y.push(c[1]), m.z.push(c[2]));
        (m.sx.push(s[0] as f32), m.sy.push(s[1] as f32), m.sz.push(s[2] as f32));
        m.num.entry("au".into()).or_default().push(1.0 + (i % 3) as f32);
        m.num.entry("sg".into()).or_default().push(2.5);
    }
    m.hitung_batas();
    m
}
/// z = a + b (x - Ox) + c (y - Oy); desimal ke-7 ganjil supaya tidak ada pusat sub-blok tepat di permukaan
type Bidang = [f64; 3];
const ATAS: Bidang = [219.1371234, 0.131, -0.057];
const BAWAH: Bidang = [205.0711234, -0.043, 0.119];
const CURAM: Bidang = [201.6131234, 0.8137, 0.0971];
fn sumber(l: &[Bidang], p: Option<[f64; 4]>) -> Sumber {
    let mut ruj = Rujukan::default();
    for (i, b) in l.iter().enumerate() {
        let v = [[-400.0, -400.0], [400.0, -400.0], [400.0, 400.0], [-400.0, 400.0]].map(|q| [O[0] + q[0], O[1] + q[1], b[0] + b[1] * q[0] + b[2] * q[1]]);
        ruj.muka.push(Muka::baru(Mesh { nama: format!("dtm{i}"), v: v.to_vec(), t: vec![[0, 1, 2], [0, 2, 3]], buang: 0 }, true, i));
    }
    if let Some(p) = p {
        let g = [[p[0], p[2]], [p[1], p[2]], [p[1], p[3]], [p[0], p[3]], [p[0], p[2]]].map(|q| [q[0], q[1], 0.0]).to_vec();
        ruj.tali.push(Tali::baru("area", vec![Ruas { sn: Some(1.0), p: g }], 0));
    }
    let poligon = poligon_tersedia(&ruj, &[], vec![], [0.0; 2]);
    Sumber { ruj: ruj.into(), poligon, ..kosong() }
}
struct Kasus {
    /// (bidang, di atasnya)
    dtm: Vec<(Bidang, bool)>,
    poli: Option<[f64; 4]>,
    z: [Option<f64>; 2],
    bench: Option<f64>,
}
fn adu(ket: &str, b: &[([f64; 3], [f64; 3])], d: [f64; 3], k: Kasus) {
    let m = model(b);
    let mut u = AturBlok::bawaan(&m);
    u.sg_kol = "sg".into();
    u.setel_sub_cara("isi");
    u.setel_sub_isian(d);
    let s = sumber(&k.dtm.iter().map(|x| x.0).collect::<Vec<_>>(), k.poli);
    let mut o = Atur::bawaan(&m, &u, None, false);
    (o.kadar, o.atribut, o.cutoff, o.batas) = ("au".into(), vec!["au".into()], "0".into(), Batas::Tidak);
    (o.grup, o.tinggi, o.acuan) = (if k.bench.is_some() { Kelompok::Bench } else { Kelompok::Tanpa }, k.bench.unwrap_or(5.0), 0.0);
    o.dtm = k.dtm.iter().enumerate().map(|(i, x)| (i, x.1)).collect();
    [o.z0, o.z1] = k.z.map(|z| z.map_or(String::new(), |z| z.to_string()));
    o.poligon = s.poligon.first().map_or(String::new(), |p| p.id.clone());
    let h = hitung(&m, &u, &o, &s, None).unwrap();
    // hitungan kasar: tiap sub-blok satu per satu
    let (mut per, mut nb) = (std::collections::BTreeMap::<i64, f64>::new(), 0);
    for (c, s) in b {
        let n: [usize; 3] = std::array::from_fn(|q| (s[q] / d[q]).round().max(1.0) as usize);
        let p = |q: usize, j: usize| c[q] - s[q] / 2.0 + (j as f64 + 0.5) * s[q] / n[q] as f64;
        let mut ada = false;
        for j in 0..n[0] * n[1] * n[2] {
            let (x, y, z) = (p(0, j / n[2] / n[1]), p(1, j / n[2] % n[1]), p(2, j % n[2]));
            let lolos = k.dtm.iter().all(|(b, atas)| (z > b[0] + b[1] * (x - O[0]) + b[2] * (y - O[1])) == *atas)
                && k.poli.is_none_or(|p| x > p[0] && x < p[1] && y > p[2] && y < p[3])
                && k.z[0].is_none_or(|a| z >= a)
                && k.z[1].is_none_or(|a| z <= a);
            if lolos {
                ada = true;
                *per.entry(k.bench.map_or(0, |t| (z / t + 1e-9).floor() as i64)).or_default() += s[0] * s[1] * s[2] / (n[0] * n[1] * n[2]) as f64;
            }
        }
        nb += ada as usize;
    }
    let sama = |a: f64, b: f64| (a - b).abs() <= 1e-9 * b.abs().max(1.0);
    let t = total(&h.baris[0]);
    assert!(sama(t.vol, per.values().sum()) && t.n as usize == nb && h.n[0] == nb, "{ket}: {} m3 {} blok, kasar {} m3 {nb} blok", t.vol, t.n, per.values().sum::<f64>());
    if k.bench.is_some() {
        assert_eq!(h.baris[0].len(), per.len(), "{ket}");
        per.iter().for_each(|(k, v)| assert!(sama(h.baris[0][&Grup::Bench(*k)].vol, *v), "{ket} bench {k}"));
    }
}
#[test]
fn sama_dengan_hitungan_kasar() {
    let [a, b, c] = O;
    // 4b: sub-blok 0,25 m di permukaan miring 39 derajat
    let mut l: Vec<_> = (0..12).map(|k| ([a + 4.0 * (k / 4) as f64 + 2.0, b + 4.0 * (k / 2 % 2) as f64 + 2.0, c + 2.0 + 4.0 * (k % 2) as f64], [4.0; 3])).collect();
    l.push(([a + 20.125, b + 0.125, c + 0.125], [0.25; 3]));
    adu("4b", &l, [0.25; 3], Kasus { dtm: vec![(CURAM, false)], poli: None, z: [None; 2], bench: None });
    // 4d: 442.368 sub-blok dalam satu blok
    let l = [([a, b, c + 12.0], [48.0, 48.0, 24.0]), ([a + 48.0, b, c + 12.0], [48.0, 48.0, 24.0])];
    adu("4d", &l, [0.5; 3], Kasus { dtm: vec![(ATAS, false), (BAWAH, true)], poli: None, z: [None; 2], bench: Some(5.0) });
    for sd in 0..12 {
        let mut r = Acak(sd * 7919 + 1);
        let mut l = vec![];
        for k in 0..144 {
            let g = [a - 24.0 + 8.0 * (k % 6) as f64, b - 24.0 + 8.0 * (k / 6 % 6) as f64, c + 4.0 * (k / 36) as f64];
            let n = [0, 1, 1, 2, 4, 8][r.n(6)];
            if n > 0 {
                let s = [8.0 / n as f64, 8.0 / n as f64, 4.0 / n as f64];
                let j = [r.n(n), r.n(n), r.n(n)];
                l.push((std::array::from_fn(|q| g[q] + (j[q] as f64 + 0.5) * s[q]), s));
            }
        }
        let poli = (sd % 3 == 1).then(|| [a - 13.3, a + 9.7, b - 17.1, b + 12.9]);
        let z = [(sd % 4 == 1).then_some(202.3), (sd % 2 == 1).then_some(212.7)];
        let dtm = [vec![(ATAS, false), (BAWAH, true)], vec![(BAWAH, true)], vec![(CURAM, false)], vec![]][sd as usize % 4].clone();
        adu(&format!("acak {sd}"), &l, [1.0, 1.0, 0.5], Kasus { dtm, poli, z, bench: (sd % 3 != 0).then_some(3.0) });
    }
}
#[test]
fn ukuran_minimum() {
    let mut m = mdl("uji_c_barat.mdl");
    let mut u = AturBlok::bawaan(&m);
    let c = Calon::dari(&m);
    let (h, b) = (c.kepala.unwrap(), c.berkas.unwrap());
    assert!(h[0] < b[0] && b == c.muat);
    let p = c.pilih(&u);
    assert_eq!((p.s, p.asal), (h, "header .mdl"));
    assert!(p.awas.contains("PERHATIAN"));
    u.setel_sub_cara("berkas");
    assert_eq!((c.pilih(&u).s, c.pilih(&u).awas.as_str()), (b, ""));
    u.setel_sub_cara("isi");
    u.setel_sub_isian([2.5, 2.5, 1.25]);
    assert_eq!((c.pilih(&u).s, c.pilih(&u).teks(3)), ([2.5, 2.5, 1.25], "3 blok induk dipecah ke sub-blok minimum 2,5×2,5×1,25 m (isian pemakai)".into()));
    u = AturBlok::dari_json(&u.ke_json(), &m);
    assert_eq!(c.pilih(&u).s, [2.5, 2.5, 1.25], "tersimpan bersama project");
    u.setel_sub_cara("");
    // kepala tanpa L: tingkat terdalam berkas; tanpa keduanya: blok termuat + peringatan
    m.mdl["hraw"] = json!([]);
    assert_eq!(Calon::dari(&m).pilih(&u).asal, "blok terkecil di berkas .mdl");
    m.mdl.as_object_mut().unwrap().remove("fL");
    let p = Calon::dari(&m).pilih(&u);
    assert!(p.asal == "blok terkecil yang termuat" && p.awas.contains("PERHATIAN"));
    // terlalu kecil: pesan, bukan menggantung
    u.setel_sub_cara("isi");
    u.setel_sub_isian([0.001; 3]);
    let mut o = Atur::bawaan(&m, &u, None, true);
    (o.kadar, o.batas) = ("au".into(), Batas::Topo);
    let s = Sumber { topo: dtm("uji_c_topo").into(), ..kosong() };
    assert!(hitung(&m, &u, &o, &s, None).unwrap_err().contains("terlalu kecil"));
}
#[test]
fn blok_induk_di_tepi_area() {
    let g = |nx: usize, z: f32| Grid { x0: 0.0, y0: 0.0, c: 1.0, nx, ny: 48, v: vec![z; nx * 48] };
    // pit selebar 6 m di tepi blok induk 48 m: pusat blok (24) di luar pit
    let pit = g(6, 100.0);
    let c = |x: f64, s: f64, d| sentuh(Some(&pit), None, [x, 24.0], [s, s], [90.0, 114.0], d);
    assert_eq!(c(24.0, 48.0, Some([6.0, 6.0])), Sentuh::Ikut);
    assert_eq!(c(24.0, 48.0, None), Sentuh::Ikut);
    assert_eq!(c(7.0, 6.0, Some([6.0, 6.0])), Sentuh::LuarPit, "blok berukuran minimum menurut pusatnya");
    assert_eq!(c(3.0, 6.0, Some([6.0, 6.0])), Sentuh::Ikut);
    let mut topo = g(48, 80.0);
    assert_eq!(sentuh(None, Some(&topo), [24.0; 2], [48.0; 2], [90.0, 114.0], Some([6.0; 2])), Sentuh::AtasTopo);
    topo.v[0..6 * 48].fill(95.0);
    assert_eq!(sentuh(None, Some(&topo), [24.0; 2], [48.0; 2], [90.0, 114.0], Some([6.0; 2])), Sentuh::Ikut);
    assert_eq!(sentuh(None, Some(&topo), [80.0, 24.0], [6.0; 2], [90.0, 114.0], Some([6.0; 2])), Sentuh::LuarTopo);
}
/// Ringkasan per RL memakai ukuran minimum yang sama; jumlahnya = Reporting BM tanpa cut-off.
#[test]
fn ringkasan_ikut_ukuran_yang_sama() {
    let m = mdl("uji_c_barat.mdl");
    let u = AturBlok::bawaan(&m);
    let o = ringkas::Atur { tinggi: 5.0, acuan: 0.0, cut: String::new(), cut_attr: "au".into(), pit: false, topo: false, sembunyi_nol: true };
    let (p, t) = (dtm("uji_c_pit"), dtm("uji_c_topo"));
    let s = Sumber { topo: t.into(), pit: p.into(), ..kosong() };
    let b = ringkas::Batas { pit: s.z(bm_core::reporting::Asal::Pit, false), topo: s.z(bm_core::reporting::Asal::Topo, true), off: [0.0; 2] };
    let r = ringkas::dari_model(&m, &u, &o, &["au".into()], &b).unwrap();
    assert!((r.total.vol - 24750.0).abs() < 1e-6, "{}", r.total.vol);
    assert!(r.sub.contains("header .mdl") && r.csv().1.contains(&r.sub));
    let mut f = std::fs::File::open(format!("{EMAS}uji_c_barat.mdl")).unwrap();
    let k = baca_kepala(&mut f, "uji_c_barat.mdl").unwrap();
    let r2 = ringkas::dari_berkas(&mut f, &k, &m, &u, &o, &["au".into()], &b, &mut |_, _| true).unwrap();
    assert!((r2.total.vol - 24750.0).abs() < 1e-6);
}

/// Kepala berkas memuat (1, tingkat blok pengguna, tingkat sub-blok minimum); keduanya boleh berbeda
#[test]
fn tingkat_minimum_dari_kepala_berkas() {
    let u = |a: i32, b: i32, c: i32| [&b"m\0\0"[..], &a.to_be_bytes(), &b.to_be_bytes(), &c.to_be_bytes()].concat();
    let t = |b, c| bm_core::mdl::tingkat(&u(1, b, c), 1);
    assert_eq!([t(10, 10), t(11, 12)], [Some(10), Some(12)]);
    assert_eq!([t(0, 0), t(12, 11), t(1, 31), t(-1, 5)], [None; 4]);
}
