//! Paritas flitch, dig block, tonase, flag, tujuan, dan ekspor dengan HTML (kunci: alat/rekam_flitch.py).
mod umum;
use bm_core::bmcsv::{self, Tabel};
use bm_core::digblock::otomatis;
use bm_core::flitch::{Isi, Komposit, periksa, tengah};
use bm_core::model::Model;
use bm_core::pilih::{Atur, IndeksZ};
use bm_core::poligon::{self, Label, P2, Topeng};
use bm_core::setelan::Setelan;
use bm_core::strdb::{self, Garis};
use bm_core::tonase::{Cincin, Hitung, Tonase, butir};
use bm_core::waktu::basis36;
use serde_json::{Value, json};
use std::collections::HashSet;

fn hash(b: impl IntoIterator<Item = u8>) -> String {
    b.into_iter().fold(0xcbf29ce484222325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100000001b3)).to_string()
}
fn hash_f(v: &[f32]) -> String {
    hash(v.iter().flat_map(|v| if v.is_nan() { -999f32 } else { *v }.to_le_bytes()))
}
fn p2(v: &Value) -> Vec<P2> {
    v.as_array().unwrap().iter().map(|q| [umum::angka(&q[0]), umum::angka(&q[1])]).collect()
}
#[track_caller]
fn titik(ket: &str, a: &[P2], k: &Value) {
    let k = p2(k);
    assert_eq!(a.len(), k.len(), "{ket}: banyak titik {a:?} ≠ {k:?}");
    for (a, b) in a.iter().zip(&k) {
        assert!(a == b, "{ket}: {a:?} ≠ {b:?}");
    }
}
#[track_caller]
fn angka(ket: &str, a: f64, k: &Value) {
    let b = if k.is_null() { f64::NAN } else { umum::angka(k) };
    assert!(a == b || (a.is_nan() && b.is_nan()) || (a - b).abs() <= 1e-12 * b.abs(), "{ket}: {a} ≠ {b}");
}
fn off() -> P2 {
    let o = &umum::json("flitch/komposit_k.json")["off"];
    [o[0].as_f64().unwrap(), o[1].as_f64().unwrap()]
}
const ZONA: &str = "VeinA_Simulasi";
fn model(nama: &str) -> Model {
    let k = umum::json("flitch/komposit_k.json");
    let t = Tabel::baca(k["model"][nama]["csv"].as_str().unwrap().as_bytes(), &format!("{nama}.csv")).unwrap();
    let mut m = bmcsv::bangun(&t, &bmcsv::Atur::bawaan(&t)).unwrap();
    m.nama = nama.into();
    m
}
/// Setelan HTML: isian `u` di setelan block model dan `l` di setelan flitch, sisanya bawaan
fn atur(m: &Model, k: &Value) -> (Atur, Setelan) {
    let mut v = Atur::bawaan(m).ke_json();
    v.as_object_mut().unwrap().extend(k["u"].as_object().unwrap().clone());
    let mut l = json!({"date": "261224"});
    l.as_object_mut().unwrap().extend(k["l"].as_object().unwrap().clone());
    v["lay"] = l;
    let mut u = Atur::dari_json(&v, m);
    u.siapkan(m);
    let s = Setelan::dari(&u, m);
    // simpan → buka tidak mengubah apa pun
    s.catat(&mut u);
    let u2 = Atur::dari_json(&u.ke_json(), m);
    assert_eq!(Setelan::dari(&u2, m), s);
    (u, s)
}

