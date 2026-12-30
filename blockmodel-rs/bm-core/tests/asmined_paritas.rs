//! Paritas As-Mined: impor, komposit, lantai / atap, hitungan, kunci, register, dan semua ekspor (`alat/rekam_asmined.py`).
mod umum;
use bm_core::asmined::hitung::{self, Bahan, Hasil, Kisi};
use bm_core::asmined::kunci::{self, Periode, Saring};
use bm_core::asmined::periode::{Atur as AturPeriode, Grup, Rentang};
use bm_core::asmined::register::Konteks;
use bm_core::asmined::sampel::{self, Cara, Isi};
use bm_core::asmined::{AsMined, Bawaan, blok3d, cetak, impor};
use bm_core::ekspor::Bahan as BahanEkspor;
use bm_core::lembar::{self, Bahan as BahanLembar, Tata};
use bm_core::mesh::Mesh;
use bm_core::model::Model;
use bm_core::pilih::{Atur, IndeksZ};
use bm_core::poligon::P2;
use bm_core::setelan::Setelan;
use bm_core::{bmcsv, js, sumber};
use serde_json::{Value, json};
use std::collections::HashMap;
use umum::b64;

const ZONA: &str = "VeinA_Simulasi";

/// `undefined` di dalam larik terekam sebagai null
fn angka(v: &Value) -> f64 {
    if v.is_null() { f64::NAN } else { umum::angka(v) }
}
fn dekat(a: f64, b: f64) -> bool {
    a == b || (a.is_nan() && b.is_nan()) || (a - b).abs() <= 1e-9 * a.abs().max(b.abs()).max(1.0)
}
/// Bandingkan dua JSON: angka dengan toleransi 1e-9 relatif, NaN = null, kunci kosong / hilang = null.
fn sama(ket: &str, a: &Value, b: &Value) {
    let kosong = |v: &Value| v.is_null() || v == "NaN" || v == "" || v == &json!({}) || v == &json!([]);
    match (a, b) {
        (Value::Object(p), Value::Object(q)) => {
            for k in p.keys().chain(q.keys()) {
                sama(&format!("{ket}.{k}"), a.get(k).unwrap_or(&Value::Null), b.get(k).unwrap_or(&Value::Null));
            }
        }
        (Value::Array(p), Value::Array(q)) => {
            assert_eq!(p.len(), q.len(), "{ket}: panjang\n{a}\n{b}");
            p.iter().zip(q).enumerate().for_each(|(i, (x, y))| sama(&format!("{ket}[{i}]"), x, y));
        }
        (Value::Number(_), Value::Number(_)) => assert!(dekat(angka(a), angka(b)), "{ket}: {a} / {b}"),
        // isian formulir disimpan HTML sebagai teks
        (Value::Number(n), Value::String(t)) | (Value::String(t), Value::Number(n)) if js::number(t) == n.as_f64().unwrap() => {}
        _ => assert!(a == b || (kosong(a) && kosong(b)), "{ket}: {a} / {b}"),
    }
}
/// buang kunci yang tidak dipakai aplikasi native
fn rapikan(v: &Value) -> Value {
    let mut v = v.clone();
    for x in v["amData"]["bnd"].as_array_mut().into_iter().flatten() {
        let o = x.as_object_mut().unwrap();
        ["key", "open", "_stNow", "src"].iter().for_each(|k| drop(o.shift_remove(*k)));
    }
    // ringkasan lubang disusun ulang setiap kali dibuka
    for s in v["amData"]["sets"].as_object_mut().into_iter().flatten() {
        s.1.as_object_mut().unwrap().shift_remove("info");
    }
    v
}

