//! Paritas block model dengan HTML (kunci: alat/rekam_blok.py): impor CSV dan .mdl, permukaan, kelas, filter,
//! statistik, penyederhanaan 3D, dan bidang sayatan.
mod umum;
use bm_core::area::{Area, jangkar};
use bm_core::bmcsv::{self, IsianRotasi, Tabel};
use bm_core::js;
use bm_core::model::Model;
use bm_core::permukaan::{Cakupan, Grid, garis};
use bm_core::satuan;
use bm_core::pilih::{Atur, IndeksZ, kubus, pilih, statistik};
use bm_core::sayatan::{Bebas, Mode, Sayatan, garis_bebas};
use bm_core::sumber::{self, Saring};
use serde_json::{Value, json};
use std::sync::OnceLock;

fn larik(v: &Value) -> Vec<f64> {
    v.as_array().unwrap().iter().map(umum::angka).collect()
}
fn dekat(a: f64, b: f64, tol: f64) -> bool {
    a == b || (a - b).abs() <= tol * b.abs().max(1.0)
}
#[track_caller]
fn sama(ket: &str, a: &Value, b: &Value) {
    fn banding(p: String, a: &Value, b: &Value) {
        match (a, b) {
            (Value::Object(x), Value::Object(y)) => {
                let k = |o: &serde_json::Map<String, Value>| o.keys().cloned().collect::<std::collections::BTreeSet<_>>();
                assert_eq!(k(x), k(y), "{p}: bidang");
                x.iter().for_each(|(k, v)| banding(format!("{p}.{k}"), v, &y[k]));
            }
            (Value::Array(x), Value::Array(y)) if x.len() == y.len() => x.iter().zip(y).enumerate().for_each(|(i, (v, w))| banding(format!("{p}[{i}]"), v, w)),
            (Value::Number(x), Value::Number(y)) => assert_eq!(x.as_f64().map(f64::to_bits), y.as_f64().map(f64::to_bits), "{p}: {x} ≠ {y}"),
            _ => assert!(a == b, "{p}: {} ≠ {}", &a.to_string().chars().take(200).collect::<String>(), &b.to_string().chars().take(200).collect::<String>()),
        }
    }
    banding(ket.into(), a, b);
}
fn kunci() -> &'static Value {
    static K: OnceLock<Value> = OnceLock::new();
    K.get_or_init(|| umum::json("blok/impor_k.json"))
}

#[test]
fn csv_sama_html() {
    let putar: Vec<Option<IsianRotasi>> = kunci()["putar"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["b"].as_f64().map(|b| IsianRotasi { b, lokal: r["mode"] == "lokal", px: r["px"].as_f64(), py: r["py"].as_f64() }))
        .collect();
    let mut model = 0;
    for (nama, c) in kunci()["csv"].as_object().unwrap() {
        let k = &c["k"];
        let berkas = format!("uji_{nama}.csv");
        let t = Tabel::baca(c["teks"].as_str().unwrap().as_bytes(), &berkas);
        if let Some(g) = k["galat"].as_str() {
            let e = t.and_then(|t| bmcsv::bangun(&t, &bmcsv::Atur::bawaan(&t))).err();
            assert_eq!(e.as_deref(), Some(g), "{nama}");
            continue;
        }
        let t = t.unwrap();
        assert_eq!(json!(t.judul), k["h"], "{nama}: judul");
        assert_eq!(json!(t.n), k["n"], "{nama}: baris");
        let info: Value = t.info.iter().map(|i| json!([i.angka, i.teks, i.ragam, i.pakai])).collect();
        assert_eq!(info, k["info"], "{nama}: jenis kolom");
        assert_eq!(json!(t.peta.map(|p| p.map_or(-1, |p| p as i32))), k["map"], "{nama}: peta kolom");
        assert_eq!((0..t.judul.len()).map(|i| t.jarak(i)).collect::<Vec<_>>(), larik(&k["jarak"]), "{nama}: jarak antar blok");
        for (i, m) in k["model"].as_array().unwrap().iter().enumerate() {
            let a = bmcsv::Atur { sudut_minimum: i >= putar.len(), rot: putar[i % putar.len()].clone(), ..bmcsv::Atur::bawaan(&t) };
            let mut d = bmcsv::bangun(&t, &a).unwrap().ke_json();
            d.as_object_mut().unwrap().shift_remove("src");
            sama(&format!("{nama}#{i}"), &d, &serde_json::from_str(m.as_str().unwrap()).unwrap());
            model += 1;
        }
    }
    assert_eq!(model, 80);
}