#[test]
fn geometri_sama_html() {
    let v = umum::json("flitch/geometri_k.json");
    let (g, k) = (&v["g"], &v["k"]);
    let l = |v: &Value| v.as_array().unwrap().clone();
    let f = |v: &Value| umum::angka(v);
    for (i, p) in l(&g["poly"]).iter().enumerate() {
        let p = p2(p);
        for (j, d) in l(&g["d"]).iter().enumerate() {
            let (a, b) = (poligon::geser(&p, f(d)), &k["off"][i][j]);
            assert_eq!(a.is_none(), b.is_null(), "geser {i} {j}");
            if let Some(a) = a {
                titik(&format!("geser {i} {j}"), &a, b);
            }
        }
        for (j, r) in l(&g["kotak"]).iter().enumerate() {
            assert_eq!(poligon::potong(&p, [f(&r[0]), f(&r[1]), f(&r[2]), f(&r[3])]), f(&k["clip"][i][j]), "potong {i} {j}");
        }
        for (j, q) in l(&g["titik"]).iter().enumerate() {
            let (x, y) = (f(&q[0]), f(&q[1]));
            assert_eq!(json!([poligon::dalam(&p, x, y), poligon::di_garis(&p, x, y)]), k["dalam"][i][j], "dalam {i} {j}");
        }
        angka(&format!("lebar {i}"), poligon::lebar_min(&p), &k["lebar"][i]);
    }
    for (i, p) in l(&g["silang"]).iter().enumerate() {
        assert_eq!(json!(poligon::potong_sendiri(&p2(p))), k["silang"][i], "silang {i}");
    }
    for (i, p) in l(&g["garis"]).iter().enumerate() {
        for (j, t) in l(&g["tol"]).iter().enumerate() {
            titik(&format!("sederhana {i} {j}"), &poligon::sederhana(&p2(p), f(t)), &k["dp"][i][j]);
        }
    }
    for (i, p) in l(&g["kisi"]).iter().enumerate() {
        for (j, q) in l(&g["lm"]).iter().enumerate() {
            titik(&format!("haluskan {i} {j}"), &poligon::haluskan(&p2(p), f(&q[0]), f(&q[1])), &k["cham"][i][j]);
        }
    }
    for (i, g) in l(&g["grid"]).iter().enumerate() {
        let k = &k["morf"][i];
        let t = Topeng { w: g["w"].as_u64().unwrap() as usize, h: g["h"].as_u64().unwrap() as usize, m: l(&g["m"]).iter().map(|m| m.as_u64().unwrap() as u8).collect() };
        let h = |t: &Topeng| hash(t.m.iter().copied());
        for (j, n) in [2, 3, 4].into_iter().enumerate() {
            assert_eq!(h(&t.perluas(n)), k["dil"][j], "perluas {i} {n}");
            assert_eq!(h(&t.susutkan(n)), k["ero"][j], "susutkan {i} {n}");
        }
        let (a, n) = t.isi_lubang();
        assert_eq!(json!([n, h(&a)]), k["isi"], "isi {i}");
        let mut a = t.clone();
        let n = a.buang_kecil(4.0);
        assert_eq!(json!([n, h(&a)]), k["kecil"], "kecil {i}");
        for (j, n) in [2, 3].into_iter().enumerate() {
            for (c, luas) in [true, false].into_iter().enumerate() {
                let (a, s) = t.lebar_min(n, luas);
                assert_eq!(json!([s, h(&a)]), k["lebar"][j][c], "lebar {i} {n} {luas}");
            }
        }
        let mut lb = Label::baru(t.w, t.h);
        lb.tambah(&t, 1, 1.0);
        for (j, lm) in [0.0, 3.0].into_iter().enumerate() {
            let k = &k["topo"][j];
            assert_eq!(hash(lb.sel.iter().flat_map(|v| v.to_le_bytes())), k["lab"], "label {i}");
            let r = poligon::topologi(&lb, 1.0, lm, 0.0);
            assert_eq!(r.len(), l(&k["r"]).len(), "topologi {i} {lm}");
            for (n, (a, b)) in r.iter().zip(l(&k["r"])).enumerate() {
                titik(&format!("topologi {i} {lm} {n}"), &a.p, &b["p"]);
                assert_eq!(json!([a.kelas, a.lubang]), json!([b["c"], b["hole"]]));
                assert_eq!(a.luas, f(&b["a"]));
            }
        }
        let ada = |x: i64, y: i64| x >= 0 && y >= 0 && x < t.w as i64 && y < t.h as i64 && t.m[y as usize * t.w + x as usize] != 0;
        let r = poligon::cincin(t.w, t.h, ada, &HashSet::new());
        let kunci: Vec<Value> = r.iter().map(|(p, a)| json!({"p": p, "a": a})).collect();
        assert_eq!(kunci.len(), l(&k["cincin"]).len());
        for (a, b) in r.iter().zip(l(&k["cincin"])) {
            titik(&format!("cincin {i}"), &a.0.iter().map(|p| [p[0] as f64, p[1] as f64]).collect::<Vec<_>>(), &b["p"]);
            assert_eq!(a.1, f(&b["a"]));
        }
    }
}