struct Kasus {
    m: Model,
    zix: Option<IndeksZ>,
}
fn setelan(k: &Value, m: &Model, tambah: Option<&Value>, awal: Option<&Value>) -> (Atur, Setelan, Tata) {
    let mut v = Atur::bawaan(m).ke_json();
    let mut lay = json!({"date": "261224"});
    lay.as_object_mut().unwrap().extend(k["l"].as_object().unwrap().clone());
    let tata = Tata::dari(Some(&lay));
    for q in [k.get("u"), tambah, awal].into_iter().flatten() {
        v.as_object_mut().unwrap().extend(q.as_object().unwrap().clone());
    }
    v["lay"] = lay;
    let mut u = Atur::dari_json(&v, m);
    u.siapkan(m);
    let s = Setelan::dari(&u, m);
    (u, s, tata)
}
fn teks_bita(b: &[u8]) -> std::borrow::Cow<'_, str> {
    String::from_utf8_lossy(b)
}
fn sama_berkas(ket: &str, a: &[(String, Vec<u8>)], b: &Value) {
    let b = b.as_array().unwrap();
    assert_eq!(a.iter().map(|x| x.0.as_str()).collect::<Vec<_>>(), b.iter().map(|x| x[0].as_str().unwrap()).collect::<Vec<_>>(), "{ket}: nama");
    for ((n, x), y) in a.iter().zip(b) {
        let mut y = b64(&y[1]);
        if n.starts_with("Audit_") {
            // jam di berkas audit mengikuti bahasa browser perekam (Inggris); aplikasi native selalu memakai format Indonesia
            y = String::from_utf8(y).unwrap().replace("dibuat 12/24/2025, 3:04:05 AM", "dibuat 24/12/2025, 03.04.05").into_bytes();
        }
        if *x == y {
            continue;
        }
        for (i, (p, q)) in x.split(|c| *c == b'\n').zip(y.split(|c| *c == b'\n')).enumerate().filter(|(_, (x, _))| !x.starts_with(b"<< /Length")) {
            assert_eq!(teks_bita(p), teks_bita(q), "{ket} {n}: baris {i}");
        }
        panic!("{ket} {n}: panjang {} / {}", x.len(), y.len());
    }
}
fn periksa_hitungan(ket: &str, r: &Hasil, h: &Value, am: &AsMined) {
    let k = &h["r"];
    let s = &k["sum"];
    let t = |n: &str, a: f64, b: &Value| assert!(dekat(a, angka(b)), "{ket}.{n}: {a} / {b}");
    assert_eq!(r.sel.len(), k["cells"].as_array().unwrap().len(), "{ket}: banyaknya sel");
    for (i, (c, q)) in r.sel.iter().zip(k["cells"].as_array().unwrap()).enumerate() {
        let ket = format!("{ket} sel {i}");
        assert_eq!((c.i.map(|v| v as i64), c.blok.map_or(-1, |b| b as i64)), ([0, 1, 2].map(|j| q[j].as_i64().unwrap()), q[3].as_i64().unwrap()), "{ket}");
        assert_eq!(r.id(c), q[4].as_str().unwrap(), "{ket}");
        for (n, a, j) in [("f", c.f, 5), ("go", c.go, 6), ("g", c.g, 7), ("t", c.t, 8), ("est", c.est as u8 as f64, 9), ("ns", c.ns as f64, 10), ("kv", c.kv, 11), ("dmin", c.dmin, 12), ("res", c.koreksi, 13)] {
            assert!(dekat(a, angka(&q[j])), "{ket} {n}: {a} / {}", q[j]);
        }
    }
    let j = &r.jum;
    for (n, a) in [("vol", j.vol), ("t", j.t), ("tu", j.tu), ("gO", j.go), ("gA", j.ga), ("ne", j.ne as f64), ("nf", j.nf as f64), ("volPenuh", r.vol_penuh)] {
        t(n, a, &s[n]);
    }
    t("volP", r.vol_pol, &k["volP"]);
    let peta = |m: &indexmap::IndexMap<String, f64>| Value::Object(m.iter().map(|(k, v)| (k.clone(), js::nilai(*v))).collect());
    sama(&format!("{ket}.el"), &peta(&j.el), &s["el"]);
    sama(&format!("{ket}.elw"), &peta(&j.elw), &s["elw"]);
    assert_eq!(json!(r.poligon.iter().map(|p| &p.1).collect::<Vec<_>>()), k["polys"], "{ket}");
    t("jepit", r.jepit, &h["jepit"]["a"]);
    t("luar", r.luar_atap, &h["luar"]["a"]);
    assert_eq!(json!(r.ganda), h["luar"]["ganda"], "{ket}: ganda");
    let st: Vec<Value> = am.data.poligon.iter().map(|x| x.st.as_ref().map_or(Value::Null, |s| s.ke())).collect();
    sama(&format!("{ket}.st"), &json!(st), &h["st"]);
}

