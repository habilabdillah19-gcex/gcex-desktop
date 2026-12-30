//! Hitungan yang sengaja berbeda dari HTML. Disetujui pemilik 26 Des 2026: dig block pada model terotasi, poligon as-mined
//! bervolume nol, dan pulau vein yang tidak tertutup. Disetujui 30 Des 2026: luas minimum dig block otomatis ditegakkan dan
//! kantong kadar tinggi yang terlalu kecil turun ke kelas di bawahnya.
mod umum;
use bm_core::asmined::hitung::{self, Bahan as BahanAm, Kisi};
use bm_core::asmined::{AsMined, Bawaan, sampel};
use bm_core::bmcsv::{self, Tabel};
use bm_core::digblock::{otomatis, rentang};
use bm_core::ekspor::Bahan;
use bm_core::model::{Model, Rotasi};
use bm_core::pilih::{Atur, IndeksZ};
use bm_core::poligon::P2;
use bm_core::setelan::{Kelas, Setelan};
use bm_core::strdb::Garis;
use bm_core::tonase::{Butir, Cincin, Hitung, Tonase, butir};
use bm_core::vein::{self, Vein, laporan as l};
use serde_json::{Value, json};
use umum::angka;

const ZONA: &str = "VeinA_Simulasi";
/// arah sumbu X blok: serong, tegak lurus, dan nyaris tidak terotasi
const BEARING: [f64; 4] = [120.0, 47.5, 180.0, 90.5];

fn model(nama: &str) -> Model {
    let k = umum::json("flitch/komposit_k.json");
    let t = Tabel::baca(k["model"][nama]["csv"].as_str().unwrap().as_bytes(), &format!("{nama}.csv")).unwrap();
    let mut m = bmcsv::bangun(&t, &bmcsv::Atur::bawaan(&t)).unwrap();
    m.nama = nama.into();
    m
}
fn atur(m: &Model, k: &Value) -> (Atur, Setelan) {
    let mut v = Atur::bawaan(m).ke_json();
    v.as_object_mut().unwrap().extend(k["u"].as_object().unwrap().clone());
    let mut l = json!({"date": "261224"});
    l.as_object_mut().unwrap().extend(k["l"].as_object().unwrap().clone());
    v["lay"] = l;
    let mut u = Atur::dari_json(&v, m);
    u.siapkan(m);
    let s = Setelan::dari(&u, m);
    (u, s)
}
/// Putar titik di sekitar sudut model, searah sumbu blok `r`
fn putar(r: &Rotasi, o: P2, p: P2) -> P2 {
    let (x, y) = (p[0] - o[0], p[1] - o[1]);
    [o[0] + x * r.ex[0] + y * r.ey[0], o[1] + x * r.ex[1] + y * r.ey[1]]
}
fn model_putar(m: &Model, b: f64) -> (Model, Rotasi, P2) {
    let (r, o) = (Rotasi::baru(b), [m.ext[0], m.ext[2]]);
    let mut q = m.clone();
    for i in 0..m.n {
        [q.x[i], q.y[i]] = putar(&r, o, [m.x[i], m.y[i]]);
    }
    q.rot = Some(r.clone());
    q.hitung_batas();
    (q, r, o)
}
#[track_caller]
fn dekat(ket: &str, a: f64, b: f64) {
    assert!((a.is_nan() && b.is_nan()) || (a - b).abs() <= 1e-6 * b.abs().max(1.0), "{ket}: {a} ≠ {b}");
}
#[track_caller]
fn sama(ket: &str, a: &Option<Tonase>, b: &Option<Tonase>) {
    let (Some(a), Some(b)) = (a, b) else { panic!("{ket}: tonase kosong ({} / {})", a.is_some(), b.is_some()) };
    for (n, x, y) in [("vol", a.vol, b.vol), ("ton", a.ton, b.ton), ("kadar", a.kadar, b.kadar), ("cakupan", a.cakupan, b.cakupan), ("waste", a.waste_ton, b.waste_ton)] {
        dekat(&format!("{ket} {n}"), x, y);
    }
    assert_eq!(a.flag, b.flag, "{ket}");
    for (x, y) in a.el.iter().zip(&b.el) {
        dekat(&format!("{ket} {}", x.0), x.1, y.1);
    }
}
fn p2(v: &Value) -> Vec<P2> {
    v.as_array().unwrap().iter().map(|q| [angka(&q[0]), angka(&q[1])]).collect()
}