#[test]
fn komposit_sama_html() {
    let v = umum::json("flitch/komposit_k.json");
    for (nama, km) in v["model"].as_object().unwrap() {
        let m = model(nama);
        let z = IndeksZ::baru(&m);
        for (i, q) in km["komp"].as_array().unwrap().iter().enumerate() {
            let (k, ket) = (&q["k"], format!("{nama} {i}"));
            let (u, s) = atur(&m, q);
            let b = s.bangku([0.0, 1.0]);
            assert_eq!(json!(b), json!([umum::angka(&k["B"][0]), umum::angka(&k["B"][1])]), "{ket}: bangku");
            angka(&ket, tengah(b), &k["zs"]);
            let isi = Isi::baru(&m, z.as_ref(), b, s.komposit);
            assert_eq!(isi.idx, Isi::baru(&m, None, b, s.komposit).idx, "{ket}: tanpa indeks");
            assert_eq!(hash(isi.idx.iter().flat_map(|v| v.to_le_bytes())), k["idx"], "{ket}: blok");
            assert_eq!(hash_f(&isi.tebal), k["ov"], "{ket}: tebal");
            let c = Komposit::baru(&m, &u, isi).unwrap();
            assert_eq!(json!([c.x0, c.y0, c.s, c.w, c.h]), json!([umum::angka(&k["x0"]), umum::angka(&k["y0"]), umum::angka(&k["s"]), k["W"], k["H"]]), "{ket}");
            assert_eq!(json!([hash_f(&c.ct), hash_f(&c.cw)]), json!([k["CT"], k["CW"]]), "{ket}: CT CW");
            let num: Vec<String> = m.num.keys().map(|a| hash_f(&c.angka(a).unwrap())).collect();
            assert_eq!(json!(num), k["num"], "{ket}: angka");
            let kat: Vec<String> = m.kat.keys().map(|a| hash(c.kategori(a).unwrap().iter().flat_map(|v| v.to_le_bytes()))).collect();
            assert_eq!(json!(kat), k["cat"], "{ket}: kategori");
            assert_eq!(hash(c.kelas(&u).iter().flat_map(|v| v.to_le_bytes())), k["K"], "{ket}: kelas");
            let (p, st) = c.petak(&u);
            for (j, g) in k["g"].as_object().unwrap() {
                let a: Vec<[f64; 4]> = p.iter().filter(|p| p.kelas.to_string() == *j).map(|p| p.r).collect();
                let b: Vec<[f64; 4]> = g.as_array().unwrap().iter().map(|r| [0, 1, 2, 3].map(|i| umum::angka(&r[i]))).collect();
                assert_eq!(a, b, "{ket}: petak {j}");
            }
            assert_eq!(st.kelas.len(), k["st"].as_array().unwrap().len(), "{ket}");
            for (a, b) in st.kelas.iter().zip(k["st"].as_array().unwrap()) {
                assert_eq!(json!([a.kelas, a.n]), json!([b["k"], b["n"]]), "{ket}");
                angka(&ket, a.vol, &b["v"]);
                angka(&ket, a.ton, &b["t"]);
                for (e, n) in st.elemen.iter().enumerate() {
                    angka(&format!("{ket} {n}"), a.kadar(e), &b["el"][n]);
                }
            }
            let (d, kd) = (periksa(&m, &u, &s, b), &k["diag"]);
            assert_eq!(json!([d.kena, d.lolos, d.kategori, d.cutoff]), json!([kd["hit"], kd["pass"], kd["cat"], kd["cut"]]), "{ket}: periksa");
            angka(&ket, d.lo, &kd["lo"]);
            angka(&ket, d.hi, &kd["hi"]);
            angka(&ket, d.dekat.unwrap_or(f64::NAN), &kd["near"]);
            assert_eq!(u.utama(&m), k["sig"]);
            assert_eq!(json!(st.elemen), k["el"], "{ket}");
        }
    }
}

