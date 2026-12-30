//! Paritas data spasial dengan HTML (kunci: alat/rekam_spasial.py): pembaca garis, wireframe, titik survey, ortofoto,
//! permukaan segitiga, Z topografi, penampang, hillshade, dan "buka atap".
mod umum;
use bm_core::area::Area;
use bm_core::berkas::{self, P3, Ruas};
use bm_core::mesh::{self, Mesh};
use bm_core::model::Model;
use bm_core::sayatan::{Geom, Slab};
use bm_core::spasial::{self as sp, Bayang, Warna};
use bm_core::{orto, titik};
use serde_json::Value;

/// Pesan yang redaksinya sengaja diubah di native.
fn pesan(t: &str) -> String {
    [
        (" — file tidak terbaca benar. ", ", jadi file ini tidak terbaca benar. "),
        (" — file yang dipilih", "; file yang dipilih"),
        ("area collar", "area proyek"),
        ("area drillhole", "area proyek"),
        ("(.jgw/.pgw/.wld)", "(.jgw / .pgw / .wld)"),
        ("tidak ada georeferensi (GeoTIFF tanpa tag geo — import juga world file .tfw)", "tidak ada georeferensi: GeoTIFF tanpa tag geo, import juga world file-nya (.tfw)"),
    ]
    .iter()
    .fold(t.into(), |t: String, (a, b)| t.replace(a, b))
}
fn larik(v: &Value) -> Vec<f64> {
    v.as_array().unwrap().iter().map(umum::angka).collect()
}
#[track_caller]
fn sama(ket: &str, a: &[f64], b: &[f64]) {
    assert_eq!(a.len(), b.len(), "{ket}: panjang");
    if let Some(i) = (0..a.len()).find(|&i| a[i] != b[i] && !(a[i].is_nan() && b[i].is_nan())) {
        panic!("{ket}[{i}]: {} ≠ {}", a[i], b[i]);
    }
}
#[track_caller]
fn dekat(ket: &str, a: &[f64], b: &[f64], tol: f64) {
    assert_eq!(a.len(), b.len(), "{ket}: panjang");
    if let Some(i) = (0..a.len()).find(|&i| !((a[i] - b[i]).abs() <= tol)) {
        panic!("{ket}[{i}]: {} ≠ {}", a[i], b[i]);
    }
}
fn kolom(p: &[P3], k: usize) -> Vec<f64> {
    p.iter().map(|q| q[k]).collect()
}
/// x, y, z HTML dengan null sebagai pemisah
fn ruas(v: &Value) -> Vec<Vec<P3>> {
    let mut o = vec![];
    let mut c: Vec<P3> = vec![];
    for i in 0..v[0].as_array().unwrap().len() {
        if v[0][i].is_null() {
            if !c.is_empty() {
                o.push(std::mem::take(&mut c));
            }
        } else {
            c.push([0, 1, 2].map(|k| umum::angka(&v[k][i])));
        }
    }
    if !c.is_empty() {
        o.push(c);
    }
    o
}
fn garis(v: &Value) -> Vec<Vec<P3>> {
    bm_core::permukaan::garis(Some(v))
}
fn area() -> Area {
    Area::baru([500000.0, 9000000.0], [0.0, 90.0, 0.0, 80.0, 90.0, 121.0])
}
fn isi(v: &Value) -> Vec<(String, Vec<u8>)> {
    v.as_array().unwrap().iter().map(|x| (x[0].as_str().unwrap().to_string(), umum::b64(&x[1]))).collect()
}