fn semua_kasus() -> Vec<(Value, i64)> {
    let d = umum::json("asmined/asmined_k.json");
    let jam = d["jam"].as_i64().unwrap();
    d["q"].as_array().unwrap().iter().map(|q| (q.clone(), jam)).collect()
}
fn model_kasus() -> HashMap<String, Kasus> {
    let k = umum::json("flitch/komposit_k.json");
    let mut o = HashMap::new();
    for (n, q) in k["model"].as_object().unwrap() {
        let t = bmcsv::Tabel::baca(q["csv"].as_str().unwrap().as_bytes(), &format!("{n}.csv")).unwrap();
        let mut m = bmcsv::bangun(&t, &bmcsv::Atur::bawaan(&t)).unwrap();
        m.nama = n.clone();
        let zix = IndeksZ::baru(&m);
        o.insert(n.clone(), Kasus { m, zix });
    }
    let d = umum::Sementara::baru("asmined_mdl");
    let p = d.0.join("fiktif.mdl");
    std::fs::write(&p, b64(&umum::json("blok/impor_k.json")["mdl"])).unwrap();
    let kep = sumber::kepala(&p).unwrap().unwrap();
    let keep: Vec<String> = kep.atribut.iter().map(|a| a.nama.clone()).collect();
    let m = sumber::baca_mdl(&p, &kep, &sumber::Saring::dari_json(&json!({"keep": keep})), &Value::Null, &mut |_| true).unwrap();
    let zix = IndeksZ::baru(&m);
    o.insert("mdl".into(), Kasus { m, zix });
    o
}
fn pasang(l: &mut Vec<Hasil>, r: Hasil) {
    match l.iter_mut().find(|h| h.b == r.b) {
        Some(h) => *h = r,
        None => l.push(r),
    }
}
fn jam_teks(ms: i64) -> String {
    bm_core::waktu::iso(ms)[..16].replace('T', " ")
}