#[test]
fn tonase_model_terotasi_mengikuti_arah_blok() {
    let mut n = 0;
    for nama in ["kasar", "pecah", "tanpa_sg"] {
        let m = model(nama);
        for b in BEARING {
            let (mr, r, o) = model_putar(&m, b);
            let (z, zr) = (IndeksZ::baru(&m), IndeksZ::baru(&mr));
            for (i, q) in umum::json(&format!("flitch/ton_{nama}_k.json")).as_array().unwrap().iter().enumerate() {
                let ((u, s), (ur, sr)) = (atur(&m, q), atur(&mr, q));
                // cara Surpac menguji titik tengah; titik tepat di garis bisa jatuh ke sisi lain karena pembulatan
                if s.surpac {
                    continue;
                }
                let f = s.bangku([0.0, 1.0]);
                let (h, hr) = (Hitung::baru(&m, &u, &s, z.as_ref(), f), Hitung::baru(&mr, &ur, &sr, zr.as_ref(), f));
                for (j, p) in q["p"].as_array().unwrap().iter().enumerate() {
                    let l: Vec<Vec<P2>> = std::iter::once(p2(&p["p"])).chain(p["x"].as_array().into_iter().flatten().map(p2)).collect();
                    let asli: Vec<Cincin> = l.iter().map(|q| Cincin::baru(q.clone())).collect();
                    let diputar: Vec<Cincin> = l.iter().map(|q| Cincin::baru(q.iter().map(|p| putar(&r, o, *p)).collect())).collect();
                    let a = h.poligon(&asli[0], &asli[1..].iter().collect::<Vec<_>>());
                    let mut c = hr.poligon(&diputar[0], &diputar[1..].iter().collect::<Vec<_>>());
                    if let (Some(a), Some(c)) = (&a, &mut c) {
                        // flag tambahan memakai titik tengah, jadi tidak dibandingkan di sini
                        c.flag.clone_from(&a.flag);
                    }
                    sama(&format!("{nama} bearing {b} kasus {i} poligon {j}"), &c, &a);
                    n += 1;
                }
            }
        }
    }
    assert!(n > 100, "hanya {n} poligon dibandingkan");
}
/// Angka yang bisa dihitung tangan: satu blok 10 × 4 × 5 m, SG 2,5, sumbu X ke selatan (bearing 180)
#[test]
fn satu_blok_bearing_180() {
    let mut m = model("tanpa_sg");
    m.n = 1;
    (m.x, m.y, m.z) = (vec![1000.0], vec![2000.0], vec![102.5]);
    (m.sx, m.sy, m.sz) = (vec![10.0], vec![4.0], vec![5.0]);
    m.num.values_mut().for_each(|v| *v = vec![2.0]);
    m.kat.clear();
    m.rot = Some(Rotasi::baru(180.0));
    m.hitung_batas();
    let mut u = Atur::bawaan(&m);
    (u.sg, u.sg_kol) = (2.5, String::new());
    let mut s = Setelan::dari(&u, &m);
    (s.surpac, s.waste, s.lolos_saja, s.komposit) = (false, false, false, true);
    let h = Hitung::baru(&m, &u, &s, None, [105.0, 100.0]);
    let kotak = |a: f64, b: f64| Cincin::baru(vec![[1000.0 - a, 2000.0 - b], [1000.0 + a, 2000.0 - b], [1000.0 + a, 2000.0 + b], [1000.0 - a, 2000.0 + b]]);
    // blok membentang 4 m ke timur dan 10 m ke utara: poligon 4 × 10 memuat seluruhnya, 10 × 4 hanya 4 × 4
    dekat("seluruh blok", h.poligon(&kotak(2.0, 5.0), &[]).unwrap().ton, 500.0);
    dekat("terpotong", h.poligon(&kotak(5.0, 2.0), &[]).unwrap().ton, 200.0);
}

