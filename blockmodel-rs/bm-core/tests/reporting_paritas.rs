//! Reporting BM, metode tonase, pit & progres, ringkasan per RL, dan Topo × Pit lawan HTML (`alat/rekam_reporting.py`).
mod umum;
use bm_core::mdl::{OpsiMdl, baca_kepala, baca_mdl};
use bm_core::mesh::Mesh;
use bm_core::model::Model;
use bm_core::pilih;
use bm_core::reporting::{self as r, Asal, Atur, Banding, Batas, Domain, Kelompok, Progres, Sumber};
use bm_core::ringkas;
use bm_core::rujukan::{Muka, Rujukan, Tali};
use bm_core::berkas::Ruas;
use bm_core::topopit as tp;
use serde_json::{Map, Value};
use std::io::Cursor;
use std::sync::Arc;

fn p3(v: &Value) -> Vec<[f64; 3]> {
    v.as_array().unwrap().iter().map(|q| std::array::from_fn(|k| q.get(k).and_then(Value::as_f64).unwrap_or(230.0))).collect()
}
fn garis(v: &Value, off: [f64; 2]) -> Vec<Vec<[f64; 3]>> {
    v.as_array().unwrap().split(Value::is_null).filter(|s| !s.is_empty()).map(|s| s.iter().map(|q| [q[0].as_f64().unwrap() - off[0], q[1].as_f64().unwrap() - off[1], q[2].as_f64().unwrap()]).collect()).collect()
}
struct Data {
    k: Value,
    m: Model,
    s: Sumber,
    mdl: Vec<u8>,
}
fn data() -> Data {
    let k = umum::json("reporting/lapor_k.json");
    let d = &k["d"];
    let mdl = umum::b64(&d["mdl"]);
    let h = baca_kepala(&mut Cursor::new(&mdl), "fiktif.mdl").unwrap();
    let mut m = baca_mdl(&mut Cursor::new(&mdl), &h, &OpsiMdl::default(), &mut |_, _, _| true).unwrap();
    assert_eq!(m.n as u64, k["n"].as_u64().unwrap());
    m.nama = "fiktif".into();
    let n = m.n;
    let au = m.num.get_mut("au").unwrap();
    for i in 0..n {
        if i % 17 == 0 {
            au[i] = -99.0;
        }
        if i % 23 == 0 {
            au[i] = f32::NAN;
        }
    }
    m.num.insert("sb_frac".into(), (0..n).map(|i| if i % 29 == 0 { f32::NAN } else { ((i * 37) % 11) as f32 / 10.0 }).collect());
    m.num.insert("cu_pct".into(), (0..n).map(|i| if i % 31 == 0 { f32::NAN } else { ((i * 53) % 97) as f32 / 40.0 }).collect());
    let off = [d["off"][0].as_f64().unwrap(), d["off"][1].as_f64().unwrap()];
    let mut ruj = Rujukan::default();
    for (i, q) in d["muka"].as_array().unwrap().iter().enumerate() {
        let t = q[3].as_array().unwrap().iter().map(|t| std::array::from_fn(|k| t[k].as_u64().unwrap() as u32)).collect();
        ruj.muka.push(Muka::baru(Mesh { nama: q[0].as_str().unwrap().into(), v: p3(&q[2]), t, buang: 0 }, q[1] == "surf", i));
    }
    for (i, q) in d["str"].as_array().unwrap().iter().enumerate() {
        let g = q[2].as_array().unwrap().iter().zip(q[1].as_array().unwrap()).map(|(p, n)| Ruas { sn: n.as_f64(), p: p3(p) }).collect();
        ruj.tali.push(Tali::baru(q[0].as_str().unwrap(), g, i));
    }
    let lokal = |v: &Value| p3(v).iter().map(|p| [p[0] - off[0], p[1] - off[1]]).collect::<Vec<_>>();
    let dig: Vec<_> = d["dg"].as_array().unwrap().iter().map(|q| (q[0].as_i64().unwrap(), lokal(&q[1]))).collect();
    let am = d["am"].as_array().unwrap().iter().map(lokal).collect();
    let poligon = r::poligon_tersedia(&ruj, &dig, am, off);
    let s = Sumber { topo: garis(&d["topo"], off).into(), pit: garis(&d["pit"], off).into(), ruj: ruj.into(), off, poligon, memo: Default::default() };
    Data { k, m, s, mdl }
}
fn blok(m: &Model, u: &Value) -> pilih::Atur {
    let mut a = pilih::Atur::bawaan(m);
    if let Some(s) = u["sgCol"].as_str() {
        a.sg_kol = s.into();
    }
    if let Some(s) = u["sg"].as_f64() {
        a.sg = s;
    }
    a
}
fn atur(m: &Model, u: &pilih::Atur, o: &Value) -> Atur {
    let mut a = Atur::bawaan(m, u, None, true);
    let muka = |v: &str| v[3..].parse::<usize>().unwrap();
    for (k, v) in o.as_object().into_iter().flatten() {
        let s = v.as_str().unwrap_or("").to_string();
        match k.as_str() {
            "gr" => a.kadar = s,
            "atts" => a.atribut = v.as_array().unwrap().iter().map(|x| x.as_str().unwrap().into()).collect(),
            "unit" => a.satuan = v.as_object().unwrap().iter().map(|(k, v)| (k.clone(), v.as_str().unwrap().into())).collect(),
            "surf" => a.batas = [("none", Batas::Tidak), ("topo", Batas::Topo), ("pit", Batas::Pit)].into_iter().find(|x| x.0 == s).unwrap().1,
            "grp" => a.grup = [("none", Kelompok::Tanpa), ("bench", Kelompok::Bench), ("cat", Kelompok::Kategori)].into_iter().find(|x| x.0 == s).unwrap().1,
            "catAttr" => a.kat_attr = s,
            "cuts" => a.cutoff = s,
            "bh" => a.tinggi = v.as_f64().unwrap(),
            "bref" => a.acuan = v.as_f64().unwrap(),
            "frac" => a.frac = v == true,
            "sfrac" => a.proporsi = v == true,
            "sfN" => a.kolom = v.as_u64().unwrap() as usize,
            "z0" => a.z0 = s,
            "z1" => a.z1 = s,
            "poly" => a.poligon = s,
            "polyOut" => a.poli_luar = v == true,
            "fA" => a.f_attr = s,
            "fV" => a.f_nilai = s,
            "fOp" => a.f_op = [("ge", Banding::Ge), ("le", Banding::Le), ("eq", Banding::Eq)].into_iter().find(|x| x.0 == s).unwrap().1,
            "sx" => a.dtm = v.as_array().unwrap().iter().map(|x| (muka(x["k"].as_str().unwrap()), x["side"] == "above")).collect(),
            "dom" => a.domain = if s == "all" { Domain::Semua } else if let Some(k) = s.strip_prefix("cat:") { Domain::Kategori(k.into()) } else { Domain::Solid(muka(&s)) },
            "cat" => a.kat_mati = v.as_object().unwrap().iter().filter(|x| x.1 == false).map(|x| x.0.clone()).collect(),
            _ => {}
        }
    }
    a
}
const JAM: &str = "24/12/2025, 03.04.05";
const TGL: &str = "2025-12-24";
fn sama_csv(ket: &str, (n, t): (String, String), k: &Value) {
    assert_eq!(n, k[0].as_str().unwrap(), "{ket}");
    for (i, (a, b)) in t.split("\r\n").zip(k[1].as_str().unwrap().split("\r\n")).enumerate() {
        assert_eq!(a, b, "{ket} baris {i}");
    }
    assert_eq!(t.len(), k[1].as_str().unwrap().len(), "{ket}");
}
fn fnv(a: impl Iterator<Item = u8>) -> String {
    a.fold(0xcbf29ce484222325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100000001b3)).to_string()
}