#[test]
fn asmined_sama_html() {
    let kasus = model_kasus();
    let mut ekspor = 0;
    for (q, jam) in semua_kasus() {
        let ket = q["n"].as_str().unwrap();
        let (h, ks) = (&q["k"], &kasus[q["m"].as_str().unwrap()]);
        let m = &ks.m;
        let (u, s, _) = setelan(&q, m, None, Some(&h["awal"]));
        let b = s.bangku([0.0, 1.0]);
        let mut am = AsMined::dari(&u, m, "", "2025-12-24");

        // ---- impor
        for (i, t) in q["set"].as_array().into_iter().flatten().enumerate() {
            let k = [Isi::Collar, Isi::Assay, Isi::Survey].into_iter().find(|k| k.kunci() == t[1].as_str().unwrap()).unwrap();
            let set = if t[0] == "ch" { &mut am.data.channel } else { &mut am.data.bor };
            if let Some(c) = t[4].as_str() {
                set.cara = Cara::SEMUA.iter().find(|x| x.0.kode() == c).map(|x| x.0);
            }
            let r = set.impor(k, t[2].as_str().unwrap(), t[3].as_str().unwrap(), &jam_teks(jam));
            assert_eq!(r.is_err(), t[3] == "", "{ket}: {r:?}");
            sampel::susun(&mut am.data, &am.par);
            let a = am.data.ke()["sets"][t[0].as_str().unwrap()].clone();
            let mut b = h["impor"][i].clone();
            b.as_object_mut().unwrap().shift_remove("info");
            sama(&format!("{ket} impor {i}"), &a, &b);
        }
        let sampel = sampel::susun(&mut am.data, &am.par);
        if q.get("set").is_some() {
            let k = &h["sampel"];
            let a = json!({"holes": sampel.lubang.iter().map(|l| json!([l.id, l.lintas.iter().map(|p| js::larik(&p[1..])).collect::<Vec<_>>()])).collect::<Vec<_>>(),
                "comps": sampel.komposit.iter().map(|c| js::larik(&[c.p[0], c.p[1], c.p[2], c.g])).collect::<Vec<_>>()});
            sama(&format!("{ket} lubang"), &a["holes"], &k["holes"]);
            sama(&format!("{ket} komposit"), &a["comps"], &k["comps"]);
        }
        let mut n = 0;
        for (t, k) in q["bnd"].as_array().into_iter().flatten().zip(h["bnd"].as_array().unwrap()) {
            let r = am.impor_boundary(t[1].as_str().unwrap().as_bytes(), t[0].as_str().unwrap(), true, b, &mut || {
                n += 1;
                format!("x{n}")
            });
            assert_eq!(json!(r.baru.len()), k[0], "{ket}: {r:?} / {k}");
        }
        for t in q["pts"].as_array().into_iter().flatten() {
            am.impor_titik(t[1].as_str().unwrap().as_bytes(), t[0].as_str().unwrap(), true, t[2] == "ptsR").unwrap();
        }
        am.data.poligon.iter_mut().enumerate().for_each(|(i, x)| x.id = format!("p{i}"));
        for (i, p) in q["pol"].as_array().into_iter().flatten().enumerate() {
            let t: Vec<[f64; 3]> = p["p"].as_array().unwrap().iter().map(|q| [angka(&q[0]), angka(&q[1]), f64::NAN]).collect();
            let nama = p["n"].as_str().map_or(format!("P{i}"), String::from);
            am.tambah(&t, &nama, &Bawaan::default(), b, format!("q{i}")).unwrap();
        }
        let ubah = |am: &mut AsMined, k: &str| {
            for e in q[k].as_array().into_iter().flatten() {
                let i = e[0].as_u64().unwrap() as usize;
                let mut v = am.data.poligon[i].ke();
                v.as_object_mut().unwrap().extend(e[1].as_object().unwrap().clone());
                am.data.poligon[i] = bm_core::asmined::Poligon::dari(&v).unwrap();
            }
        };
        ubah(&mut am, "ed");
        if q["kelas"] == true {
            let k = &h["kelas"];
            assert_eq!(json!(impor::kelas_model(m, &am.par.attr).is_some()), json!(!k[0].is_null()), "{ket}");
            assert_eq!(json!(impor::pakai_kelas_model(m, &am.par.attr, &mut am.reg, &mut am.data)), k[1], "{ket}");
        }
        let catat = |am: &AsMined| {
            let mut u = u.clone();
            am.catat(&mut u);
            json!({"am": u.lain()["am"], "amData": u.lain()["amData"]})
        };
        sama(&format!("{ket} sebelum"), &rapikan(&catat(&am)), &rapikan(&h["sblm"]));

        // ---- hitung
        let kisi = Kisi::baru(m);
        let mesh: Vec<std::sync::Arc<Mesh>> = q["dtm"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|d| {
                let v: Vec<f64> = d["v"].as_array().unwrap().iter().map(angka).collect();
                let t: Vec<u32> = d["t"].as_array().unwrap().iter().map(|v| v.as_u64().unwrap() as u32).collect();
                std::sync::Arc::new(Mesh { nama: d["n"].as_str().unwrap().into(), v: v.chunks(3).map(|c| [c[0], c[1], c[2]]).collect(), t: t.chunks(3).map(|c| [c[0], c[1], c[2]]).collect(), buang: 0 })
            })
            .collect();
        let bahan = Bahan { m, u: &u, zix: ks.zix.as_ref(), kisi, sampel: &sampel, surpac: s.surpac, mesh: &mesh };
        let mut hasil: Vec<Hasil> = vec![];
        let jalan = |am: &mut AsMined, hasil: &mut Vec<Hasil>, k: &Value| {
            let b = [angka(&k["b"][0]), angka(&k["b"][1])];
            let lama = hasil.iter().find(|h| h.b == b).cloned();
            match hitung::hitung(am, &bahan, b, lama.as_ref(), jam) {
                Ok(r) => {
                    periksa_hitungan(&format!("{ket} {b:?}"), &r, k, am);
                    pasang(hasil, r);
                }
                Err(e) => assert!(k["r"].is_null(), "{ket}: {e}"),
            }
        };
        h["run"].as_array().unwrap().iter().for_each(|k| jalan(&mut am, &mut hasil, k));
        // benda 3D memuat tepat volume yang dihitung
        for r in &hasil {
            let l = blok3d::prisma(&am, kisi, std::slice::from_ref(r), s.surpac, &mesh);
            let v: f64 = l.iter().map(|p| bm_core::poligon::luas(&p.q) * (p.atas - p.bawah)).sum();
            assert!((v - r.jum.vol).abs() <= 1e-6 * v.max(1.0), "{ket} {:?}: volume 3D {v}, hitungan {}", r.b, r.jum.vol);
        }

        // ---- perubahan sesudahnya
        ubah(&mut am, "ed2");
        let (u, s, tata) = setelan(&q, m, q.get("u2"), Some(&catat(&am)));
        if let Some(r) = q.get("reg2").or_else(|| q["kunci"].get("reg")) {
            let mut v = catat(&am);
            v["am"]["reg"].as_object_mut().unwrap().extend(r.as_object().unwrap().clone());
            // kunci laporan dibuat lebih dulu, dengan setelan register lama
            if q.get("kunci").is_none() {
                am = AsMined::dari(&setelan(&q, m, None, Some(&v)).0, m, "", "2025-12-24");
            }
        }
        let bangku = {
            let l = h["run"].as_array().unwrap().iter().chain(h["run2"].as_array().into_iter().flatten()).next_back().unwrap();
            [angka(&l["b"][0]), angka(&l["b"][1])]
        };
        macro_rules! konteks {
            ($am:expr) => {
                Konteks { am: $am, m, u: &u, s: &s, zona: ZONA, mesh: &mesh, hasil: &hasil, sampel: &sampel, kisi, jam }
            };
        }
        let saring = |f: &Value| {
            let t = |k: &str| f[k].as_str().unwrap_or("").to_string();
            let p = match f["mode"].as_str() {
                Some("minggu") => Periode::Mingguan,
                Some("bulan") => Periode::Bulanan,
                Some("rentang") => Periode::Rentang,
                _ => Periode::Harian,
            };
            Saring { periode: p, tanggal: t("date"), sampai: t("date2"), shift: t("shift") }
        };
        if let Some(k) = q.get("kunci") {
            let f = saring(&k["f"]);
            let l: Vec<_> = konteks!(&am).register(&f).iter().map(|i| (i.x.hari_shift(), i.x.id.clone(), i.ton)).collect();
            am.kunci_laporan(&f, &l, k["via"].as_str().unwrap(), jam);
            let beku = konteks!(&am).perlu_beku();
            am.bekukan(beku);
            sama(&format!("{ket} kunci"), &am.data.ke()["lock"], &h["kunci"]);
            for (k, v) in k["reg"].as_object().into_iter().flatten() {
                match k.as_str() {
                    "date" => am.reg.tanggal = v.as_str().unwrap().into(),
                    "shift" => am.reg.shift = v.as_str().unwrap().into(),
                    "tpl" => am.reg.templat = v.as_str().unwrap().into(),
                    _ => unreachable!(),
                }
            }
            for (i, p) in k["pol"].as_array().into_iter().flatten().enumerate() {
                let t: Vec<[f64; 3]> = p.as_array().unwrap().iter().map(|q| [angka(&q[0]), angka(&q[1]), f64::NAN]).collect();
                let j = am.tambah(&t, &format!("T{i}"), &Bawaan::default(), bangku, "sementara".into()).unwrap();
                let l = am.tampalan(j);
                if !l.is_empty() {
                    let oleh: Vec<usize> = l.iter().map(|q| q.0).collect();
                    if am.kurangi(j, &oleh, &mut || "sementara".into()).is_none() {
                        am.data.poligon[j].tampal = format!("{} m² dengan poligon terkunci", js::ribuan_id(l.iter().map(|q| q.1).sum(), 1));
                    }
                }
                am.data.poligon.iter_mut().enumerate().filter(|(_, x)| x.id == "sementara").for_each(|(j, x)| x.id = format!("t{j}"));
            }
            sama(&format!("{ket} tampal"), &rapikan(&json!({"amData": {"bnd": am.data.ke()["bnd"]}})), &rapikan(&json!({"amData": {"bnd": h["kunci_pol"]}})));
            let bahan = Bahan { m, u: &u, zix: ks.zix.as_ref(), kisi, sampel: &sampel, surpac: s.surpac, mesh: &mesh };
            for k in h["run2"].as_array().unwrap() {
                let b = [angka(&k["b"][0]), angka(&k["b"][1])];
                let r = hitung::hitung(&mut am, &bahan, b, hasil.iter().find(|h| h.b == b), jam).unwrap();
                periksa_hitungan(&format!("{ket} ulang {b:?}"), &r, k, &am);
                pasang(&mut hasil, r);
            }
        }
        sama(&format!("{ket} sesudah"), &rapikan(&catat(&am)), &rapikan(&h["sesudah"]));

        // ---- register dan ekspor
        let k = konteks!(&am);
        for (i, x) in k.semua().iter().zip(h["info"].as_array().unwrap()) {
            let t = format!("{ket} info {}", i.x.id);
            assert_eq!(json!([i.kode, i.ore, i.tujuan, i.lokasi, i.no, i.warna, i.jenis, i.kembar, i.lama, i.terkunci, i.susulan]),
                json!([x["code"], x["ore"], x["dest"], x["lok"], x["sid"], x["col"], x["jenis"], x["dup"].as_bool().unwrap_or(false), x["stale"].as_bool().unwrap_or(false), x["lk"].as_bool().unwrap_or(false), x["lkBaru"].as_bool().unwrap_or(false)]), "{t}: {x}");
            for (n, a) in [("ton", i.ton), ("bcm", i.bcm), ("dens", i.dens), ("area", i.luas), ("gA", i.ga), ("gO", i.go), ("tM", i.ton_model)] {
                assert!(dekat(a, angka(&x[n])), "{t} {n}: {a} / {}", x[n]);
            }
        }
        let f = saring(&q["f"]);
        for (e, b) in h["ek"].as_object().into_iter().flatten() {
            let ket = format!("{ket} {e}");
            ekspor += 1;
            let l = k.register(&f);
            let satu = |v: Option<bm_core::ekspor::Hasil>| v.into_iter().collect::<Vec<_>>();
            let a = match e.as_str() {
                "tempel" => {
                    assert_eq!(k.register_tempel(&l), b.as_str().unwrap(), "{ket}");
                    continue;
                }
                "reg" => vec![k.register_csv(&l)],
                "str" => k.str(),
                "dxf" => satu(k.dxf()),
                "audit" => satu(k.audit_csv()),
                "rekon" => vec![k.rekon_csv()],
                "sel" => vec![k.sel_csv()],
                "gab" => satu(k.gabungan_csv()),
                "pdf" => vec![cetak::report(&k, &tata.perusahaan)],
                "mdl" => satu(k.mdl()),
                "lapor" => vec![k.laporan_csv(&f)],
                "lay" => {
                    let semua = am.reg.ke()["lyAll"] == true;
                    let eb = BahanEkspor { m, u: &u, s: &s, zix: ks.zix.as_ref(), l: &[], off: [0.0; 2], zona: ZONA };
                    let kosong: [Vec<P2>; 0] = [];
                    let ba = BahanLembar { e: eb, t: &tata, b: bangku, topo: &kosong, pit: &kosong, bor: &[], orto: None, sumber: lembar::sumber(&m.nama, &json!({"spNama": {"topo": ["SIM_topo_xyz.csv"]}})), jam };
                    match lembar::susun_asmined(&ba, &lembar::AsMined { k, semua }) {
                        Ok(p) => vec![(cetak::nama_layout(&k, semua, bangku), lembar::pdf(&p, ZONA))],
                        Err(_) => vec![],
                    }
                }
                e => panic!("{e}"),
            };
            sama_berkas(&ket, &a, b);
        }
        for (p, b) in q["prd"].as_array().into_iter().flatten().zip(h["prd"].as_array().into_iter().flatten()) {
            let t = |k: &str| p[k].as_str().unwrap_or("");
            let kind = [("minggu", Rentang::Minggu), ("minggu_lalu", Rentang::MingguLalu), ("bulan_lalu", Rentang::BulanLalu), ("kustom", Rentang::Kustom)].into_iter().find(|r| r.0 == t("kind")).map_or(Rentang::Bulan, |r| r.1);
            let a = AturPeriode {
                rentang: kind,
                dari: t("from").into(),
                sampai: t("to").into(),
                grup: Grup::SEMUA.iter().find(|g| g.1 == t("grp")).map_or(Grup::Tanggal, |g| g.0),
                banding: p["prev"] != false,
                target: p["tgt"].as_f64().or_else(|| p["tgt"].as_str().and_then(|t| t.parse().ok())),
                ..Default::default()
            };
            sama_berkas(&format!("{ket} periode {p}"), &[k.periode_csv(&k.periode_laporan(&a))], &json!([b]));
        }
    }
    assert!(ekspor > 60, "{ekspor}");
}