/// Pilihan import yang tercatat di project menghasilkan model yang sama saat dibaca ulang.
#[test]
fn csv_baca_ulang_dari_pilihan_tercatat() {
    let d = umum::Sementara::baru("csvulang");
    let p = d.0.join("uji.csv");
    std::fs::write(&p, kunci()["csv"]["titik_koma"]["teks"].as_str().unwrap()).unwrap();
    let t = sumber::baca_csv(&p).unwrap();
    let rot = Some(IsianRotasi { b: 120.0, lokal: true, px: Some(1.5), py: Some(-2.0) });
    let mut a = bmcsv::Atur { rot, sudut_minimum: true, nama: "Lain".into(), ..bmcsv::Atur::bawaan(&t) };
    a.atribut.truncate(1);
    a.kol[5] = None;
    let m = bmcsv::bangun(&t, &a).unwrap();
    assert_eq!((m.num.len(), m.kat.len(), m.nama.as_str()), (1, 0, "Lain"));
    assert_eq!(m.src["cfg"]["szv"], json!(2.5));
    let u = sumber::muat(&p, &m.src, &Value::Null, &mut |_| true).unwrap();
    sama("baca ulang", &u.ke_json(), &m.ke_json());
    sama("simpan → buka", &Model::dari_json(&m.ke_json()).unwrap().ke_json(), &m.ke_json());
}

#[test]
fn mdl_sama_html() {
    let k = kunci();
    let d = umum::Sementara::baru("mdl");
    let p = d.0.join("fiktif.mdl");
    std::fs::write(&p, umum::b64(&k["mdl"])).unwrap();
    let data = json!({"topoData": k["topo"], "pitData": k["pit"]});
    let kep = sumber::kepala(&p).unwrap().unwrap();
    let mut ada = 0;
    for b in k["baca"].as_array().unwrap() {
        let s = Saring::dari_json(&b["st"]);
        let h = sumber::baca_mdl(&p, &kep, &s, &data, &mut |_| true);
        if let Some(g) = b["galat"].as_str() {
            assert_eq!(h.err().unwrap().replace('.', ","), g.replace('.', ","));
            continue;
        }
        let mut m = h.unwrap();
        let ui = Atur::bawaan(&m);
        m.mdl["ms"] = json!(0);
        let h: Value = serde_json::from_str(b["m"].as_str().unwrap()).unwrap();
        let ket = format!("mdl {}", b["st"]);
        let j = m.ke_json();
        for (x, y) in h.as_object().unwrap() {
            // `flt` memuat angka berpemisah ribuan menurut bahasa browser
            if x == "mdl" {
                for (x, y) in y.as_object().unwrap() {
                    if x != "flt" {
                        sama(&format!("{ket}.mdl.{x}"), &j["mdl"][x], y);
                    }
                }
                continue;
            }
            sama(&format!("{ket}.{x}"), &j[x], y);
        }
        for (a, b) in [("attr", &ui.attr), ("fAttr", &ui.f_attr), ("fVal", &ui.f_nilai), ("sgCol", &ui.sg_kol)].map(|(x, y)| (&b["ui"][x], y)) {
            assert_eq!(a, b, "{ket}: tampilan bawaan");
        }
        let u = sumber::muat(&p, &m.src, &data, &mut |_| true).unwrap();
        assert_eq!((u.n, &u.x, &u.num, &u.kat), (m.n, &m.x, &m.num, &m.kat), "{ket}: baca ulang");
        ada += 1;
    }
    assert_eq!(ada, 8);
    // memori: di atas batas tidak dimuat, dan rentang RL yang disarankan memang muat
    use bm_core::mdl::{OpsiMdl, baca_mdl};
    let muat = |lo, hi, maks| baca_mdl(&mut std::fs::File::open(&p).unwrap(), &kep, &OpsiMdl { z_min: lo, z_maks: hi, atribut: None, pit: None, topo: None, maks_blok: maks }, &mut |_, _, _| true);
    let e = muat(None, None, Some(700)).err().unwrap();
    let f = |a: &str| js::parse_float(e.split(a).nth(1).unwrap());
    let lo = f("RL bawah ");
    let m = muat(Some(lo), None, Some(700)).unwrap();
    assert!((1..=700).contains(&m.n), "{} blok; {e}", m.n);
    assert!(muat(Some(lo - 0.25), None, Some(700)).is_err(), "rentang yang disarankan adalah yang terbesar");
    // dibatalkan di tengah jalan
    assert_eq!(sumber::baca_mdl(&p, &kep, &Saring::default(), &data, &mut |t| !t.contains('%')).err().unwrap(), bm_core::mdl::BATAL);
}