#[test]
fn garis_sama_html() {
    let k = umum::json("spasial/garis_k.json");
    let (mut n, mut gagal) = (0, 0);
    for (nama, r) in k["k"].as_object().unwrap() {
        let u = umum::b64(&k["f"][nama]);
        for yx in [true, false] {
            let Some(h) = r.get(if yx { "yx" } else { "xy" }) else { continue };
            match (berkas::baca_garis(&u, nama, yx), h.as_str()) {
                (Err(e), Some(g)) => assert_eq!(e, pesan(g), "{nama}"),
                (Ok(g), None) => {
                    let h: Vec<Ruas> = h.as_array().unwrap().iter().map(|s| Ruas { sn: s["sn"].as_f64(), p: s["p"].as_array().unwrap().iter().map(|p| larik(p).try_into().unwrap()).collect() }).collect();
                    assert_eq!(g.len(), h.len(), "{nama} {yx}: jumlah string");
                    for (i, (a, b)) in g.iter().zip(&h).enumerate() {
                        assert_eq!(a.sn, b.sn, "{nama} {yx} string {i}");
                        sama(&format!("{nama} {yx} string {i}"), a.p.as_flattened(), b.p.as_flattened());
                    }
                    n += g.len();
                }
                (a, b) => panic!("{nama} {yx}: {a:?} ≠ {b:?}"),
            }
        }
        for tol in [0.0, 0.25, 2.0] {
            let h = &r[&format!("t{tol}")];
            let m = berkas::baca_garis(&u, nama, true).and_then(|g| sp::masukkan(g, tol));
            match (m, h.as_str()) {
                (Err(e), Some(g)) => {
                    assert_eq!(e, pesan(g), "{nama} {tol}");
                    gagal += 1;
                }
                // HTML menerima berkas tanpa titik di sini dan menolaknya di pemanggil
                (Err(e), None) => assert!(e == "tidak ada titik terbaca" && h["nn"][0] == 0, "{nama} {tol}: {e}"),
                (Ok(m), None) => {
                    let a: Vec<Vec<P3>> = garis(&h["out"]);
                    assert_eq!(m.garis, a, "{nama} {tol}");
                    assert_eq!(garis(&Value::Array(sp::ke_json(&m.garis))), a, "{nama}: bolak-balik");
                    assert_eq!([m.n[0], m.n[1], m.buang].map(|v| v as u64), [&h["nn"][0], &h["nn"][1], &h["buang"]].map(|v| v.as_u64().unwrap()), "{nama} {tol}");
                    sama(nama, &m.kotak, &larik(&h["k"]));
                }
                (Ok(_), Some(g)) => panic!("{nama} {tol}: harus gagal ({g})"),
            }
        }
    }
    assert!(n > 280 && gagal >= 15, "{n} {gagal}");
}

#[test]
fn mesh_sama_html() {
    let k = umum::json("spasial/mesh_k.json");
    let mut n = 0;
    for (nama, h) in k["k"].as_object().unwrap() {
        match (mesh::baca(&isi(&k["f"][nama]), true), h.as_str()) {
            (Err(e), Some(g)) => assert_eq!(e, pesan(g), "{nama}"),
            (Ok((m, lewat)), None) => {
                assert_eq!(lewat.join("; "), h["notes"].as_str().unwrap(), "{nama}");
                assert_eq!(m.len(), h["m"].as_array().unwrap().len(), "{nama}");
                for (a, b) in m.iter().zip(h["m"].as_array().unwrap()) {
                    assert_eq!((a.nama.as_str(), a.buang as u64), (b["name"].as_str().unwrap(), b["drop"].as_u64().unwrap()), "{nama}");
                    sama(nama, a.v.as_flattened(), &larik(&b["v"]));
                    sama(nama, &a.t.as_flattened().iter().map(|x| *x as f64).collect::<Vec<_>>(), &larik(&b["t"]));
                    n += a.t.len();
                }
            }
            (a, b) => panic!("{nama}: {a:?} ≠ {b:?}"),
        }
    }
    assert!(n > 1000, "{n}");
}