#[test]
fn geometri_nama_dan_urutan_sama_html() {
    let d = umum::json("asmined/geo_k.json");
    let h = &d["k"];
    let titik = |v: &Value| -> Vec<P2> { v.as_array().unwrap().iter().map(|p| [angka(&p[0]), angka(&p[1])]).collect() };
    for (i, q) in d["pas"].as_array().unwrap().iter().enumerate() {
        let (a, b) = (titik(&q[0]), titik(&q[1]));
        assert!(dekat(kunci::tampal(&a, &b), angka(&h["tampal"][i])), "tampal {i}");
        let s = kunci::selisih(&a, &b).map(|l| l.iter().map(|p| p.iter().map(|q| js::larik(q)).collect::<Vec<_>>()).collect::<Vec<_>>());
        assert_eq!(s.is_none(), h["beda"][i].is_null(), "beda {i}");
        sama(&format!("beda {i}"), &json!(s), &h["beda"][i]);
    }
    let t: Vec<&str> = d["teks"].as_array().unwrap().iter().map(|v| v.as_str().unwrap()).collect();
    for (i, a) in t.iter().enumerate() {
        for (j, b) in t.iter().enumerate() {
            assert_eq!(js::banding_lokal(a, b) as i64, h["lokal"][i][j].as_i64().unwrap(), "{a:?} / {b:?}");
        }
    }
    for (n, k) in d["nama"].as_array().unwrap().iter().zip(h["nama"].as_array().unwrap()) {
        let a = impor::dari_nama(n.as_str().unwrap());
        let b = a.b.unwrap_or([f64::NAN; 2]);
        sama(n.as_str().unwrap(), &json!({"top": js::nilai(b[0]), "bot": js::nilai(b[1]), "date": a.tanggal, "pit": a.pit}), k);
    }
    for (f, k) in d["rentang"].as_array().unwrap().iter().zip(h["rentang"].as_array().unwrap()) {
        let p = [("hari", Periode::Harian), ("minggu", Periode::Mingguan), ("bulan", Periode::Bulanan), ("rentang", Periode::Rentang)].into_iter().find(|p| p.0 == f["mode"]).unwrap().1;
        let s = Saring { periode: p, tanggal: f["date"].as_str().unwrap().into(), sampai: f["date2"].as_str().unwrap().into(), shift: String::new() };
        assert_eq!(json!(s.rentang()), *k, "{f}");
    }
}