#[test]
fn otomatis_dan_audit_model_terotasi() {
    let mut n = 0;
    for nama in ["kasar", "pecah"] {
        let m = model(nama);
        let (mr, r, o) = model_putar(&m, 120.0);
        for (i, q) in umum::json(&format!("flitch/auto_{nama}_k.json")).as_array().unwrap().iter().enumerate() {
            let ((u, s), (ur, sr)) = (atur(&m, q), atur(&mr, q));
            let f = s.bangku([0.0, 1.0]);
            let jalan = |m: &Model, u: &Atur, s: &Setelan| -> Result<(Vec<Garis>, Vec<Butir>), String> {
                let h = Hitung::baru(m, u, s, None, f);
                let (mut l, mut n) = (vec![], 0);
                otomatis(&h, &mut l, [0.0, 0.0], ZONA, Value::Null, &mut || {
                    n += 1;
                    format!("g{n}")
                })?;
                let b = butir(&h, &l, [0.0, 0.0], ZONA);
                Ok((l, b))
            };
            let ket = format!("{nama} kasus {i}");
            let ((la, ba), (lb, bb)) = match (jalan(&m, &u, &s), jalan(&mr, &ur, &sr)) {
                (Ok(a), Ok(b)) => (a, b),
                (a, b) => {
                    assert_eq!(a.err(), b.err(), "{ket}");
                    continue;
                }
            };
            assert_eq!(la.len(), lb.len(), "{ket}: banyak string");
            for (a, b) in la.iter().zip(&lb) {
                assert_eq!((a.no, &a.ket, a.titik.len()), (b.no, &b.ket, b.titik.len()), "{ket}");
                for (p, q) in a.titik.iter().zip(&b.titik) {
                    let p = putar(&r, o, [p[0], p[1]]);
                    assert!((p[0] - q[0]).abs() < 1e-6 && (p[1] - q[1]).abs() < 1e-6, "{ket}: {p:?} ≠ {q:?}");
                }
            }
            if !s.surpac && !ba.is_empty() {
                for (a, b) in ba.iter().zip(&bb) {
                    dekat(&ket, b.ton.as_ref().unwrap().ton, a.ton.as_ref().unwrap().ton);
                    n += 1;
                }
                // jumlah di CSV audit sama dengan tonase dig block
                let t = Bahan { m: &mr, u: &ur, s: &sr, zix: None, l: &lb, off: [0.0, 0.0], zona: ZONA }.audit_csv(f).unwrap().1;
                let t = String::from_utf8(t).unwrap();
                let kepala: Vec<&str> = t.lines().next().unwrap().trim_start_matches('\u{feff}').split(';').collect();
                let k = kepala.iter().position(|k| *k == "Ton presisi").unwrap();
                let jum: f64 = t.lines().skip(1).take_while(|b| !b.is_empty()).filter_map(|b| b.split(';').nth(k)?.replace(',', ".").parse::<f64>().ok()).sum();
                let ton: f64 = bb.iter().map(|b| b.ton.as_ref().unwrap()).map(|t| t.ton - t.waste_ton).sum();
                assert!((jum - ton).abs() < 0.01 * ba.len() as f64 + 1e-4 * ton, "{ket}: audit {jum}, dig block {ton}");
            }
        }
    }
    assert!(n > 10, "hanya {n} dig block");
}

#[test]
fn asmined_menolak_model_terotasi() {
    let (m, _, _) = model_putar(&model("kasar"), 120.0);
    let u = Atur::bawaan(&m);
    let mut am = AsMined::dari(&u, &m, "", "2025-12-24");
    let b = [m.ext[4] + 2.0, m.ext[4] - 2.0];
    let (x, y) = (m.x[0], m.y[0]);
    am.tambah(&[[x, y, f64::NAN], [x + 9.0, y, f64::NAN], [x + 9.0, y + 9.0, f64::NAN]], "P", &Bawaan::default(), b, "p".into()).unwrap();
    let s = sampel::susun(&mut am.data, &am.par);
    let e = hitung::hitung(&mut am, &BahanAm { m: &m, u: &u, zix: None, kisi: Kisi::baru(&m), sampel: &s, surpac: false, mesh: &[] }, b, None, 0);
    assert!(e.as_ref().is_err_and(|e| e.contains("terotasi")), "harus ditolak seperti HTML, bukan dihitung keliru: {:?}", e.map(|h| h.jum.t));
}