#[track_caller]
fn ton(ket: &str, h: &Hitung, a: Option<&Tonase>, k: &Value) {
    let Some(a) = a else { return assert!(k.is_null(), "{ket}") };
    assert_eq!(a.n as u64, k["n"], "{ket}: n");
    for (n, a) in [("v", a.vol), ("t", a.ton), ("a", a.luas_blok), ("grade", a.kadar), ("cov", a.cakupan), ("wA", a.waste_luas), ("wT", a.waste_ton)] {
        angka(&format!("{ket}: {n}"), a, &k[n]);
    }
    assert_eq!(json!(a.flag), k["af"], "{ket}: flag");
    assert_eq!(a.ganda, k["sulf"], "{ket}: ganda");
    assert_eq!(a.el.len(), k["el"].as_object().unwrap().len(), "{ket}: elemen");
    for (n, g, w) in &a.el {
        angka(&format!("{ket}: {n}"), *g, &k["el"][n]);
        angka(&format!("{ket}: berat {n}"), *w, &k["elw"][n]);
    }
    assert_eq!(h.teks_elemen(a, "  ·  "), k["teks"], "{ket}");
}

#[test]
fn tonase_sama_html() {
    for nama in ["kasar", "pecah", "tanpa_sg"] {
        let m = model(nama);
        let z = IndeksZ::baru(&m);
        for (i, q) in umum::json(&format!("flitch/ton_{nama}_k.json")).as_array().unwrap().iter().enumerate() {
            let (u, s) = atur(&m, q);
            let h = Hitung::baru(&m, &u, &s, z.as_ref(), s.bangku([0.0, 1.0]));
            for (j, p) in q["p"].as_array().unwrap().iter().enumerate() {
                let c = Cincin::baru(p2(&p["p"]));
                let x: Vec<Cincin> = p["x"].as_array().into_iter().flatten().map(|x| Cincin::baru(p2(x))).collect();
                let t = h.poligon(&c, &x.iter().collect::<Vec<_>>());
                ton(&format!("{nama} {i} {j}"), &h, t.as_ref(), &q["k"][j]["t"]);
                angka("luas", c.a, &q["k"][j]["area"]);
            }
        }
    }
}