#[test]
fn permukaan_sama_html() {
    for (i, g) in kunci()["grid"].as_array().unwrap().iter().enumerate() {
        let c = if g["mode"] == "crest" { Cakupan::Crest } else { Cakupan::Selubung };
        let h = Grid::dari(&garis(Some(&g["l"])), c);
        let Some(k) = g["k"].as_object() else {
            assert!(h.is_none(), "grid {i}");
            continue;
        };
        let h = h.unwrap_or_else(|| panic!("grid {i} kosong"));
        assert_eq!((h.nx as f64, h.ny as f64), (k["nx"].as_f64().unwrap(), k["ny"].as_f64().unwrap()), "grid {i}");
        let nama = ["v", "z", "g"].into_iter().find(|n| k.get(*n).is_some_and(|v| v.is_object())).unwrap();
        let v: Vec<f32> = umum::b64(&k[nama]["b"]).as_chunks().0.iter().map(|c| f32::from_le_bytes(*c)).collect();
        assert_eq!(v.len(), h.v.len());
        let beda = v.iter().zip(&h.v).filter(|(a, b)| a.to_bits() != b.to_bits() && !(a.is_nan() && b.is_nan())).count();
        assert_eq!(beda, 0, "grid {i}: {beda} dari {} sel berbeda", v.len());
    }
}

struct Latihan {
    m: Model,
    a: Area,
    k: Value,
}
fn latihan() -> &'static Latihan {
    static L: OnceLock<Latihan> = OnceLock::new();
    L.get_or_init(|| {
        let k = umum::json("blok/pilih_k.json");
        let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../data/blok/latihan_bx.json.gz");
        assert!(p.exists(), "jalankan alat/rekam_blok.py");
        let m = Model::dari_json(&umum::json("blok/latihan_bx.json")).unwrap();
        Latihan { m, a: area(&k["area"]), k }
    })
}
fn area(v: &Value) -> Area {
    Area::baru(larik(&v["off"]).try_into().unwrap(), larik(&v["g"]).try_into().unwrap())
}
/// Isian HTML yang direkam → kendali sayatan. Isian yang tidak disebut memakai nilai sebelumnya, seperti elemen halamannya.
fn setel(v: &mut Value, s: &Value) {
    s.as_object().unwrap().iter().for_each(|(k, x)| v[k] = x.clone());
}
/// Slider HTML hanya mengenal kelipatan 0,5 m dari ujung bawahnya; native menyimpan posisi persis.
fn geser(p: f64, [lo, hi]: [f64; 2]) -> f64 {
    (lo + ((p - lo) / 0.5 + 0.5).floor() * 0.5).min(hi)
}
fn fnv(v: &[u32]) -> String {
    v.iter().fold(0xcbf29ce484222325u64, |h, &x| (h ^ x as u64).wrapping_mul(0x100000001b3)).to_string()
}
fn ribu(x: f64) -> String {
    js::ribuan((x + 0.5).floor() as usize).replace('.', ",")
}

