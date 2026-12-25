//! Solid Vein Aktual lawan HTML (`alat/rekam_vein.py`).
mod umum;
use bm_core::asmined::Titik;
use bm_core::mesh::Mesh;
use bm_core::pilih::Atur;
use bm_core::poligon::P2;
use bm_core::vein::{self, Hasil, Vein, geometri as g, laporan as l};
use serde_json::{Value, json};
use umum::angka;

const OFF: P2 = [305040.0, 9107050.0];
/// Jam beku perekam
const MS: i64 = 1766545445000;

fn p2(v: &Value) -> Vec<P2> {
    v.as_array().unwrap().iter().map(|q| [angka(&q[0]), angka(&q[1])]).collect()
}
/// Data project seperti `__sv` di perekam
fn data(kasus: &Value, pts: &Value) -> Vein {
    let per: Vec<Value> = kasus[1]
        .as_array()
        .unwrap()
        .iter()
        .enumerate()
        .map(|(i, p)| json!({"id": format!("p{i}"), "name": format!("W{} uji", i + 1), "from": if i > 0 { "2026-12-08" } else { "" }, "to": if i > 0 { "2026-12-14" } else { "" }, "polys": p, "par": kasus[2]}))
        .collect();
    let cur = format!("p{}", per.len() - 1);
    Vein::dari(Some(&json!({"per": per, "cur": cur, "filt": {}, "pts": pts, "lv": {"top": 236, "bot": 232}})), 4.0, 2.6)
}
fn titik() -> Value {
    umum::json("vein/bangun_k.json")["pts"].clone()
}
fn dekat(a: f64, b: f64, tol: f64, apa: &str) {
    assert!((a - b).abs() <= tol * b.abs().max(1.0) || (a.is_nan() && b.is_nan()), "{apa}: {a} lawan {b}");
}
fn teks(v: &Value) -> Vec<String> {
    v.as_array().into_iter().flatten().map(|t| t.as_str().unwrap().to_string()).collect()
}
/// `solid` = hasil boolean: volume dalam 0,01 %; selain itu harus sama persis
fn pulau(a: &[vein::Pulau], b: &Value, solid: bool, apa: &str) {
    let b = b.as_array().unwrap();
    assert_eq!(a.len(), b.len(), "{apa}: banyak pulau");
    for (a, b) in a.iter().zip(b) {
        let tol = if solid { 1e-4 } else { 1e-11 };
        dekat(a.vol, angka(&b["vol"]), tol, &format!("{apa} volume"));
        dekat(a.luas, angka(&b["area"]), tol, &format!("{apa} luas"));
        dekat(a.top, angka(&b["top"]), if solid { 1e-6 } else { 0.0 }, &format!("{apa} RL atas"));
        dekat(a.bot, angka(&b["bot"]), if solid { 1e-6 } else { 0.0 }, &format!("{apa} RL bawah"));
        let i = |k: &str| b[k].as_u64().unwrap() as usize;
        assert_eq!((a.n, a.n_poligon, a.n_flitch, a.tertutup), (i("n"), i("nPoly"), i("nLv"), b["closed"] == true), "{apa}");
        assert_eq!((a.terbuka, a.ganda), (i("open"), i("dup")), "{apa}: sisi");
        assert_eq!(a.poligon, teks(&b["polys"]), "{apa}: poligon");
        if !solid {
            assert_eq!(a.n_tri, i("nt"), "{apa}: segitiga");
        }
    }
}