/// 4 poligon di atas 2 poligon (`KASUS` di alat/rekam_vein.py) yang menghasilkan pulau tidak tertutup
#[test]
fn pulau_tidak_tertutup_tidak_dijumlahkan() {
    let k = umum::json("vein/bangun_k.json");
    let mut n = 0;
    for c in k["kasus"].as_array().unwrap() {
        let nama = c["nama"].as_str().unwrap();
        let per: Vec<Value> = c["per"].as_array().unwrap().iter().enumerate().map(|(i, p)| json!({"id": format!("p{i}"), "name": "W", "from": "", "to": "", "polys": p, "par": c["par"]})).collect();
        let cur = format!("p{}", per.len() - 1);
        let d = Vein::dari(Some(&json!({"per": per, "cur": cur, "filt": {}, "pts": k["pts"], "lv": {"top": 236, "bot": 232}})), 4.0, 2.6);
        let i = d.i_aktif().unwrap();
        let Ok(r) = vein::bangun(&d, i, [305040.0, 9107050.0]) else { continue };
        let tutup: f64 = r.pulau.iter().filter(|p| p.tertutup).map(|p| p.vol).sum();
        let h = r.ringkas(String::new());
        assert_eq!((r.volume(), h.volume()), (tutup, tutup), "{nama}");
        if r.pulau.iter().all(|p| p.tertutup) {
            continue;
        }
        n += 1;
        let m = umum::model_fiktif(&umum::b64(&umum::json("reporting/lapor_k.json")["d"]["mdl"]));
        let u = Atur::bawaan(&m);
        let rep = l::report(&d, i, &r, &m, &u, [305040.0, 9107050.0], "0", "");
        assert_eq!(rep.vol_solid, tutup, "{nama}");
        let terbuka: Vec<usize> = r.pulau.iter().filter(|p| !p.tertutup).map(|p| p.n).collect();
        assert!(rep.pulau.iter().all(|(n, _)| !terbuka.contains(n)), "{nama}: pulau terbuka ada di report");
        // CSV: barisnya tetap ada, volume dan tonasenya dikosongkan supaya jumlah kolomnya benar
        let t = String::from_utf8(l::csv(&d.periode[i], &h).1).unwrap();
        let jum: f64 = t.lines().skip(1).map(|b| b.trim_matches('"').split("\",\"").nth(9).unwrap().parse::<f64>().unwrap_or(0.0)).sum();
        assert_eq!(t.lines().count(), r.pulau.len() + 1, "{nama}");
        assert!((jum - tutup).abs() < 0.01, "{nama}: {jum} ≠ {tutup}");
        let e = l::rekonsiliasi(&d, i, &r, &[], &m, &u, [305040.0, 9107050.0], "", 0);
        assert!(e.is_err_and(|e| e.contains("tidak tertutup")), "{nama}: rekonsiliasi harus ditolak");
    }
    assert!(n > 0, "tidak ada kasus pulau terbuka");
}

/// Satu lapis blok 1 × 1 × 1,5 m, SG 2,5, dari peta huruf: H = 2 g/t, L = 0,6 g/t, titik = 0. Baris pertama = utara.
fn peta(b: &[&str]) -> Model {
    let mut m = model("tanpa_sg");
    let sel: Vec<(usize, usize, f32)> = b.iter().rev().enumerate().flat_map(|(y, r)| r.chars().enumerate().map(move |(x, c)| (x, y, match c { 'H' => 2.0, 'L' => 0.6, _ => 0.0 }))).collect();
    m.n = sel.len();
    (m.x, m.y) = (sel.iter().map(|s| s.0 as f64 + 0.5).collect(), sel.iter().map(|s| s.1 as f64 + 0.5).collect());
    m.z = vec![100.75; m.n];
    (m.sx, m.sy, m.sz) = (vec![1.0; m.n], vec![1.0; m.n], vec![1.5; m.n]);
    m.num.clear();
    m.num.insert("AU".into(), sel.iter().map(|s| s.2).collect());
    m.num.insert("SG".into(), vec![2.5; m.n]);
    m.kat.clear();
    m.hitung_batas();
    m
}
fn setelan_peta(m: &Model) -> (Atur, Setelan) {
    let mut u = Atur::bawaan(m);
    u.sg_kol = "SG".into();
    let mut s = Setelan::dari(&u, m);
    (s.satu_tubuh, s.ganda, s.waste, s.lebar) = (false, false, false, 1.0);
    (u, s)
}
fn dig_peta(m: &Model, u: &Atur, s: &Setelan) -> (Vec<(String, f64, f64)>, String) {
    let h = Hitung::baru(m, u, s, None, [101.5, 100.0]);
    let (mut l, mut n) = (vec![], 0);
    let r = otomatis(&h, &mut l, [0.0, 0.0], ZONA, Value::Null, &mut || {
        n += 1;
        format!("g{n}")
    });
    let b = butir(&h, &l, [0.0, 0.0], ZONA).into_iter().map(|q| (l[q.i].ket.clone(), q.luas, q.ton.unwrap().ton)).collect();
    (b, r.map_or_else(|e| e, |r| r.pesan))
}