/// `DBID`: awalan waktu tetap, nomor basis 36
fn pembuat_id() -> impl FnMut() -> String {
    let mut n = 0;
    move || {
        n += 1;
        format!("gloyw3v28{}", basis36(n - 1))
    }
}
/// Teks pesan HTML tanpa tag
fn polos(t: &str) -> String {
    let mut r = String::new();
    let mut tag = false;
    for c in t.chars() {
        match c {
            '<' => tag = true,
            '>' => tag = false,
            c if !tag => r.push(c),
            _ => {}
        }
    }
    [("&middot;", "·"), ("&sup2;", "²"), ("&ge;", "≥"), ("&ndash;", "–"), ("&lt;", "<"), ("&gt;", ">"), ("&amp;", "&")].iter().fold(r, |r, (a, b)| r.replace(a, b))
}
fn garis(ket: &str, l: &[Garis], k: &Value) {
    let k = k.as_array().unwrap();
    assert_eq!(l.len(), k.len(), "{ket}: banyak string");
    for (n, (a, b)) in l.iter().zip(k).enumerate() {
        let mut a = a.ke();
        a.as_object_mut().unwrap().remove("pl");
        let ta: Vec<[f64; 3]> = strdb::Garis::dari(&a).unwrap().titik;
        let tb: Vec<[f64; 3]> = b["pts"].as_array().unwrap().iter().map(|q| [0, 1, 2].map(|i| umum::angka(&q[i]))).collect();
        assert_eq!(ta.len(), tb.len(), "{ket} {n}: titik");
        ta.iter().zip(&tb).for_each(|(a, b)| assert!((0..3).all(|i| (a[i] - b[i]).abs() < 1e-9), "{ket} {n}: {a:?} ≠ {b:?}"));
        let (a, b) = (a.as_object_mut().unwrap(), b.as_object().unwrap());
        for k in a.keys().chain(b.keys()).filter(|k| *k != "pts") {
            let f = |v: Option<&Value>| v.map(|v| bm_core::json::tulis(&v.as_f64().map_or(v.clone(), |x| json!(x))));
            if k == "db" {
                for q in ["top", "bot", "zs"] {
                    angka(&format!("{ket} {n} {q}"), a["db"][q].as_f64().unwrap(), &b["db"][q]);
                }
            } else {
                assert_eq!(f(a.get(k)), f(b.get(k)), "{ket} {n}: {k}");
            }
        }
    }
}

#[test]
fn otomatis_sama_html() {
    let off = off();
    // pesan ore tanpa SG hanya ada di native
    let tanpa_sg = regex::Regex::new(r" · [0-9.]+ m³ blok ≥ [0-9.]+ ber-SG 0: tonasenya nol").unwrap();
    let (mut sama, mut beda) = (0, 0);
    for nama in ["kasar", "pecah", "tanpa_sg"] {
        let m = model(nama);
        let z = IndeksZ::baru(&m);
        for (i, q) in umum::json(&format!("flitch/auto_{nama}_k.json")).as_array().unwrap().iter().enumerate() {
            let (k, ket) = (&q["k"], format!("{nama} {i} {} {}", q["u"], q["l"]));
            let (u, s) = atur(&m, q);
            let h = Hitung::baru(&m, &u, &s, z.as_ref(), s.bangku([0.0, 1.0]));
            let mut l = strdb::dari_json(q.get("s"));
            let r = otomatis(&h, &mut l, off, ZONA, Value::Null, &mut pembuat_id());
            let pesan = r.map_or_else(|e| e, |r| r.pesan);
            let html = polos(k["msg"].as_str().unwrap());
            // sengaja berbeda (keputusan.rs): HTML meloloskan poligon < luas minimum, membuang kantong kelas tinggi yang kecil,
            // dan membulatkan luas minimum ke jumlah sel terdekat, bukan ke atas
            let sel = s.luas_min / (m.s0 * m.s0);
            let html_kecil = k["it"].as_array().unwrap().iter().any(|b| umum::angka(&b["area"]) < s.luas_min);
            let kantong = !s.satu_tubuh && (html.contains("kantong < luas min.") || (sel.round() < sel && tanpa_sg.replace(&pesan, "") != html.trim_end()));
            if html_kecil || kantong {
                for b in butir(&h, &l, off, ZONA) {
                    assert!(b.luas >= s.luas_min - 1e-6, "{ket}: {} m²", b.luas);
                }
                beda += 1;
                continue;
            }
            sama += 1;
            assert_eq!(tanpa_sg.replace(&pesan, ""), html.trim_end(), "{ket}");
            garis(&ket, &l, &k["s"]);
            let it = butir(&h, &l, off, ZONA);
            assert_eq!(it.len(), k["it"].as_array().unwrap().len(), "{ket}");
            for (a, b) in it.iter().zip(k["it"].as_array().unwrap()) {
                assert_eq!(json!([l[a.i].id, a.nama, a.tujuan, a.sarang]), json!([b["id"], b["name"], b["dest"], b["nest"]]), "{ket}");
                angka(&ket, a.luas, &b["area"]);
                ton(&ket, &h, a.ton.as_ref(), &b["ton"]);
            }
        }
    }
    assert_eq!((sama, beda), (112, 8));
}