#[test]
fn solid_sama_dengan_html() {
    let k = umum::json("vein/bangun_k.json");
    let mut n_gabung = 0;
    for c in k["kasus"].as_array().unwrap() {
        let nama = c["nama"].as_str().unwrap();
        let mut d = data(&json!([nama, c["per"], c["par"]]), &k["pts"]);
        let i = d.i_aktif().unwrap();
        d.periode[i].par.satukan = false;
        let r = match (vein::bangun(&d, i, OFF), c["r"]["galat"].as_str()) {
            (Err(e), Some(g)) => {
                assert_eq!(e, g);
                continue;
            }
            (r, g) => r.unwrap_or_else(|e| panic!("{nama}: {e} / {g:?}")),
        };
        let h = &c["r"];
        let html: Vec<[f64; 3]> = (0..h["x"].as_array().unwrap().len()).map(|i| ["x", "y", "z"].map(|k| angka(&h[k][i]))).collect();
        assert_eq!(r.v.len(), html.len(), "{nama}: banyak titik");
        for (i, (a, b)) in r.v.iter().zip(&html).enumerate() {
            (0..3).for_each(|k| dekat(a[k], b[k], 1e-11, &format!("{nama} titik {i}")));
        }
        for (a, b) in r.pulau.iter().zip(h["IS"].as_array().unwrap()) {
            let t: Vec<usize> = b["tri"].as_array().unwrap().iter().map(|v| v.as_u64().unwrap() as usize).collect();
            assert_eq!(a.tri.as_flattened(), t, "{nama}: segitiga pulau {}", a.n);
        }
        pulau(&r.pulau, &h["IS"], false, nama);
        assert_eq!((&r.awas, &r.info, r.n_tri as u64), (&teks(&h["warn"]), &teks(&h["info"]), h["nTri"].as_u64().unwrap()), "{nama}");
        assert_eq!(r.tampal.len(), h["ovl"].as_array().unwrap().len(), "{nama}: tampalan");
        for (a, b) in r.tampal.iter().zip(h["ovl"].as_array().unwrap()) {
            assert_eq!((a.a.as_str(), a.b.as_str(), a.top), (b["a"].as_str().unwrap(), b["b"].as_str().unwrap(), angka(&b["top"])), "{nama}");
            dekat(a.luas, angka(&b["area"]), 1e-11, nama);
            dekat(a.vol, angka(&b["vol"]), 1e-10, nama);
        }
        // pulau disatukan
        d.periode[i].par.satukan = true;
        let u = vein::bangun(&d, i, OFF).unwrap();
        let (a, b) = (u.uni.as_ref().unwrap(), &h["uni"]);
        let n = |k: &str| b[k].as_u64().unwrap() as usize;
        assert_eq!((a.masuk, a.keluar, a.gabung, a.serpih, a.gagal.len()), (n("nIn"), n("nOut"), n("nGab"), n("nSerpih"), b["gagal"].as_array().map_or(0, Vec::len)), "{nama}: penyatuan");
        dekat(a.vol_masuk, angka(&b["volIn"]), 1e-11, nama);
        dekat(a.vol, angka(&b["vol"]), 1e-4, nama);
        pulau(&u.pulau, &h["gab"], a.gabung > 0, &format!("{nama} disatukan"));
        assert!(!a.gagal.is_empty() || u.pulau.iter().all(|p| p.tertutup), "{nama}: solid hasil penyatuan harus tertutup");
        assert_eq!(u.awas, teks(&h["gabWarn"]), "{nama}");
        n_gabung += usize::from(a.vol < a.vol_masuk * 0.95);
    }
    assert!(n_gabung >= 2, "kunci harus memuat pulau yang benar-benar saling menembus");
}

fn model() -> bm_core::model::Model {
    umum::model_fiktif(&umum::b64(&umum::json("reporting/lapor_k.json")["d"]["mdl"]))
}
fn atur(m: &bm_core::model::Model, sg: &str) -> Atur {
    let mut u = Atur::bawaan(m);
    u.sg_kol = sg.into();
    u
}
fn isi_sama(a: &l::Isi, b: &Value, el: &[String], apa: &str) {
    assert_eq!(a.n as u64, b["n"].as_u64().unwrap(), "{apa}");
    dekat(a.vol, angka(&b["v"]), 1e-12, apa);
    dekat(a.ton, angka(&b["t"]), 1e-12, apa);
    for (k, e) in el.iter().enumerate() {
        dekat(a.kadar[k], b["g"].get(e).map_or(f64::NAN, |v| if v.is_null() { f64::NAN } else { angka(v) }), 1e-12, &format!("{apa} {e}"));
    }
}