#[test]
fn pilihan_dan_statistik_sama_html() {
    let l = latihan();
    let zix = IndeksZ::baru(&l.m);
    let (mut n, mut form) = (0, json!({}));
    for c in l.k["pilih"].as_array().unwrap() {
        let mut u = Atur::bawaan(&l.m);
        let mut j = u.ke_json();
        setel(&mut j, &c["u"]["ui"]);
        u = Atur::dari_json(&j, &l.m);
        u.siapkan(&l.m);
        if let Some(t) = c["u"]["cut"].as_str() {
            assert!(u.kelas_batas(t));
        }
        for o in c["u"]["op"].as_array().into_iter().flatten() {
            let k = || o[1].as_u64().unwrap() as usize;
            match (o[0].as_str().unwrap(), o[2].as_str()) {
                ("bxClsAdd", _) => u.tambah_kelas(),
                ("bxClsDel", _) => u.hapus_kelas(k()),
                (_, Some("col")) => u.setel_warna(k(), o[3].as_str().unwrap().into()),
                (_, f) => u.setel_batas(k(), f == Some("hi"), js::parse_float(o[3].as_str().unwrap())),
            }
        }
        let j = u.ke_json();
        for f in ["attr", "cls", "catCol", "fAttr", "fOp", "fVal", "sgCol", "op", "sg", "disp", "max", "sgAuto"] {
            assert_eq!(j[f].to_string(), c["ui"][f].to_string(), "{}: {f}", c["u"]);
        }
        for (s, h) in l.k["say"].as_array().unwrap().iter().zip(c["k"].as_array().unwrap()) {
            let slab = if s.is_null() {
                vec![]
            } else {
                setel(&mut form, s);
                let mut q = Sayatan::dari_json(&form);
                q.sesuaikan(&l.a, false);
                q.pos = geser(q.pos, q.rentang(&l.a));
                q.slab(&l.a)
            };
            let p = pilih(&l.m, &u, zix.as_ref(), l.a.off, &slab);
            assert_eq!((p.idx.len(), fnv(&p.idx), fnv(&p.kelas)), (h["n"].as_u64().unwrap() as usize, h["idx"].as_str().unwrap().into(), h["cl"].as_str().unwrap().into()), "{} {s}", c["u"]);
            let st = statistik(&l.m, &u, &p);
            let sp = u.satuan();
            let kolom = |nama: String, b: &bm_core::pilih::Baris| {
                let mut v = vec![nama, js::ribuan(b.n).replace('.', ","), ribu(b.vol), ribu(b.ton)];
                v.extend(st.elemen.iter().enumerate().map(|(k, e)| satuan::el_f(e, b.kadar(k), &sp)));
                v
            };
            let mut t: Vec<_> = st.kelas.iter().map(|b| kolom(u.info(&l.m, b.kelas).0, b)).collect();
            t.push(kolom("Total".into(), &st.total));
            let metal = |(k, e): (usize, &String)| {
                let [_, w] = st.total.el[k];
                let v = if w > 0.0 { satuan::el_met(e, st.total.kadar(k), w, &sp) } else { f64::NAN };
                format!("{} {}", satuan::el_met_f(e, v, &sp), satuan::el_met_u(e, &sp)).trim_end().to_string()
            };
            t.push(std::iter::once("Metal".to_string()).chain(st.elemen.iter().enumerate().map(metal)).collect());
            assert_eq!(json!(t), h["st"], "{} {s}", c["u"]);
            n += 1;
        }
    }
    assert_eq!(n, 54);
}