fn teks_b64(v: &Value) -> Vec<u8> {
    use base64::Engine;
    base64::engine::general_purpose::STANDARD.decode(v.as_str().unwrap()).unwrap()
}
#[track_caller]
fn sama_berkas(ket: &str, a: &(String, Vec<u8>), k: &Value) {
    assert_eq!(a.0, k[0].as_str().unwrap(), "{ket}: nama");
    let b = teks_b64(&k[1]);
    if a.1 != b {
        let i = a.1.iter().zip(&b).position(|(a, b)| a != b).unwrap_or(a.1.len().min(b.len()));
        let p = |u: &[u8]| String::from_utf8_lossy(&u[i.saturating_sub(120).min(u.len())..(i + 80).min(u.len())]).into_owned();
        panic!("{ket}: beda di bita {i} ({} / {})\n--- native\n{}\n--- HTML\n{}", a.1.len(), b.len(), p(&a.1), p(&b));
    }
}
/// Waktu tengah hari pada tanggal kepala STR ("24-Dec-26")
fn tanggal(v: &Value) -> i64 {
    let t = String::from_utf8_lossy(&teks_b64(&v[1])).into_owned();
    let t = t.split(',').nth(1).unwrap().to_string();
    (0..36_500).map(|h| h * 86_400_000 + 43_200_000).find(|ms| bm_core::waktu::surpac(*ms) == t && *ms > 1_700_000_000_000).unwrap()
}