#[test]
fn penghalusan_tidak_mengecilkan_poligon_di_bawah_luas_minimum() {
    // undakan 6 m² ≥ 5,5 m²: semua sisinya < 3 m, jadi penghalusan 3 m memangkasnya menjadi 5 m²
    let m = peta(&["......", ".LL...", "..LL..", "...LL.", "......"]);
    let (u, mut s) = setelan_peta(&m);
    s.luas_min = 5.5;
    for tubuh in [false, true] {
        s.satu_tubuh = tubuh;
        let (b, p) = dig_peta(&m, &u, &s);
        assert_eq!(b, [("LG".to_string(), 6.0, 6.0 * 1.5 * 2.5)], "satu tubuh {tubuh}: {p}");
    }
}

#[test]
fn kantong_kadar_tinggi_terlalu_kecil_masuk_kelas_di_sebelahnya() {
    // HG 2 m² di tepi LG: terlalu kecil untuk digali sendiri, tetapi tetap ore
    let m = peta(&["........", ".LLLLHH.", ".LLLLLL.", ".LLLLLL.", ".LLLLLL.", "........"]);
    let (u, mut s) = setelan_peta(&m);
    s.halus = 0.0;
    let (b, p) = dig_peta(&m, &u, &s);
    assert_eq!(b, [("LG".to_string(), 24.0, 24.0 * 1.5 * 2.5)], "{p}");
}

#[test]
fn potongan_di_bawah_luas_minimum_digabung_ke_tetangganya() {
    // HG memotong LG; sisa LG di timur 3 m² terlalu kecil untuk berdiri sendiri
    let m = peta(&["...........", ".LLLLHHHL..", ".LLLLHHHL..", ".LLLLHHHL..", "..........."]);
    let (u, mut s) = setelan_peta(&m);
    s.halus = 0.0;
    let (b, p) = dig_peta(&m, &u, &s);
    assert_eq!(b.iter().map(|q| (q.0.as_str(), q.1)).collect::<Vec<_>>(), [("HG", 12.0), ("LG", 12.0)], "{p}");
}

#[test]
fn pesan_dig_block_menyebut_ore_tanpa_sg() {
    let mut m = peta(&["......", ".LLLL.", ".LLLL.", "......"]);
    let (u, s) = setelan_peta(&m);
    assert!(!dig_peta(&m, &u, &s).1.contains("SG"));
    let i = (0..m.n).find(|&i| m.num["AU"][i] > 0.4).unwrap();
    m.num["SG"][i] = 0.0;
    let p = dig_peta(&m, &u, &s).1;
    assert!(p.contains("1.5 m³ blok ≥ 0.4 ber-SG 0"), "{p}");
}

#[test]
fn data_block_model_yang_tidak_wajar_diperingatkan() {
    let mut m = peta(&["LLLL", "LLLL"]);
    m.mdl = json!({"st": []});
    m.num.insert("znpct".into(), vec![0.4, 0.5, 0.3, 0.2, 0.6, 0.1, 0.4, 0.3]);
    m.num.insert("cu_ppm".into(), vec![900.0; 8]);
    assert_eq!(m.periksa_data(), Vec::<String>::new(), "data wajar");
    m.num["znpct"][1] = 2050.0;
    m.num["znpct"][2] = 88.0;
    m.num["SG"][0] = 0.0;
    let p = m.periksa_data();
    assert_eq!(p.len(), 2, "{p:?}");
    assert!(p[0].contains("znpct") && p[0].contains("1 blok") && p[0].contains("2050") && p[0].contains("ppm"), "{p:?}");
    assert!(p[1].contains("1 blok") && p[1].contains("1.5 m³") && p[1].contains("SG"), "{p:?}");
}