/// Indeks Z hanya jalan pintas: hasilnya sama dengan memeriksa semua blok.
#[test]
fn indeks_z_tidak_mengubah_pilihan() {
    let l = latihan();
    let mut m = l.m.clone();
    // indeks baru dipakai mulai 200.000 blok
    let ulang = 200_000usize.div_ceil(m.n);
    macro_rules! gandakan { ($($f:ident),*) => { $( m.$f = m.$f.repeat(ulang); )* } }
    gandakan!(x, y, z, sx, sy, sz);
    m.num.values_mut().for_each(|v| *v = v.repeat(ulang));
    m.kat.values_mut().for_each(|k| k.kode = k.kode.repeat(ulang));
    m.n *= ulang;
    let mut u = Atur::bawaan(&m);
    u.siapkan(&m);
    let zix = IndeksZ::baru(&m).unwrap();
    for (pos, tebal) in [(100.0, 5.0), (131.25, 0.1), (152.5, 20.0), (-500.0, 5.0), (9999.0, 5.0)] {
        let s = Sayatan { pos, tebal, ..Default::default() }.slab(&l.a);
        assert_eq!(pilih(&m, &u, Some(&zix), l.a.off, &s), pilih(&m, &u, None, l.a.off, &s), "Z {pos}");
    }
}

#[test]
fn penyederhanaan_3d_sama_html() {
    let l = latihan();
    let mut u = Atur::bawaan(&l.m);
    u.siapkan(&l.m);
    let p = pilih(&l.m, &u, None, l.a.off, &[]);
    for k in l.k["lod"].as_array().unwrap() {
        let (q, s) = kubus(&l.m, &p, k["batas"].as_u64().unwrap() as usize);
        match s {
            None => assert!(k["lim"]["lod"].is_null(), "{k}"),
            Some(s) => {
                assert_eq!(s.sel.to_vec(), larik(&k["lim"]["lod"]), "{k}");
                assert_eq!((json!(s.tampil), json!(s.asli)), (k["lim"]["shown"].clone(), k["lim"]["tot"].clone()));
            }
        }
        // HTML menggambar 4 titik per sisi yang tidak menempel ke kubus sekelas berukuran sama
        let mut h = vec![0u64; u.n_kelas(&l.m)];
        let mut sisi: std::collections::HashMap<_, u32> = Default::default();
        let mm = |v: f64| (v * 1000.0).round() as i64;
        for q in &q {
            for f in 0..6 {
                let mut p = q.p;
                p[f / 2] += q.u[f / 2] * if f % 2 == 1 { 0.5 } else { -0.5 };
                *sisi.entry((q.kelas, f / 2, mm(q.u[0]), mm(q.u[2]), p.map(mm))).or_default() += 1;
            }
        }
        sisi.iter().filter(|s| *s.1 == 1).for_each(|(k, _)| h[k.0 as usize] += 4);
        let h: Vec<Value> = h.iter().enumerate().filter(|(_, n)| **n > 0).map(|(i, n)| json!([u.info(&l.m, i).0, n])).collect();
        let t: Vec<Value> = k["tr"].as_array().unwrap().iter().map(|t| json!([t[0].as_str().unwrap()["AU_GC ".len()..].split(" (").next(), t[1]])).collect();
        assert_eq!(h, t, "{}", k["batas"]);
    }
}