#[test]
fn titik_survey_sama_html() {
    let k = umum::json("spasial/titik_k.json");
    for (nama, h) in k["k"].as_object().unwrap() {
        for m in ["ada", "kosong"] {
            let topo = sp::TopoZ::dari(&if m == "ada" { sp::lokal(&garis(&k["topo"]), &area(), false) } else { vec![] });
            let h = &h[m];
            match (titik::baca(&umum::b64(&k["f"][nama]), nama, &area(), &topo), h.as_str()) {
                (Err(e), Some(g)) => assert_eq!(e, g, "{nama}"),
                (Ok(t), None) => {
                    assert_eq!(t.nama, h["name"], "{nama}");
                    [(&t.x, "x"), (&t.y, "y"), (&t.z, "z")].iter().for_each(|(a, b)| sama(&format!("{nama} {m} {b}"), a, &larik(&h[*b])));
                    assert_eq!(serde_json::json!(t.id), h["id"], "{nama}");
                    assert_eq!(serde_json::json!(t.kategori.keys().collect::<Vec<_>>()), h["cats"], "{nama}");
                    t.kategori.iter().for_each(|(c, v)| assert_eq!(serde_json::json!(v), h["cv"][c], "{nama}"));
                    assert_eq!(t.catatan, pesan(h["note"].as_str().unwrap_or("")), "{nama} {m}");
                }
                (a, b) => panic!("{nama} {m}: {a:?} ≠ {b:?}"),
            }
        }
    }
}

fn banding_tin(ket: &str, a: Option<Mesh>, h: &Value) {
    let Some(a) = a else { return assert!(h.is_null(), "{ket}: harus ada") };
    ["x", "y", "z"].iter().enumerate().for_each(|(k, n)| sama(&format!("{ket} {n}"), &kolom(&a.v, k), &larik(&h[*n])));
    ["i", "j", "k"].iter().enumerate().for_each(|(k, n)| sama(&format!("{ket} {n}"), &a.t.iter().map(|t| t[k] as f64).collect::<Vec<_>>(), &larik(&h[*n])));
    assert_eq!(a.buang as u64, h["buang"].as_u64().unwrap(), "{ket}: dikupas");
}
fn lempeng(v: &Value) -> Slab {
    Slab { n: larik(&v["n"]).try_into().unwrap(), c: larik(&v["c"]).try_into().unwrap(), lo: umum::angka(&v["lo"]), hi: umum::angka(&v["hi"]) }
}