/// Au × Zn: HGHZ, HG, LGHZ, LG (batas Au 0,4 dan 1; Zn 0,5)
fn kelas_au_zn(s: &mut Setelan) {
    s.attr_kelas2 = "ZN".into();
    let k = |lo: f64, hi: Option<f64>, lo2: Option<f64>, hi2: Option<f64>, no: i64, b: &str| Kelas { lo: Some(lo), hi, lo2, hi2, no, warna: "#123456".into(), bahan: b.into() };
    s.kelas = vec![k(0.4, Some(1.0), None, Some(0.5), 14, "LG"), k(1.0, None, None, Some(0.5), 17, "HG"), k(0.4, Some(1.0), Some(0.5), None, 11, "LGHZ"), k(1.0, None, Some(0.5), None, 16, "HGHZ")];
}
/// `peta` dengan kadar Zn dari peta huruf kedua: Z = 0,9 %, titik = 0,1 %, ? = tidak dianalisis
fn peta_zn(b: &[&str], zn: &[&str]) -> Model {
    let mut m = peta(b);
    m.num.insert("ZN".into(), zn.iter().rev().flat_map(|r| r.chars()).map(|c| match c { 'Z' => 0.9, '?' => f32::NAN, _ => 0.1 }).collect());
    m
}

#[test]
fn kelas_dua_unsur_memisahkan_dig_block() {
    let m = peta_zn(&["HHHHHHHH", "HHHHHHHH", "HHHHHHHH", "LLLLLLLL", "LLLLLLLL", "LLLLLLLL"], &["ZZZZ....", "ZZZZ....", "ZZZZ....", "ZZZZ????", "ZZZZ????", "ZZZZ????"]);
    let (u, mut s) = setelan_peta(&m);
    s.halus = 0.0;
    kelas_au_zn(&mut s);
    let (mut b, p) = dig_peta(&m, &u, &s);
    b.sort_by(|a, b| a.0.cmp(&b.0));
    // blok tanpa analisis Zn tidak dianggap High Zinc
    assert_eq!(b.iter().map(|q| (q.0.as_str(), q.1)).collect::<Vec<_>>(), [("HG", 12.0), ("HGHZ", 12.0), ("LG", 12.0), ("LGHZ", 12.0)], "{p}");
    // unsur kedua dilepas: batasnya tidak dipakai, kembali ke dua kelas
    s.attr_kelas2.clear();
    let (b, p) = dig_peta(&m, &u, &s);
    assert_eq!(b.iter().map(|q| q.1).collect::<Vec<_>>(), [24.0, 24.0], "{p}");
    s.attr_kelas2 = "AS".into();
    let (b, p) = dig_peta(&m, &u, &s);
    assert!(b.is_empty() && p.contains("AS"), "{p}");
}

#[test]
fn kelas_akhir_dua_unsur_mengikuti_rata_rata_poligon() {
    // satu tubuh: Au 2 g/t, separuh Zn 0,9 % dan separuh 0,1 % → rata-rata 0,5 % = High Zinc
    let m = peta_zn(&["HHHH", "HHHH"], &["ZZ..", "ZZ.."]);
    let (u, mut s) = setelan_peta(&m);
    s.satu_tubuh = true;
    s.halus = 0.0;
    kelas_au_zn(&mut s);
    s.kelas.iter_mut().for_each(|k| (k.lo2, k.hi2) = (k.lo2.map(|_| 0.49), k.hi2.map(|_| 0.49)));
    let (b, p) = dig_peta(&m, &u, &s);
    assert_eq!(b.iter().map(|q| q.0.as_str()).collect::<Vec<_>>(), ["HGHZ"], "{p}");
}