#[test]
fn ekspor_dan_report_sama_dengan_html() {
    let (k, pts, m) = (umum::json("vein/hasil_k.json"), titik(), model());
    for h in k["hasil"].as_array().unwrap() {
        let q = &h["k"];
        let nama = q[0][0].as_str().unwrap();
        let d = data(&q[0], &pts);
        let i = d.i_aktif().unwrap();
        let r = vein::bangun(&d, i, OFF).unwrap();
        let p = &d.periode[i];
        let res = r.ringkas(bm_core::waktu::iso(MS));
        let u = atur(&m, q[2].as_str().unwrap_or(""));
        let rep = l::report(&d, i, &r, &m, &u, OFF, q[1].as_str().unwrap(), q[3].as_str().unwrap_or(""));
        let [a, b] = l::dtm(p, &r, OFF, MS);
        let berkas = [a, b, l::dxf(p, &r, OFF), l::csv(p, &res), rep.csv()];
        let gabung = r.uni.as_ref().unwrap().gabung > 0;
        for (a, b) in berkas.iter().zip(h["berkas"].as_array().unwrap()) {
            assert_eq!(a.0, b[0].as_str().unwrap(), "{nama}");
            // jaring hasil boolean boleh bernomor lain; volumenya diuji di atas
            if !gabung || a.0.starts_with("Report") {
                let t = String::from_utf8(a.1.clone()).unwrap();
                let b = b[1].as_str().unwrap();
                for (i, (x, y)) in t.lines().zip(b.lines()).enumerate() {
                    assert_eq!(x, y, "{nama} {} baris {}", a.0, i + 1);
                }
                assert_eq!(t.len(), b.len(), "{nama} {}", a.0);
            }
        }
        if !gabung {
            assert_eq!(serde_json::from_value::<Value>(h["res"]["info"].clone()).unwrap(), json!(res.info));
        }
        assert_eq!(rep.tsv(), h["tsv"].as_str().unwrap(), "{nama}");
        isi_sama(&rep.semua, &h["all"], &rep.elemen, nama);
        dekat(rep.vol_solid, angka(&h["volSolid"]), 1e-4, nama);
    }
}