#[test]
fn ekspor_sama_html() {
    use bm_core::ekspor::{Bahan, Bentuk};
    use bm_core::warna;
    let m = model("kasar");
    let z = IndeksZ::baru(&m);
    for q in umum::json("flitch/ekspor_k.json").as_array().unwrap() {
        let (k, ket) = (&q["k"], q["n"].as_str().unwrap());
        let mut q = q.clone();
        if q["d"] == 1 {
            q["u"]["strD"] = json!(true);
        }
        let (u, mut s) = atur(&m, &q);
        let b = s.bangku([0.0, 1.0]);
        let ms = tanggal(&k["strt"]);
        let mut awal = k["awal"].clone();
        // perekam tidak menulis "pl"; bidang string tangan diambil dari masukannya
        for s in awal.as_array_mut().unwrap() {
            if let Some(p) = q["s"].as_array().and_then(|l| l.iter().find(|t| t["id"] == s["id"])) {
                s["pl"] = p["pl"].clone();
            }
        }
        let mut l = strdb::dari_json(Some(&awal));
        macro_rules! bh {
            () => {
                Bahan { m: &m, u: &u, s: &s, zix: z.as_ref(), l: &l, off: off(), zona: ZONA }
            };
        }
        // nomor yang dipakai dua warna dibereskan dulu, seperti jawaban OK di HTML
        let pakai = bh!().string_dig(b);
        warna::perbaiki(&mut s, &mut l, &pakai);
        let r = bh!().dig(b, Bentuk::StrTeks, ms);
        sama_berkas(&format!("{ket} strt"), &r[0], &k["strt"]);
        assert_eq!(r.len() == 2, k.get("strt_ssi").is_some(), "{ket}");
        if r.len() == 2 {
            sama_berkas(&format!("{ket} strt_ssi"), &r[1], &k["strt_ssi"]);
        }
        sama_berkas(&format!("{ket} dxf"), &bh!().dig(b, Bentuk::Dxf, ms)[0], &k["dxf"]);
        sama_berkas(&format!("{ket} strb"), &bh!().dig(b, Bentuk::StrBiner, ms)[0], &k["strb"]);
        let pakai: Vec<usize> = (0..l.len()).filter(|&i| l[i].tampil).collect();
        warna::perbaiki(&mut s, &mut l, &pakai);
        let r = bh!().string(Bentuk::StrTeks, ms);
        sama_berkas(&format!("{ket} dstr"), &r[0], &k["dstr"]);
        if r.len() == 2 {
            sama_berkas(&format!("{ket} dstr_ssi"), &r[1], &k["dstr_ssi"]);
        }
        sama_berkas(&format!("{ket} ddxf"), &bh!().string(Bentuk::Dxf, ms)[0], &k["ddxf"]);
        sama_berkas(&format!("{ket} audit"), &bh!().audit_csv(b).unwrap(), &k["lyAuditCsv"]);
        sama_berkas(&format!("{ket} rekap"), &bh!().rekap_csv(), &k["flCsvAll"]);
        sama_berkas(&format!("{ket} ringkasan"), &bh!().ringkasan_csv(b), &k["lyCsv"]);
        let p = bh!().periksa(None);
        let a: Vec<Value> = p.temuan.iter().map(|t| json!({"lv": if t.cegah { "CEGAH" } else { "PERIKSA" }, "fl": t.flitch, "nama": t.nama, "apa": t.apa, "saran": t.saran})).collect();
        let b: Vec<Value> = k["qc"].as_array().unwrap().iter().map(|t| { let mut t = t.clone(); t["apa"] = json!(polos(t["apa"].as_str().unwrap())); t }).collect();
        assert_eq!(a, b, "{ket}: periksa");
        assert_eq!(json!(l.iter().map(|s| (s.no, &s.warna)).collect::<Vec<_>>()), json!(k["s"].as_array().unwrap().iter().map(|s| (&s["no"], &s["col"])).collect::<Vec<_>>()), "{ket}: string");
        assert_eq!(json!(s.warna_nomor.iter().map(|(n, c)| (n.to_string(), json!(c))).collect::<serde_json::Map<_, _>>()), k["snc"], "{ket}: snc");
        if let Some(c) = k.get("qcCsv") {
            let (a, b) = (p.csv(&s, ms), String::from_utf8(teks_b64(&c[1])).unwrap());
            let isi = |t: &str| t.split_once("\r\n").unwrap().1.to_string();
            assert_eq!((a.0.as_str(), isi(std::str::from_utf8(&a.1).unwrap())), (c[0].as_str().unwrap(), isi(&b)), "{ket}: csv periksa");
        }
    }
}