#[test]
fn permukaan_sama_html() {
    let k = umum::json("spasial/muka_k.json");
    let titik: Vec<Vec<f64>> = k["titik"].as_array().unwrap().iter().map(larik).collect();
    let mut idw = 0;
    for (nama, h) in k["k"].as_object().unwrap() {
        let g = garis(&k["f"][nama]);
        for (batas, b) in [(false, "semua"), (true, "batas")] {
            let ket = format!("{nama} {b}");
            let p = sp::lokal(&g, &area(), batas);
            assert_eq!(p, ruas(&h[b]["prep"]), "{ket}: prep");
            let r = sp::rapat(&p, 2.0);
            assert_eq!(r, ruas(&h[b]["rapat"]), "{ket}: rapat");
            banding_tin(&ket, sp::tin_tampil(&p), &h[b]["tin"]);
            banding_tin(&format!("{ket} rapat"), sp::tin_tampil(&r), &h[b]["tinr"]);
        }
        let p = sp::lokal(&g, &area(), false);
        let tz = sp::TopoZ::dari(&p);
        for (t, z) in titik.iter().zip(h["z"].as_array().unwrap()) {
            let a = tz.z(t[0], t[1]);
            let b = z.as_f64();
            assert!(a.is_some() == b.is_some() && (a.unwrap_or(0.0) - b.unwrap_or(0.0)).abs() < 1e-9, "{nama} topoZ {t:?}: {a:?} ≠ {b:?}");
            idw += b.is_some() as usize;
        }
        let Some(m) = sp::tin_tampil(&p) else { continue };
        for (w, by, n) in [(Warna::Satu([0xa7, 0xb5, 0x8a]), Bayang::Kuat, "kuat0"), (Warna::Satu([0xa7, 0xb5, 0x8a]), Bayang::Lembut, "lembut0"), (Warna::Gradasi(sp::BUMI), Bayang::Kuat, "kuat1"), (Warna::Gradasi(sp::TANAH), Bayang::Lembut, "lembut2")] {
            let a: Vec<f64> = sp::bayangan(&m, w, by).as_flattened().iter().map(|c| *c as f64).collect();
            let b: Vec<f64> = h["warna"][n].as_array().unwrap().iter().flat_map(larik).collect();
            sama(&format!("{nama} hillshade {n}"), &a, &b);
        }
        for (i, s) in h["iris"].as_array().unwrap().iter().enumerate() {
            let ket = format!("{nama} sayatan {i}");
            let kk: Vec<Slab> = s["K"].as_array().unwrap().iter().map(lempeng).collect();
            let a = sp::iris(&m, [0.0; 2], &kk);
            let b = ruas(&s["a"]);
            assert_eq!(a.len(), b.len(), "{ket}: jumlah ruas");
            // HTML menyimpan titik potong sebagai Float32
            a.iter().zip(&b).for_each(|(a, b)| dekat(&ket, a.as_flattened(), b.as_flattened(), 2e-4));
            let v = |k: &str| -> P3 { larik(&s["g"][k]).try_into().unwrap() };
            let g = Geom { n: v("n"), c: v("c"), u: v("u"), w: v("w"), ..Default::default() };
            let lim = s["lim"].as_array().map(|_| larik(&s["lim"]).try_into().unwrap());
            let a = sp::profil(&p, &g, umum::angka(&s["pos"]), lim);
            (0..3).for_each(|k| dekat(&format!("{ket} profil"), &kolom(&a, k), &larik(&s["b"][k]), 1e-9));
            // garis profil = irisan segitiga permukaannya; "e" = string dirapatkan 2 m seperti desain pit
            for (k, m) in [("d", &m), ("e", &sp::tin_tampil(&sp::rapat(&p, 2.0)).unwrap())] {
                let a = sp::profil_muka(m, &g, umum::angka(&s["pos"]), kk.get(1..).unwrap_or(&[]));
                let b = ruas(&s[k]);
                assert_eq!(a.len(), b.len(), "{ket}: ruas profil {k}");
                a.iter().zip(&b).for_each(|(a, b)| dekat(&format!("{ket} profil {k}"), a.as_flattened(), b.as_flattened(), 1e-6));
            }
        }
    }
    assert!(idw > 1000, "{idw}");
}

#[test]
fn buka_atap_sama_html() {
    let m0 = Model::dari_json(&umum::json("blok/latihan_bx.json")).unwrap();
    for h in umum::json("spasial/muka_k.json")["atap"].as_array().unwrap() {
        let x = &h["x"];
        let mut m = m0.clone();
        if !x["b"].is_null() {
            let mut j = m.ke_json();
            j["rot"] = serde_json::json!({"b": x["b"], "ex": x["ex"], "ey": x["ey"], "mode": "dunia"});
            m = Model::dari_json(&j).unwrap();
        }
        let idx: Vec<u32> = (0..x["n"].as_u64().unwrap()).map(|i| (i * x["st"].as_u64().unwrap()) as u32).collect();
        let off: [f64; 2] = larik(&h["off"]).try_into().unwrap();
        let a = sp::Atap::dari(&m, &idx, off, umum::angka(&x["buf"])).unwrap();
        let g = bm_core::model::baca_ta(&h["G"]).unwrap();
        let (x0, y0, c, nx) = (umum::angka(&h["x0"]), umum::angka(&h["y0"]), umum::angka(&h["cs"]), h["gx"].as_u64().unwrap() as usize);
        assert!(g.iter().any(|z| z.is_finite()) && g.iter().any(|z| !z.is_finite()));
        for (i, z) in g.iter().enumerate() {
            let p = |dz: f64| [x0 + ((i % nx) as f64 + 0.5) * c, y0 + ((i / nx) as f64 + 0.5) * c, if z.is_finite() { z + dz } else { -1e5 }];
            assert!(a.tertutup(p(0.0)) && (!z.is_finite() || !a.tertutup(p(-0.02))), "sel {i}: {z}");
        }
        assert!(!a.tertutup([x0 - 1.0, y0, 1e6]));
    }
}