#[test]
fn rekonsiliasi_sama_dengan_html() {
    let (k, b, m) = (umum::json("vein/hasil_k.json"), umum::json("vein/bangun_k.json"), model());
    let lapor = umum::json("reporting/lapor_k.json");
    let mesh = |n: &str| {
        let q = b["ore"].as_array().unwrap().iter().chain(lapor["d"]["muka"].as_array().unwrap()).find(|q| q[0] == n)?;
        let v = q[2].as_array().unwrap().iter().map(|p| [0, 1, 2].map(|k| angka(&p[k]))).collect();
        let t = q[3].as_array().unwrap().iter().map(|t| [0, 1, 2].map(|k| t[k].as_u64().unwrap() as u32)).collect();
        Some(Mesh { nama: n.into(), v, t, buang: 0 })
    };
    let (mut galat, mut n_bocor) = (0, 0);
    for h in k["rek"].as_array().unwrap() {
        let q = &h["k"];
        let mut d = data(&q["k"], &b["pts"]);
        let i = d.i_aktif().unwrap();
        d.periode[i].rek.lebar = angka(&q["buf"]);
        let model: Vec<Mesh> = teks(&q["mods"]).iter().filter_map(|n| mesh(n)).collect();
        let r = vein::bangun(&d, i, OFF).unwrap();
        let nama = format!("{} {}", q["k"][0], q["mods"]);
        if model.is_empty() {
            galat += 1;
            continue;
        }
        let o = l::rekonsiliasi(&d, i, &r, &model.iter().collect::<Vec<_>>(), &m, &atur(&m, ""), OFF, "", MS);
        if let Some(g) = h["galat"].as_str() {
            assert_eq!(o.unwrap_err(), g, "{nama}");
            galat += 1;
            continue;
        }
        let (o, tubuh) = o.unwrap();
        let w = &h["rek"];
        // Neraca volume: tergali + dilusi = aktual. Solid aktual yang poligonnya sengaja dibiarkan bertampalan menembus dirinya
        // sendiri; di situ HTML kehilangan sebagian irisan, jadi yang dipegang neracanya, bukan angka HTML.
        let html = |k: usize| angka(&w["part"][l::BAGIAN[k].kode]["vol"]);
        dekat(o.bagian[0].vol + o.bagian[1].vol, o.vol_a, 1e-6, &format!("{nama}: neraca"));
        let bocor = (angka(&w["volA"]) - html(0) - html(1)).max(0.0);
        if bocor > 1e-3 {
            eprintln!("{nama}: HTML kehilangan {bocor:.3} m³ dari irisan");
            n_bocor += 1;
        }
        dekat(o.vol_a, angka(&w["volA"]), 1e-6, &nama);
        dekat(o.vol_model, angka(&w["volMZ"]), 1e-4, &nama);
        for (k, (a, b)) in o.bagian.iter().zip(l::BAGIAN.map(|b| &w["part"][b.kode])).enumerate() {
            let apa = format!("{nama} bagian {k}");
            let tambah = if k == 0 { bocor } else { 0.0 };
            dekat(a.vol, angka(&b["vol"]) + tambah, 1e-4, &apa);
            dekat(a.ton, a.vol * d.periode[i].par.sg, 1e-12, &apa);
            assert_eq!(a.n as u64, b["n"].as_u64().unwrap(), "{apa}");
            let (x, y) = (a.blok.as_ref(), &b["bm"]);
            assert_eq!(x.map_or(0, |x| x.n) as u64, y["n"].as_u64().unwrap_or(0), "{apa}: blok");
            if let Some(x) = x.filter(|x| x.n > 0) {
                dekat(x.kadar, angka(&y["g"]), 1e-9, &apa);
                dekat(x.ton, angka(&y["t"]), 1e-9, &apa);
            }
            assert_eq!(l::dtm_bagian(&d.periode[i], k, &tubuh[k], MS).map(|f| f[0].0.clone()), h["nama"][k].as_str().map(String::from), "{apa}");
            for (m, _) in &tubuh[k].isi {
                let t: Vec<_> = m.t.iter().map(|t| t.map(|i| i as usize)).collect();
                assert_eq!(g::sisi_cacat(&t), [0, 0], "{apa}: harus tertutup");
            }
        }
        // ringkasannya bertahan lewat simpan dan buka project
        d.periode[i].hasil_rek = Some(o.clone());
        // lewat teks: kadar bagian tanpa blok adalah NaN
        assert_eq!(format!("{:?}", Vein::dari(Some(&d.ke()), 4.0, 2.6).periode[i].hasil_rek), format!("{:?}", Some(&o)));
        let (n, t) = o.csv(&d.periode[i]);
        assert_eq!(n, h["csv"][0].as_str().unwrap());
        let (t, h) = (String::from_utf8(t).unwrap(), h["csv"][1].as_str().unwrap());
        assert_eq!(t.lines().next(), h.lines().next());
        for (a, b) in t.lines().zip(h.lines()).skip(1) {
            let sel = |t: &str| t.trim_matches('"').split("\",\"").map(String::from).collect::<Vec<_>>();
            for (a, b) in sel(a).iter().zip(&sel(b)) {
                match (a.parse::<f64>(), b.parse::<f64>()) {
                    (Ok(a), Ok(b)) => dekat(a, b, if bocor > 1e-3 { 1e-3 } else { 1e-4 }, &nama),
                    _ => assert_eq!(a, b, "{nama}"),
                }
            }
        }
    }
    assert_eq!((galat, n_bocor), (2, 1));
}