#[test]
fn warna_nomor_sama_html() {
    use bm_core::warna::{self, Ssi};
    let v = umum::json("flitch/warna_k.json");
    let (q, k) = (&v["q"], &v["k"]);
    let g = warna::bawaan();
    assert_eq!(json!(g.palet()), k["pal"]);
    let w: Vec<&str> = q["w"].as_array().unwrap().iter().map(|w| w.as_str().unwrap()).collect();
    assert_eq!(json!(w.iter().map(|w| warna::aci(w)).collect::<Vec<_>>()), k["aci"]);
    let lain: Vec<(i64, String)> = q["lain"].as_array().unwrap().iter().map(|l| (l["n"].as_i64().unwrap(), l["c"].as_str().unwrap().into())).collect();
    assert_eq!(json!(w.iter().map(|w| g.nomor_untuk(w, &lain).map(|x| json!({"n": x.0, "c": x.1}))).collect::<Vec<_>>()), k["nomor"]);
    assert_eq!(json!([1, 5, 9, 10, 14, 17, 33, 99, 100, 250].map(|n| g.warna(n))), k["warna"]);
    for (t, k) in q["ssi"].as_array().unwrap().iter().zip(k["parse"].as_array().unwrap()) {
        let a = match warna::baca(t.as_str().unwrap()) {
            None => Value::Null,
            Some(Ssi::Rentang(b, w)) => json!({"kind": "range", "cuts": b, "cols": w}),
            Some(Ssi::Gaya(g)) => {
                json!({"kind": "styles", "def": g.bawaan, "ex": g.nomor.iter().map(|(n, w)| (n.to_string(), json!(w))).collect::<serde_json::Map<_, _>>(), "rg": g.rentang.iter().map(|r| json!({"a": r.0, "b": r.1, "s": r.2, "c": r.3})).collect::<Vec<_>>()})
            }
        };
        let k = bm_core::json::tulis(k);
        let a: Value = serde_json::from_str(&bm_core::json::tulis(&a)).unwrap();
        assert_eq!(a, serde_json::from_str::<Value>(&k).unwrap());
    }
    let m = model("kasar");
    for (q, k) in q["ubah"].as_array().unwrap().iter().zip(k["ubah"].as_array().unwrap()) {
        let mut x = q.clone();
        x["l"] = json!({});
        let (mut u, mut s) = atur(&m, &x);
        let mut l = strdb::dari_json(q.get("s"));
        for f in q["f"].as_array().unwrap() {
            let (n, i, b, v) = (f[0].as_str().unwrap(), &f[1], f[2].as_str(), &f[3]);
            let i2 = i.as_u64().unwrap_or(0) as usize;
            let c = || v.as_str().unwrap();
            let a = || bm_core::js::number(&v.as_str().map_or_else(|| v.to_string(), String::from)) as i64;
            match (n, b.unwrap()) {
                ("dbRSet", "c") => s.warna_kelas(i2, c()),
                ("dbRSet", "n") => s.nomor_kelas(i2, a()),
                ("dbRSet", "hi") => s.kelas[i2].hi = Some(a() as f64),
                ("dbSNset", "c") => s.warna_bahan(i.as_str().unwrap(), c()),
                ("dbSNset", "n") => s.nomor_bahan(i.as_str().unwrap(), a()),
                ("afSet", "col") => s.warna_flag(i2, c()),
                ("afSet", "sn") => s.nomor_flag(i2, Some(a())),
                ("dbStrSet", "col") => warna::ubah_warna(&mut s, &mut l, i2, c()),
                ("dbStrSet", "no") => warna::ubah_nomor(&mut s, &mut l, i2, a()),
                x => panic!("{x:?}"),
            }
            if n == "afSet" {
                bm_core::digblock::warnai_semua(&s, &mut l);
            }
        }
        let ket = q["f"].to_string();
        s.catat(&mut u);
        let o = u.ke_json();
        for b in ["rules", "sn", "af"] {
            let mut k = k[b].clone();
            // native selalu menulis nomor flag; HTML hanya bila diisi
            for q in k.as_array_mut().into_iter().flatten().filter(|_| b == "af") {
                q.as_object_mut().unwrap().entry("sn").or_insert(json!(""));
            }
            let n = |v: &Value| serde_json::from_str::<Value>(&bm_core::json::tulis(v)).unwrap();
            assert_eq!(n(&o[b]), n(&k), "{ket}: {b}");
        }
        assert_eq!(json!(s.daftar_nomor().iter().map(|(n, w)| (n.to_string(), json!(w))).collect::<serde_json::Map<_, _>>()), k["dig"], "{ket}: dig");
        assert_eq!(json!(l.iter().map(|s| (s.no, &s.warna)).collect::<Vec<_>>()), json!(k["s"].as_array().unwrap().iter().map(|s| (&s["no"], &s["col"])).collect::<Vec<_>>()), "{ket}: string");
    }
}