#[test]
fn ortofoto_sama_html() {
    let k = umum::json("spasial/orto_k.json");
    let (mut persis, mut mirip) = (0, 0);
    for (nama, h) in k["k"].as_object().unwrap() {
        let f = isi(&k["f"][nama]);
        let f: Vec<orto::Berkas> = f.iter().map(|x| (x.0.clone(), &x.1[..])).collect();
        for (a, h) in k["atur"].as_array().unwrap().iter().zip(h.as_array().unwrap()) {
            let a = larik(a);
            match (orto::baca(&f, [a[0], a[1], a[2], a[3]], a[4], a[5] as usize), h.as_str()) {
                (Err(e), Some(g)) => assert_eq!(e, pesan(g), "{nama}"),
                (Ok(o), None) => {
                    let ket = format!("{nama} {a:?}");
                    assert_eq!((o.w as u64, o.h as u64, o.info.as_str(), o.nama.as_str()), (h["w"].as_u64().unwrap(), h["h"].as_u64().unwrap(), h["info"].as_str().unwrap(), h["src"].as_str().unwrap()), "{ket}");
                    sama(&ket, &[o.e0, o.n0, o.dx, o.dy], &[&h["e0"], &h["n0"], &h["dx"], &h["dy"]].map(umum::angka));
                    let b = umum::b64(&h["px"]["b"]);
                    assert_eq!(o.px.len(), b.len(), "{ket}");
                    // JPEG: pembulatan pendekode berbeda; gambar berworld-file yang diperkecil: penyaring peramban berbeda
                    let (mut beda, mut jumlah) = (0i32, 0f64);
                    for (x, y) in o.px.iter().zip(&b) {
                        let d = (*x as i32 - *y as i32).abs();
                        beda = beda.max(d);
                        jumlah += d as f64;
                    }
                    let kecil = (nama == "png" || nama == "jpg" || nama == "png_putar") && (o.dx, o.dy) != (2.0, 2.5);
                    if kecil {
                        assert!(jumlah / (b.len() as f64) < 25.0, "{ket}: rata-rata beda {}", jumlah / b.len() as f64);
                    } else if nama.contains("jp") {
                        assert!(beda <= 4, "{ket}: beda {beda}");
                        mirip += 1;
                    } else {
                        assert_eq!(beda, 0, "{ket}");
                        persis += 1;
                    }
                    let bolak = orto::Orto::dari_json(&o.ke_json()).unwrap();
                    assert_eq!((bolak.px, bolak.e0, bolak.w), (o.px, o.e0, o.w));
                }
                (a, b) => panic!("{nama}: {:?} ≠ {b:?}", a.map(|o| o.info)),
            }
        }
    }
    assert!(persis > 45 && mirip >= 5, "{persis} {mirip}");
}

/// `work.md` tulisan HTML dibaca lalu ditulis lagi: isinya sama persis.
#[test]
fn rujukan_bolak_balik() {
    let k = umum::json("spasial/rujukan_k.json");
    let (mut r, galat) = bm_core::rujukan::Rujukan::dari_json(&k);
    assert!(galat.is_empty(), "{galat:?}");
    let o = r.ke_json();
    for j in ["models", "pts", "str"] {
        let (a, b) = (o[j].as_array().unwrap(), k[j].as_array().unwrap());
        assert_eq!((a.len(), b.len()), (2, 2), "{j}");
        for (a, b) in a.iter().zip(b) {
            for (kunci, v) in b.as_object().unwrap() {
                assert_eq!(&a[kunci], v, "{j}.{kunci}");
            }
            assert_eq!(a.as_object().unwrap().len(), b.as_object().unwrap().len(), "{j}");
        }
    }
    assert!((!r.muka[1].tampak, r.muka[0].permukaan, r.muka[1].permukaan) == (true, true, false));
    // bidang yang belum dikenal ikut tersimpan, bagian yang rusak dilewati dan disebut
    let mut v = k.clone();
    v["models"][0]["survei"] = serde_json::json!({"tgl": "2026-01-02"});
    v["models"][1]["t"] = serde_json::json!([0, 1, 999999]);
    let (r2, galat) = bm_core::rujukan::Rujukan::dari_json(&v);
    assert_eq!((r2.muka.len(), galat.len()), (1, 1));
    assert_eq!(r2.ke_json()["models"][0]["survei"]["tgl"], "2026-01-02");
    // yang dibuat native memakai bawaan yang sama
    let t = r.tali.remove(1);
    let b = bm_core::rujukan::Tali::baru(&t.nama, t.g.to_vec(), 1);
    assert_eq!((b.warna, b.tebal), (t.warna, t.tebal));
}