#[test]
fn sayatan_sama_html() {
    let k = umum::json("blok/sayatan_k.json");
    let a = area(&k["area"]);
    let mut form = json!({});
    for c in k["say"].as_array().unwrap() {
        let ket = format!("{} ulang={}", c["v"], c["ulang"]);
        setel(&mut form, &c["v"]);
        let mut s = Sayatan::dari_json(&form);
        s.sesuaikan(&a, false);
        if c["ulang"] == true {
            s.sesuaikan(&a, true);
        }
        let g = s.geom(&a);
        let v3 = |v: &Value| ["x", "y", "z"].map(|i| umum::angka(&v[i]));
        let vek = |v: &Value| if v.is_array() { larik(v) } else { v3(v).to_vec() };
        let h = &c["g"];
        assert_eq!(g.datar, h["m"] == "H", "{ket}");
        for (n, x, y) in [("n", g.n, vek(&h["n"])), ("c", g.c, vek(&h["c"])), ("u", g.u, vek(&h["u"])), ("w", g.w, vek(&h["w"]))] {
            assert!(x.iter().zip(&y).all(|(a, b)| dekat(*a, *b, 1e-12)), "{ket}: {n} {x:?} ≠ {y:?}");
        }
        assert_eq!(s.rentang(&a).to_vec(), vec![umum::angka(&c["lo"]), umum::angka(&c["hi"])], "{ket}: rentang");
        s.pos = geser(s.pos, s.rentang(&a));
        assert!((s.pos - umum::angka(&c["pos"])).abs() < 1e-9, "{ket}: pos {} ≠ {}", s.pos, c["pos"]);
        let slab = s.slab(&a);
        let kk = c["K"].as_array().unwrap();
        assert_eq!(slab.len(), kk.len(), "{ket}: jumlah slab");
        for (p, q) in slab.iter().zip(kk) {
            assert!(dekat(p.lo, umum::angka(&q["lo"]), 1e-12) && dekat(p.hi, umum::angka(&q["hi"]), 1e-12), "{ket}: {p:?} ≠ {q}");
        }
        for (p, q) in [[12.0, -30.0, 80.0], [0.0; 3], [511.5, 803.25, -7.0]].into_iter().zip(c["p2"].as_array().unwrap()) {
            let q = if q.is_array() { larik(q) } else { ["x", "y"].map(|i| umum::angka(&q[i])).to_vec() };
            assert!(g.ke_2d(a.off, p).iter().zip(&q).all(|(a, b)| dekat(*a, *b, 1e-12)), "{ket}: 2D");
        }
        if g.dip != 0.0 || g.datar {
            let p = g.dari_2d(a.off, [120.0, 35.0], s.pos);
            let q = g.ke_2d(a.off, p);
            assert!((q[0] - 120.0).abs() < 1e-6 && (q[1] - 35.0).abs() < 1e-6, "{ket}: {q:?}");
            let d = if g.datar { p[2] } else { bm_core::sayatan::sd(g.n, g.c, p) };
            assert!((d - s.pos).abs() < 1e-6, "{ket}: titik di bidang");
        }
        s.maju(&a, 1.0);
        s.pos = geser(s.pos, s.rentang(&a));
        assert!((s.pos - umum::angka(&c["maju"])).abs() < 1e-9, "{ket}: maju {} ≠ {}", s.pos, c["maju"]);
    }
    let mut n = [0; 3];
    for c in k["bebas"].as_array().unwrap() {
        let r: Vec<[[f64; 3]; 2]> = c["r"].as_array().unwrap().iter().map(|r| [0, 1].map(|i| larik(&r[i]).try_into().unwrap())).collect();
        let h = &c["h"];
        match garis_bebas(&a, r[0], r[1], r[2], c["tegak"] == true) {
            Err(e) => {
                if r[0] == r[1] {
                    assert_eq!(e, "Garis terlalu pendek."); // HTML menyebut sudut pandangnya; garisnya memang nol
                    continue;
                }
                assert_eq!(h["err"].as_str().unwrap().replace("<b>", "").replace("</b>", ""), e, "{c}");
                n[0] += 1;
            }
            Ok(Bebas::Datar(z)) => {
                assert!(dekat(z, umum::angka(&h["h"]), 1e-9), "{c} {z}");
                n[1] += 1;
            }
            Ok(Bebas::Garis { a: p, b: q, dip, az, .. }) => {
                assert_eq!(dip, umum::angka(&h["dip"]), "{c}");
                assert!(dekat(az, umum::angka(&h["az"]), 1e-9), "{c} {az}");
                let hp = [larik(&h["a"]), larik(&h["b"])].concat();
                assert!([p, q].concat().iter().zip(&hp).all(|(a, b)| dekat(*a, *b, 1e-9)), "{c} {p:?} {q:?}");
                n[2] += 1;
            }
        }
    }
    assert!(n.iter().all(|n| *n > 0), "semua hasil garis bebas terwakili: {n:?}");
}