#[test]
fn laporan_sama() {
    let d = data();
    for q in d.k["lapor"].as_array().unwrap() {
        let ket = q["k"].to_string();
        let u = blok(&d.m, &q["k"]["u"]);
        let o = atur(&d.m, &u, &q["k"]["o"]);
        // setelan bawaan sama dengan HTML
        let b = atur(&d.m, &u, &q["o"]);
        assert_eq!((&b.kadar, &b.atribut, b.tinggi, b.acuan, &b.cutoff), (&o.kadar, &o.atribut, o.tinggi, o.acuan, &o.cutoff), "{ket}");
        if q["k"]["o"].get("unit").is_none() {
            assert_eq!(b.satuan, o.satuan, "{ket}");
        }
        let h = r::hitung(&d.m, &u, &o, &d.s, None);
        if let Some(g) = q.get("galat") {
            assert_eq!(h.err().as_deref(), g[0].as_str(), "{ket}");
            continue;
        }
        let h = h.unwrap();
        for (k, n) in r::ALASAN.iter().zip(h.keluar) {
            assert_eq!(q["r"]["nOut"][k.0].as_u64().unwrap_or(0) as usize, n, "{ket} {}", k.0);
        }
        assert_eq!(h.n[0] as u64, q["r"]["nb"].as_u64().unwrap(), "{ket}");
        assert_eq!([h.sebagian[0], h.sebagian[1], h.n_induk].map(|v| v as u64), ["nPart", "nSf", "nPar"].map(|k| q["r"][k].as_u64().unwrap()), "{ket}");
        assert_eq!(fnv(h.topeng.iter().map(|&b| b as u8)), q["mask"].as_str().unwrap(), "{ket}");
        assert_eq!(h.frac, q["r"]["frac"].as_str().unwrap(), "{ket}");
        assert_eq!((h.label.as_str(), h.sg.as_str()), (q["r"]["lab"].as_str().unwrap(), q["r"]["sg"].as_str().unwrap()), "{ket}");
        sama_csv(&ket, h.csv(JAM, TGL), &q["csv"]);
        // jumlah mentah, bukan hanya angka yang dibulatkan
        for (g, k) in h.baris.iter().zip(q["r"]["rows"].as_array().unwrap()) {
            let k = k["G"].as_object().unwrap();
            assert_eq!(g.len(), k.len(), "{ket}");
            for (n, i) in g {
                let n = match n {
                    r::Grup::Total => "Total".into(),
                    r::Grup::Bench(b) => b.to_string(),
                    r::Grup::Kat(t) => t.clone(),
                };
                let k = &k[&n];
                let mut l = vec![(k["v"].as_f64().unwrap(), i.vol), (k["t"].as_f64().unwrap(), i.ton)];
                l.extend(h.atribut.iter().zip(&i.s).flat_map(|(a, s)| [(k["s"][a]["tw"].as_f64().unwrap(), s[0]), (k["s"][a]["w"].as_f64().unwrap(), s[1])]));
                assert!(l.iter().all(|(a, b)| (a - b).abs() <= 1e-9 * a.abs()), "{ket} {n}: {l:?}");
            }
        }
    }
}
#[test]
fn metode_tonase_sama() {
    let mut d = data();
    for q in d.k["metode"].as_array().unwrap().clone() {
        let ket = q["k"].to_string();
        if q["k"]["tanpa"] == 1 {
            d.m.num.shift_remove("sb_frac");
        }
        let u = blok(&d.m, &q["k"]["u"]);
        let h = r::metode(&d.m, &u, &atur(&d.m, &u, &q["k"]["o"]), &d.s).unwrap();
        sama_csv(&ket, h.csv(JAM), &q["csv"]);
        match (&h.rinci, &q["rinci"]) {
            (None, Value::Null) => {}
            (Some(a), b) => assert_eq!([a.nol, a.tepi, a.penuh, a.lain, a.n].map(|v| v as u64), ["nol", "tepi", "penuh", "lain", "n"].map(|k| b[k].as_u64().unwrap()), "{ket}"),
            x => panic!("{ket} {x:?}"),
        }
        assert_eq!(h.tabel().isi.len(), h.surpac.cut.len() * if h.gcex.is_some() { 3 } else { 1 });
    }
}
#[test]
fn pit_dan_progres_sama() {
    let mut d = data();
    // perekam metode menghapus lalu memasang lagi sb_frac: urutannya jadi paling akhir
    let f = d.m.num.shift_remove("sb_frac").unwrap();
    d.m.num.insert("sb_frac".into(), f);
    let p = garis(&d.k["d"]["survei"], d.s.off).concat();
    let p = tp::survei("survei_b.csv", p, d.s.off);
    Arc::make_mut(&mut d.s.ruj).muka.push(p);
    // disimpan lalu dibuka lagi: titik aslinya tetap terpakai
    d.s.ruj = Rujukan::dari_json(&d.s.ruj.ke_json()).0.into();
    let asal = |v: &Value| match v.as_str().unwrap_or("") {
        "" => None,
        "ov:topo" => Some(Asal::Topo),
        "ov:pit" => Some(Asal::Pit),
        w => Some(Asal::Muka(w[3..].parse().unwrap())),
    };
    for q in d.k["pit"].as_array().unwrap() {
        let (ket, x) = (q["k"].to_string(), &q["k"]["x"]);
        let u = blok(&d.m, &Value::Null);
        let g = if x["mode"] == "pit" { Progres::Pit { topo: asal(&x["topo"]), pit: x["pits"].as_array().into_iter().flatten().filter_map(asal).collect() } } else { Progres::Topo { atas: asal(&x["ta"]), bawah: asal(&x["tb"]), semua: x["allAtt"] != false } };
        let ci = x["ci"].as_u64().unwrap_or(0) as usize;
        let h = r::progres(&d.m, &u, &atur(&d.m, &u, &q["k"]["o"]), &d.s, &g);
        if let Some(g) = q.get("galat") {
            assert_eq!(h.err().as_deref(), g.as_str(), "{ket}");
            continue;
        }
        let h = h.unwrap();
        sama_csv(&ket, h.csv(ci, JAM, TGL), &q["csv"]);
        let mut t = vec![h.tabel(ci)];
        t.extend(h.tabel_grup(ci));
        let k = q["tabel"].as_array().unwrap();
        assert_eq!(t.len(), k.len(), "{ket}");
        for (t, k) in t.iter().zip(k) {
            let a: Vec<Vec<&str>> = t.isi.iter().map(|b| b.1.iter().map(String::as_str).collect()).collect();
            let k: Vec<Vec<&str>> = k.as_array().unwrap().iter().map(|b| b.as_array().unwrap().iter().map(|x| x.as_str().unwrap()).collect()).collect();
            assert_eq!(a, k, "{ket}");
        }
    }
}
#[test]
fn ringkasan_per_rl_sama() {
    let d = data();
    let teks = |v: &Value| v.as_array().unwrap().iter().map(|x| x.as_str().unwrap().to_string()).collect::<Vec<_>>();
    let h = baca_kepala(&mut Cursor::new(&d.mdl), "fiktif.mdl").unwrap();
    // isi file apa adanya, tanpa kadar kosong buatan uji
    let mut asli = baca_mdl(&mut Cursor::new(&d.mdl), &h, &OpsiMdl::default(), &mut |_, _, _| true).unwrap();
    asli.nama = "fiktif".into();
    for q in d.k["rl"].as_array().unwrap() {
        let (ket, s) = (q["k"].to_string(), &q["k"]["s"]);
        let u = blok(&d.m, &q["k"]["u"]);
        let o = ringkas::Atur { tinggi: s["bench"].as_f64().unwrap(), acuan: s["ref"].as_f64().unwrap(), cut: s["cut"].as_str().unwrap().into(), cut_attr: s["cutA"].as_str().unwrap().into(), pit: s["pit"] == true, topo: s["topo"] == true, sembunyi_nol: true };
        let b = ringkas::Batas { pit: o.pit.then(|| d.s.z(Asal::Pit, false)).flatten(), topo: o.topo.then(|| d.s.z(Asal::Topo, true)).flatten(), off: d.s.off };
        let a = teks(&q["k"]["a"]);
        let berkas = || ringkas::dari_berkas(&mut Cursor::new(&d.mdl), &h, &d.m, &u, &o, &a, &b, &mut |_, _| true);
        let z = if o.pit || o.topo { berkas() } else { ringkas::dari_model(&d.m, &u, &o, &a, &b) };
        if let Some(g) = q.get("galat") {
            assert_eq!(z.err().as_deref(), g.as_str(), "{ket}");
            continue;
        }
        let z = z.unwrap();
        sama_csv(&ket, z.csv(), &q["csv"]);
        // dari file dan dari model yang dimuat penuh: angkanya sama
        if a.iter().chain([&o.cut_attr]).all(|n| n != "cu_pct") {
            let (x, y) = (berkas().unwrap(), ringkas::dari_model(&asli, &u, &o, &a, &b).unwrap());
            assert_eq!(x.csv(), y.csv(), "{ket}");
        }
    }
    // kolom densitas dengan nilai kosong: SG penggantinya sama di kedua jalan
    let kosong = asli.num.iter().find(|(_, v)| v.iter().any(|v| !(*v > 0.0))).expect("kolom dengan nilai kosong").0.clone();
    let mut u = blok(&d.m, &d.k["rl"][0]["k"]["u"]);
    u.sg_kol = kosong;
    let o = ringkas::Atur { tinggi: 5.0, acuan: 0.0, cut: String::new(), cut_attr: String::new(), pit: false, topo: false, sembunyi_nol: true };
    let b = ringkas::Batas { pit: None, topo: None, off: d.s.off };
    let x = ringkas::dari_berkas(&mut Cursor::new(&d.mdl), &h, &asli, &u, &o, &[], &b, &mut |_, _| true).unwrap();
    assert_eq!(x.csv(), ringkas::dari_model(&asli, &u, &o, &[], &b).unwrap().csv());
}
#[test]
fn topo_pit_sama() {
    let mut d = data();
    let k = umum::json("reporting/topopit_k.json");
    let titik = p3(&k["titik"]);
    for g in k["gab"].as_array().unwrap() {
        let (a, b) = (g["p"][0].as_str().unwrap(), g["p"][1].as_str().unwrap());
        let ket = format!("{a} × {b}");
        assert_eq!((tp::kunci(&d.s, false, a).as_deref(), tp::kunci(&d.s, true, b).as_deref()), (Some(a), Some(b)));
        for (s, z) in [a, b].into_iter().zip(g["z"].as_array().unwrap()) {
            let f = tp::z(&d.s, s).unwrap();
            for (q, z) in titik.iter().zip(z.as_array().unwrap()) {
                let v = f(q[0], q[1]);
                assert!(match (v, z.as_f64()) { (Some(a), Some(b)) => (a - b).abs() < 1e-9, (a, b) => a.is_none() && b.is_none() }, "{ket} {s} {q:?}: {v:?} {z}");
            }
        }
        let h = tp::bangun(&d.s, a, b).unwrap();
        let v: Vec<f64> = g["v"].as_array().unwrap().iter().map(umum::angka).collect();
        assert_eq!((h.v.len() * 3, h.t.len() * 3, h.n_potong as u64), (v.len(), g["t"].as_array().unwrap().len(), g["nC"].as_u64().unwrap()), "{ket}");
        assert!(h.v.iter().flatten().zip(&v).all(|(a, b)| (a - b).abs() < 1e-8), "{ket} titik");
        assert!(h.t.iter().flatten().zip(g["t"].as_array().unwrap()).all(|(a, b)| *a as u64 == b.as_u64().unwrap()), "{ket} segitiga");
        assert!(h.asal.iter().zip(g["fsrc"].as_array().unwrap()).all(|(a, b)| *a as u64 == b.as_u64().unwrap()), "{ket} asal");
        let m = tp::topeng(&d.s, &d.m, Some(a), Some(b));
        assert_eq!(fnv(m.iter().copied()), g["mask"].as_str().unwrap(), "{ket}");
        let gab = tp::muka(&d.s, a, b, h, 5, None, [1, 2, 3]);
        Arc::make_mut(&mut d.s.ruj).muka.push(gab);
        d.s.ruj = Rujukan::dari_json(&d.s.ruj.ke_json()).0.into();
        let i = tp::letak(&d.s.ruj).unwrap();
        let m = &d.s.ruj.muka[i];
        assert!(!tp::usang(&d.s, m));
        assert_eq!(tp::asal(m).unwrap().len(), m.m.t.len());
        // kunci() kini mengikuti sumber yang tersimpan
        assert_eq!(tp::kunci(&d.s, true, "").as_deref(), Some(b));
        let l = tp::garis(&d.s, m);
        let kl = g["garis"].as_array().unwrap();
        assert_eq!(l.len(), kl.len(), "{ket}");
        for (l, k) in l.iter().zip(kl) {
            assert_eq!(l.nama, k["nm"].as_str().unwrap());
            for q in 0..3 {
                let v: Vec<f64> = l.g.iter().enumerate().flat_map(|(i, p)| (i > 0).then_some(f64::NAN).into_iter().chain(p.iter().map(move |p| p[q]))).collect();
                let mut kk: Vec<f64> = k[["x", "y", "z"][q]].as_array().unwrap().iter().map(|v| v.as_f64().unwrap_or(f64::NAN)).collect();
                if kk.last().is_some_and(|v| v.is_nan()) {
                    kk.pop();
                }
                assert_eq!(v.len(), kk.len(), "{ket} {}", l.nama);
                assert!(v.iter().zip(&kk).all(|(a, b)| a.is_nan() && b.is_nan() || (a - b).abs() < 1e-8), "{ket} {}", l.nama);
            }
        }
        if let Some(t) = g["berkas"].as_array() {
            let (n, s, _) = tp::ekspor(&m.m);
            assert_eq!(format!("{n}.str"), t[0].as_str().unwrap());
            // baris judul memuat tanggal hari ini
            let isi = |t: &str| t.split_once("\r\n").unwrap().1.to_string();
            assert!(isi(&s) == isi(t[1].as_str().unwrap()), "{ket} str");
        }
        Arc::make_mut(&mut d.s.ruj).muka.remove(i);
        let m = Muka { m: Arc::new(Mesh::default()), lain: Map::from_iter([("gab".into(), serde_json::json!({"src": {"t": a, "p": b}, "t": "x", "p": "y"}))]), ..d.s.ruj.muka[0].clone() };
        assert!(tp::usang(&d.s, &m));
    }
}