// ---------- temuan pemeriksa tahap 3 ----------
#[test]
fn data_referensi_yang_tidak_terbaca_tidak_hilang() {
    use bm_core::rujukan::Rujukan;
    let rusak = serde_json::json!({"name": "aneh", "v": {"t": "Float16Array", "b": "AAAA"}, "t": 5});
    let (r, galat) = Rujukan::dari_json(&serde_json::json!({"models": [rusak], "pts": [], "str": [], "baru": {"a": 1}}));
    assert_eq!(galat.len(), 1);
    assert!(!r.kosong());
    let j = r.ke_json();
    assert_eq!((&j["models"][0], &j["baru"]), (&rusak, &serde_json::json!({"a": 1})));
    // tidak menumpuk setelah dibuka berkali-kali
    assert_eq!(Rujukan::dari_json(&j).0.ke_json(), j);
}
/// TIFF 8-bit RGB tanpa kompresi, satu strip; `h` di kepala boleh bohong.
fn tiff_polos(w: u32, h: u32, h_nyata: u32) -> Vec<u8> {
    let tag: [(u16, u16, u32, u32); 9] = [(256, 4, 1, w), (257, 4, 1, h), (258, 3, 1, 8), (259, 3, 1, 1), (262, 3, 1, 2), (273, 4, 1, 200), (277, 3, 1, 3), (278, 4, 1, h), (279, 4, 1, w * h_nyata * 3)];
    let mut u = b"II*\0\x08\0\0\0\x09\0".to_vec();
    for (t, j, n, v) in tag {
        u.extend(t.to_le_bytes());
        u.extend(j.to_le_bytes());
        u.extend(n.to_le_bytes());
        u.extend(v.to_le_bytes());
    }
    u.resize(200, 0);
    u.extend((0..w * h_nyata * 3).map(|i| (i % 200 + 20) as u8));
    u
}
#[test]
fn tiff_rusak_ditolak_dan_gambar_besar_diterima() {
    use bm_core::orto::baca;
    let w = b"1\n0\n0\n-1\n500000\n9000100\n".to_vec();
    let bb = [499_900.0, 500_100.0, 8_999_000.0, 9_000_200.0];
    let u = tiff_polos(40, 30, 30);
    let o = baca(&[("a.tif".into(), &u), ("a.tfw".into(), &w)], bb, 1.0, 1 << 20).unwrap();
    assert_eq!((o.w, o.h, &o.px[..3], &o.px[40 * 3..40 * 3 + 2]), (40, 30, &[20, 21, 22][..], &[140, 141][..]));
    // tinggi 4 miliar baris: dulu meminta ratusan GB dan menutup aplikasi
    let u = tiff_polos(40, 4_000_000_000, 30);
    assert!(baca(&[("a.tif".into(), &u), ("a.tfw".into(), &w)], bb, 1.0, 1 << 20).is_err_and(|e| e.contains("ukuran potongan")));
    // 180 megapiksel
    let mut p = vec![];
    let mut e = png::Encoder::new(&mut p, 13_500, 13_400);
    e.set_color(png::ColorType::Rgb);
    e.set_compression(png::Compression::Fastest);
    e.write_header().unwrap().write_image_data(&vec![90; 13_500 * 13_400 * 3]).unwrap();
    let w = b"0.1\n0\n0\n-0.1\n499950\n9000100\n".to_vec();
    let o = baca(&[("b.png".into(), &p), ("b.pgw".into(), &w)], bb, 1.0, 1 << 20).unwrap();
    assert_eq!(o.px[0], 90);
}