/// Jangkar project diambil dari model; jangkar yang salah (> 100 km) diperbaiki dan titik topografi yang jauh dibuang.
#[test]
fn jangkar_project() {
    let mut m = Model { ext: [500_010.0, 500_410.0, 9_000_020.0, 9_000_320.0, 10.0, 90.0], ..Default::default() };
    let (d, _) = jangkar(&json!({"collars": []}), &m).unwrap();
    let a = Area::dari(&d);
    assert_eq!((a.off, a.g), ([500_000.0, 9_000_000.0], [10.0, 410.0, 20.0, 320.0, 10.0, 90.0]));
    assert!(jangkar(&d, &m).is_none() && !a.terpisah(&m));
    let salah = json!({"anch": [0, 1, 0, 1, 0, 1], "topoData": [[500_100.0, 9_000_100.0, 50.0], null, [3.0, 4.0, 5.0], [500_200.0, 9_000_100.0, 51.0]]});
    assert!(Area::dari(&salah).terpisah(&m));
    let (d, buang) = jangkar(&salah, &m).unwrap();
    assert_eq!((buang, d["topoData"].as_array().unwrap().len(), Area::dari(&d).off), (1, 2, [500_000.0, 9_000_000.0]));
    // project berisi bor tidak pernah diubah
    assert!(jangkar(&json!({"collars": [["A", 1.0, 2.0, 3.0, 10.0]]}), &m).is_none());
    m.ext[0] = f64::INFINITY;
    assert!(jangkar(&json!({}), &m).is_none());
}

/// Berpindah dari penampang garis ke slicer mempertahankan bidangnya.
#[test]
fn garis_ke_slicer_bidang_sama() {
    let a = area(&umum::json("blok/sayatan_k.json")["area"]);
    let c = [a.off[0] + (a.g[0] + a.g[1]) / 2.0, a.off[1] + (a.g[2] + a.g[3]) / 2.0];
    let mut s = Sayatan::default();
    s.setel_garis(&a, [c[0] - 50.0, c[1] - 20.0, c[0] + 60.0, c[1] + 45.0], 70.0);
    let g = s.geom(&a);
    s.ke_slicer(&a);
    assert_eq!(s.mode, Mode::Slicer);
    let h = s.geom(&a);
    assert!(g.n.iter().zip(h.n).all(|(p, q)| (p - q).abs() < 2e-3), "{:?} {:?}", g.n, h.n);
    assert!(bm_core::sayatan::sd(g.n, g.c, h.c).abs() < 0.2);
}

/// SG blok yang kosong mengikuti cara yang dipilih; angkanya dihitung tangan.
#[test]
fn sg_kosong_tiga_cara() {
    use bm_core::model::Model;
    use bm_core::pilih::{Atur, pilih, statistik};
    let mut m = Model { nama: "m".into(), n: 2, x: vec![0.0, 10.0], y: vec![0.0; 2], z: vec![0.0; 2], sx: vec![10.0; 2], sy: vec![10.0; 2], sz: vec![1.0; 2], ..Default::default() };
    m.num.insert("AU".into(), vec![1.0, 1.0]);
    m.num.insert("SG".into(), vec![2.5, 0.0]);
    m.mdl = serde_json::json!({"st": [{"name": "SG", "def": 2.0}]});
    m.hitung_batas();
    let mut u = Atur::bawaan(&m);
    u.sg_kol = "SG".into();
    u.siapkan(&m);
    let ton = |u: &Atur| statistik(&m, u, &pilih(&m, u, None, [0.0; 2], &[])).total.ton;
    assert_eq!(ton(&u), 450.0);
    u.setel_sg_cara("zero");
    assert_eq!(ton(&u), 250.0);
    u.setel_sg_cara("rep");
    u.setel_sg_pengganti(3.0);
    assert_eq!(ton(&u), 550.0);
}