#[test]
fn pembaca_dan_poligon_otomatis_sama_dengan_html() {
    let k = umum::json("vein/bantu_k.json");
    let w = &k["masuk"];
    for (t, h) in w["csv"].as_array().unwrap().iter().zip(k["csv"].as_array().unwrap()) {
        let a = vein::baca_csv(t.as_str().unwrap(), "f.csv");
        assert_eq!(a.len(), h.as_array().unwrap().len(), "{t}");
        for (a, b) in a.iter().zip(h.as_array().unwrap()) {
            let v = |k: &str| b[k].as_f64().unwrap_or(f64::NAN);
            ["x", "y", "z"].iter().enumerate().for_each(|(i, k)| dekat(a.p[i], v(k), 0.0, &format!("{t} {k}")));
            let s = |k: &str| b[k].as_str().unwrap_or("").to_string();
            assert_eq!((a.id.clone(), a.kode.clone()), (s("id"), s("c")), "{t}");
        }
    }
    for (n, h) in w["nama"].as_array().unwrap().iter().zip(k["fl"].as_array().unwrap()) {
        assert_eq!(vein::flitch_nama(n.as_str().unwrap()), h.is_object().then(|| [angka(&h["top"]), angka(&h["bot"])]), "{n}");
    }
    for ((q, u), j) in w["union"].as_array().unwrap().iter().zip(k["union"].as_array().unwrap()).zip(k["jarak"].as_array().unwrap()) {
        let (a, b) = (p2(&q[0]), p2(&q[1]));
        dekat(g::jarak(&a, &b), angka(j), 1e-12, "jarak");
        sama_bentuk(g::gabung(&a, &b).as_deref(), u, "gabung");
    }
    let mut d = data(&w["k"], &titik());
    for (a, h) in d.daftar_berkas().iter().zip(k["files"].as_array().unwrap()) {
        assert_eq!((a.nama.as_str(), a.n as u64), (h["c"].as_str().unwrap(), h["n"].as_u64().unwrap()));
        assert_eq!(a.z, h["z0"].as_f64().map(|z| [z, angka(&h["z1"])]));
        assert_eq!(a.b, h["top"].as_f64().map(|t| [t, angka(&h["bot"])]));
    }
    let lv: Vec<usize> = [(236.0, 2.0), (232.0, 2.0), (228.0, 0.5), (228.0, f64::NAN)].iter().map(|q| d.titik_flitch(q.0, q.1).len()).collect();
    assert_eq!(json!(lv), k["lv"]);
    let berkas: Vec<String> = teks(&w["file"]);
    let kosong = d.saring.clone();
    let saring = [json!({}), json!({"z0": "231", "z1": ""}), json!({"z0": "", "z1": "229.5"}), json!({"off": {&berkas[0]: 1}}), json!({"fl": {&berkas[2]: {"top": 236, "bot": 232}}})];
    let on: Vec<usize> = saring
        .iter()
        .map(|f| {
            d.saring = Vein::dari(Some(&json!({"filt": f})), 4.0, 2.6).saring;
            d.titik_layar(Some([236.0, 232.0])).len()
        })
        .collect();
    assert_eq!(json!(on), k["on"]);
    d.saring = kosong;
    for (sisi, h) in [6.0, 9.0, 12.0, 30.0].iter().zip(k["garis"].as_array().unwrap()) {
        for (f, h) in berkas.iter().zip(h.as_array().unwrap()) {
            let q: Vec<P2> = d.titik.iter().filter(|q| q.berkas == *f).map(|q| [q.p[0] - OFF[0], q.p[1] - OFF[1]]).collect();
            let a = g::garis_luar(&q, *sisi);
            assert_eq!(a.len(), h.as_array().unwrap().len(), "garis luar {f} {sisi}");
            a.iter().zip(h.as_array().unwrap()).for_each(|(a, h)| sama_bentuk(Some(a), h, "garis luar"));
        }
    }
    let mut no = 0;
    let mut id = || {
        no += 1;
        format!("q{no}")
    };
    let cek = |d: &Vein, h: &Value| {
        let (a, h) = (&d.periode[0].poligon, h["polys"].as_array().unwrap());
        assert_eq!(a.len(), h.len());
        for (a, h) in a.iter().zip(h) {
            assert_eq!((a.b, a.sumber.as_str(), a.nama.as_str()), ([angka(&h["top"]), angka(&h["bot"])], h["src"].as_str().unwrap(), h["name"].as_str().unwrap()));
            sama_bentuk(Some(&a.p), &h["pts"], &a.nama);
        }
        assert_eq!(d.ke()["per"][0]["polys"].as_array().unwrap().iter().map(|p| &p["key"]).collect::<Vec<_>>(), h.iter().map(|p| &p["key"]).collect::<Vec<_>>());
    };
    d.periode[0].poligon.clear();
    assert_eq!(d.garis_luar_otomatis(OFF, &mut id), (3, 2, 1), "{}", k["auto"]["msg"]);
    cek(&d, &k["auto"]);
    let atap: Vec<Titik> = d.titik.clone();
    let n = [false, true].map(|semua| {
        d.periode[0].poligon.clear();
        let n = d.dari_titik_atap(&atap, Some([236.0, 232.0]), semua, OFF, &mut id);
        cek(&d, &k["atap"][usize::from(semua)]);
        n
    });
    println!("{n:?} {} {}", k["atap"][0]["msg"], k["atap"][1]["msg"]);
    let am: Vec<(Vec<P2>, [f64; 2], String)> = w["am"].as_array().unwrap().iter().filter(|q| q["on"] == true).map(|q| (p2(&q["pts"]), [angka(&q["top"]), angka(&q["bot"])], q["name"].as_str().unwrap_or("").into())).collect();
    for (i, semua) in [false, true, true].into_iter().enumerate() {
        if i < 2 {
            d.periode[0].poligon.clear();
        }
        let n = d.dari_asmined(am.iter().filter(|q| semua || q.1[0] == 236.0).map(|q| (&q.0[..], q.1, &q.2[..])), OFF, &mut id);
        assert_eq!(n, [[1, 0], [2, 0], [0, 2]][i]);
        cek(&d, &k["am"][i]);
    }
}
fn sama_bentuk(a: Option<&[P2]>, h: &Value, apa: &str) {
    let Some(a) = a else { return assert!(h.is_null(), "{apa}: HTML memberi bentuk") };
    let h = p2(h);
    assert_eq!(a.len(), h.len(), "{apa}");
    a.iter().zip(&h).for_each(|(a, b)| (0..2).for_each(|k| dekat(a[k], b[k], 1e-11, apa)));
}