#[test]
fn kelas_dua_unsur_tersimpan_dan_setelan_lama_tidak_berubah() {
    let m = peta_zn(&["HH"], &["Z."]);
    let (mut u, mut s) = setelan_peta(&m);
    s.catat(&mut u);
    let t = u.ke_json().to_string();
    assert!(!t.contains("rAttr2") && !t.contains("lo2"), "project tanpa unsur kedua tetap sama dengan HTML");
    kelas_au_zn(&mut s);
    s.catat(&mut u);
    let u2 = Atur::dari_json(&u.ke_json(), &m);
    let s2 = Setelan::dari(&u2, &m);
    assert_eq!((&s2.attr_kelas2, &s2.kelas), (&s.attr_kelas2, &s.kelas));
    // standar komputer dan preset ikut membawa unsur kedua
    let mut a = Setelan::dari(&Atur::bawaan(&m), &m);
    let mut b = a.clone();
    assert!(a.pakai_standar(&s.ke_standar("")));
    b.pakai_preset(&Atur::bawaan(&m), &m, &s.ke_preset());
    for x in [&a, &b] {
        assert_eq!((&x.attr_kelas2, &x.kelas), (&s.attr_kelas2, &s.kelas));
    }
    // preset tanpa unsur kedua melepasnya lagi
    a.pakai_preset(&Atur::bawaan(&m), &m, &Setelan::dari(&Atur::bawaan(&m), &m).ke_preset());
    assert_eq!(a.attr_kelas2, "");
}

#[test]
fn dig_block_rentang_rl_sama_dengan_per_flitch() {
    // tiga lapis 1,5 m: ore, kosong, ore; di bawahnya waste
    let p = ["......", ".HHHH.", ".HHHH.", ".LLLL.", ".LLLL.", "......"];
    let (a, k) = (peta(&p), peta(&["......"; 6]));
    let mut m = peta(&p);
    (m.x, m.y, m.z) = Default::default();
    m.num.values_mut().for_each(|v| v.clear());
    for (j, q) in [&a, &k, &a, &k].iter().enumerate() {
        m.x.extend(&q.x);
        m.y.extend(&q.y);
        m.z.extend(q.z.iter().map(|z| z - 1.5 * j as f64));
        m.num.iter_mut().for_each(|(n, v)| v.extend(&q.num[n]));
    }
    m.n = m.x.len();
    (m.sx, m.sy, m.sz) = (vec![1.0; m.n], vec![1.0; m.n], vec![1.5; m.n]);
    m.hitung_batas();
    let (u, mut s) = setelan_peta(&m);
    s.tinggi = 1.5;
    let z = IndeksZ::baru(&m);
    let jalan = |bawah: Option<f64>, l: &mut Vec<Garis>| {
        let (mut n, mut maju) = (0, vec![]);
        let r = rentang(&m, &u, &s, z.as_ref(), l, [0.0, 0.0], ZONA, 101.5, bawah, &|_| Value::Null, &mut || { n += 1; format!("g{n}") }, &mut |i, n| maju.push((i, n))).unwrap();
        (r, maju)
    };
    let mut l = vec![];
    // RL bawah kosong: sampai ore habis (RL 97), bukan sampai dasar model (95,5)
    let (r, maju) = jalan(None, &mut l);
    assert_eq!((r.flitch, r.isi, r.n, r.bawah), (3, 2, 4, 97.0));
    assert_eq!(maju, [(1, 3), (2, 3), (3, 3)]);
    let mut satu = vec![];
    for b in [[101.5, 100.0], [98.5, 97.0]] {
        otomatis(&Hitung::baru(&m, &u, &s, z.as_ref(), b), &mut satu, [0.0, 0.0], ZONA, Value::Null, &mut || "x".into()).unwrap();
    }
    assert_eq!(l.iter().map(|g| (g.db, g.no, &g.titik)).collect::<Vec<_>>(), satu.iter().map(|g| (g.db, g.no, &g.titik)).collect::<Vec<_>>());
    // dijalankan lagi: yang otomatis diganti, bukan ditambah; yang didigit tangan tetap
    l[0].otomatis = false;
    let tangan = l[0].clone();
    let (r, _) = jalan(Some(98.5), &mut l);
    assert_eq!((r.flitch, r.isi, r.n), (2, 1, 2));
    assert_eq!(l.len(), 5);
    assert!(l.contains(&tangan));
    // dig block otomatis lama di flitch yang kini tidak punya ore ikut dibersihkan
    let mut g = tangan.clone();
    (g.otomatis, g.db) = (true, Some([100.0, 98.5]));
    l.push(g);
    jalan(Some(98.5), &mut l);
    assert!(!l.iter().any(|g| g.db == Some([100.0, 98.5])));
}