#[test]
fn project_html_dibaca_dan_ditulis_utuh() {
    let k = umum::json("vein/hasil_k.json");
    for h in k["hasil"].as_array().unwrap() {
        let v = json!({"per": [{"id": "p0", "name": "W1", "from": "", "to": "", "polys": h["k"][0][1][0], "par": {"dmax": 3, "aEdge": 12, "zMode": "idw", "rIdw": 6, "zTol": 2, "capPts": true, "method": "min", "sg": 2.6, "reg": true, "snap": true, "gab": true, "kum": false, "uni": true, "asing": 7},
            "res": h["res"], "stale": true, "rek": {"mods": ["ore_a"], "buf": 1.5, "show": {"tg": true, "dil": false, "loss": true}}, "rekRes": null, "asing": "x"}], "cur": "p0",
            "filt": {"off": {"a.csv": 1}, "fl": {"b.csv": {"top": "236", "bot": ""}}, "z0": "231.5", "z1": ""}, "pts": [], "lv": {"top": 236, "bot": 232}, "asing": [1]});
        let d = Vein::dari(Some(&v), 4.0, 2.6);
        assert_eq!(d.periode[0].hasil.as_ref().map(Hasil::volume), Some(h["res"]["IS"].as_array().unwrap().iter().fold(0.0, |s, p| s + angka(&p["vol"]))));
        assert_eq!(d.saring.z, [Some(231.5), None]);
        assert_eq!(d.periode[0].rek.tampak, [true, false, true]);
        let t = d.ke();
        assert_eq!(Vein::dari(Some(&t), 4.0, 2.6), d);
        assert_eq!(t["per"][0]["res"]["IS"], h["res"]["IS"]);
        for (a, b) in [(&t["asing"], &v["asing"]), (&t["per"][0]["asing"], &v["per"][0]["asing"]), (&t["per"][0]["par"], &v["per"][0]["par"]), (&t["per"][0]["rek"], &v["per"][0]["rek"]), (&t["lv"], &v["lv"]), (&t["filt"]["off"], &v["filt"]["off"])] {
            assert_eq!(a, b);
        }
    }
    assert!(Vein::dari(None, 4.0, 2.6).kosong());
}

// ---------- kasus yang nilainya diketahui tanpa HTML ----------
fn kotak(x: f64, y: f64, s: f64) -> Vec<P2> {
    vec![[x, y], [x + s, y], [x + s, y + s], [x, y + s]]
}
/// Poligon (bentuk, [atas, bawah]) dan titik atap dari berkas ber-RL 110–105
fn buat(l: &[(Vec<P2>, [f64; 2])], titik: &[[f64; 3]]) -> Vein {
    let mut v = Vein::default();
    v.tambah_periode("Uji", "u".into(), 5.0, 2.5);
    for (i, (p, b)) in l.iter().enumerate() {
        assert!(v.periode[0].tambah(p, *b, "digit", format!("V{i}"), format!("p{i}")));
    }
    if !titik.is_empty() {
        let t: String = titik.iter().enumerate().map(|(i, q)| format!("{i},{},{},{},A\n", q[0], q[1], q[2])).collect();
        v.impor(format!("ID,X,Y,Z,KODE\n{t}").as_bytes(), "atap_110_105.csv", false).unwrap();
        assert_eq!(v.flitch_berkas("atap_110_105.csv"), Some([110.0, 105.0]));
    }
    let q = &mut v.periode[0].par;
    (q.jarak, q.atap_titik) = (5.0, false);
    v
}
#[test]
fn sudut_di_titik_pickup_memakai_z_titik_itu() {
    let z = [110.5, 111.0, 109.0, 112.25];
    let k = kotak(0.0, 0.0, 4.0);
    let t: Vec<[f64; 3]> = k.iter().zip(z).map(|(p, z)| [p[0], p[1], z]).collect();
    let mut v = buat(&[(k.clone(), [110.0, 105.0])], &t);
    v.periode[0].par.z = vein::ZAtap::Idw;
    let g = vein::bangun(&v, 0, [0.0, 0.0]).unwrap();
    for q in &t {
        assert!(g.v.iter().any(|p| (p[0] - q[0]).abs() < 1e-9 && (p[1] - q[1]).abs() < 1e-9 && p[2] == q[2]), "{q:?} {:?}", g.v);
    }
}
#[test]
fn atap_di_bawah_lantai_tetap_bervolume_positif() {
    let k = kotak(0.0, 0.0, 10.0);
    let t: Vec<[f64; 3]> = k.iter().map(|p| [p[0], p[1], 103.0]).collect();
    let v = buat(&[(k, [110.0, 105.0])], &t);
    let g = vein::bangun(&v, 0, [0.0, 0.0]).unwrap();
    dekat(g.volume(), 200.0, 1e-6, "volume");
    // segitiganya ikut dibalik: normal keluar, volume bertandanya positif
    let s: f64 = g.pulau[0].tri.iter().map(|t| t.map(|i| g.v[i as usize])).map(|[a, b, c]| (a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0]) + a[2] * (b[0] * c[1] - b[1] * c[0])) / 6.0).sum();
    dekat(s, 200.0, 1e-6, "volume bertanda");
}
#[test]
fn jarak_sambung_membatasi_pasangan_flitch() {
    for (geser, n) in [(4.0, 1), (6.0, 2)] {
        let v = buat(&[(kotak(0.0, 0.0, 10.0), [110.0, 105.0]), (kotak(10.0 + geser, 0.0, 10.0), [105.0, 100.0])], &[]);
        assert_eq!(vein::bangun(&v, 0, [0.0, 0.0]).unwrap().pulau.len(), n, "celah {geser} m, batas 5 m");
    }
}
