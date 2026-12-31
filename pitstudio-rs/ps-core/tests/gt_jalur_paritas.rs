//! Paritas grade × tonnage per periode jadwal jalur alat (a36) dan *Turun per bench* (a39) dengan Pit Studio HTML 0.1.45.
//! Kunci `data/gt_jalur/*.json.gz` dari `ekspor_gt_jalur.js` (demo_k.mdl dan octree rekaan).
mod umum;
use ps_core::cadangan::{Aturan, Kategori, Kelas, Rinci};
use ps_core::jalur::{self, Desain, Setelan, Tugas};
use ps_core::{gt_jalur, laporan_bm as lb, mdl};
use serde_json::Value;

fn f(v: &Value) -> f64 {
    v.as_f64().unwrap_or(f64::NAN)
}
fn dekat(a: f64, b: f64) -> bool {
    a == b || (a - b).abs() <= 1e-9 * b.abs().max(1.0)
}

fn cek(kunci: &str, berkas: &str) {
    let mut pj = umum::json("proyek/k.pit.json");
    pj["rOn"] = false.into();
    let p = ps_core::pit_final::buat(&pj).unwrap();
    let l = &ps_core::proyek_pit::isi(&pj).topo[0].l;
    let q = l[0][0];
    let (x, y, z, t) = lb::tin_html(l, [(q[0] + 0.5).floor(), (q[1] + 0.5).floor()], 0.0).unwrap();
    let topo = lb::Raster::dari_tin(&x, &y, &z, &t, None);
    let m = mdl::baca_mdl(&mut umum::mdl(berkas), berkas, &mdl::OpsiMdl::default(), &mut |_, _, _| {}).unwrap();
    for (nm, k) in umum::json(&format!("gt_jalur/{kunci}")).as_object().unwrap() {
        let s = &k["set"];
        let g = |n: &str| s[n].as_f64().unwrap_or(0.0);
        let hari = ps_core::bentuk_blok::hari_dari(2026, 12, 1);
        let a = Setelan { bx: g("schbx"), by: g("schby"), h: g("schh2"), az: g("schaz"), tepi: g("schmg"), sg: g("schsg"), shift: g("schsd"), lereng: g("schlr"), off: 0, mulai: Some(hari) };
        let tugas: Vec<Tugas> = serde_json::from_value(k["tugas"].clone()).unwrap();
        let bnd: Option<Vec<[f64; 2]>> = k["bnd"].as_array().map(|b| b.iter().map(|q| [f(&q[0]), f(&q[1])]).collect());
        if f(&k["elev"]) > 0.0 && tugas.len() == 1 {
            // tugas area yang disusun sendiri = tugas HTML
            let b: Vec<[f64; 3]> = bnd.as_ref().unwrap().iter().map(|q| [q[0], q[1], 0.0]).collect();
            let u = gt_jalur::tugas_area(tugas[0].id, &b, Some("res"), f(&k["elev"]));
            let (u, v) = (serde_json::to_value(&u).unwrap(), serde_json::to_value(&tugas[0]).unwrap());
            for n in ["id", "nm", "pts", "type", "adv", "fm", "fd", "fv", "pm", "on", "nb", "nu", "start", "bat"] {
                assert_eq!(u[n], v[n], "{nm}: {n}");
            }
        }
        let r = jalur::jalankan(&tugas, bnd.as_deref(), &a, &|x, y| p.topo_z(x, y), &[Desain::dari_pit(&p)]).unwrap();
        assert!(r.np as f64 == f(&k["np"]) && dekat(r.vtot, f(&k["vtot"])), "{nm}: jadwal {} {} vs {} {}", r.np, r.vtot, k["np"], k["vtot"]);
        let at = Aturan {
            attr: k["attr"].as_str().unwrap().into(),
            sg: k["sg"].as_str().filter(|s| !s.is_empty()).map(Into::into),
            sgc: f(&k["sgc"]),
            proporsional: k["rule"] == "prop",
            kelas: k["rules"].as_array().unwrap().iter().map(|r| Kelas { nama: r["m"].as_str().unwrap().into(), lo: f(&r["lo"]), hi: r["hi"].as_f64() }).collect(),
            sg_vol: 2.5,
            rinci: Rinci {
                atribut: k["sx"].as_str().filter(|s| !s.is_empty()).map(Into::into),
                kategori: k["kat"].as_array().into_iter().flatten().map(|c| Kategori { nama: c["nm"].as_str().unwrap().into(), lo: c["lo"].as_f64(), hi: c["hi"].as_f64() }).collect(),
                unsur: serde_json::from_value(k["ex"].clone()).unwrap(),
                ..Default::default()
            },
        };
        let h = gt_jalur::hitung(&m, &r, &topo, &at).unwrap();
        if at.proporsional {
            // blok gabungan = model yang sama yang ditulis dalam blok minimum (0.9.11)
            let jml = |h: &gt_jalur::Laporan| -> std::collections::BTreeMap<(usize, i32, u32), f64> {
                let mut j = std::collections::BTreeMap::new();
                h.rek.iter().zip(&h.kotak).for_each(|(r, &c)| *j.entry((r.bi, r.kc, c)).or_default() += r.t);
                j
            };
            let (p, q) = (jml(&h), jml(&gt_jalur::hitung(&umum::pecah(&m), &r, &topo, &at).unwrap()));
            assert!(p.len() == q.len() && p.iter().zip(&q).all(|(a, b)| a.0 == b.0 && (a.1 - b.1).abs() <= 1e-6 * b.1.max(1.0)), "{nm}: gabungan vs terpecah");
        }
        assert_eq!([h.n_jendela, h.n_in, h.rek.len()].map(|v| v as f64), [f(&k["mn"]), f(&k["nIn"]), f(&k["nrek"])], "{nm}: jumlah blok");
        assert!(dekat(h.unc, f(&k["unc"])), "{nm}: unc {} vs {}", h.unc, k["unc"]);
        for (jam, k) in k["kls"].as_object().unwrap() {
            let a: Vec<i64> = h.kelas_kotak(jam.parse().unwrap(), r.first.len()).iter().map(|k| k.map_or(-2, i64::from)).collect();
            assert_eq!(serde_json::json!(a), *k, "{nm}: warna kelas material jam {jam}");
        }
        let nk = at.kelas.len();
        for (u, q) in k["un"].as_object().unwrap() {
            let rt = r.rentang(u, f(&k["hb"]));
            let dl = lb::tujuan(&h.rek, &h.isi, &at);
            // HTML menyimpan ton; waste ditulis BCM hanya di CSV
            let e = q["dl"].as_array().unwrap();
            assert!(dl.len() == e.len() && dl.iter().zip(e).all(|(a, b)| a.0 == b[0].as_str().unwrap() && (a.2 == "BCM" || dekat(a.1, f(&b[1])))), "{nm} {u}: tujuan {dl:?}");
            assert_eq!(rt.iter().map(|r| r.lab.as_str()).collect::<Vec<_>>(), q["lab"].as_array().unwrap().iter().map(|v| v.as_str().unwrap()).collect::<Vec<_>>(), "{nm} {u}");
            let (rows, tot) = h.agregasi(&rt, r.np, nk, r.ts.len().max(2));
            let fl: Vec<&str> = r.ts.iter().map(|s| s.nm.as_str()).collect();
            let baris: Vec<_> = rt.iter().zip(&rows).flat_map(|(r, j)| fl.iter().zip(j).map(|(f, j)| ([r.lab.as_str(), *f], j))).collect();
            let csv = lb::csv_kolom(["Periode", "Fleet"], &baris, (["Total Fase 1", ""], &tot), &at.kelas, &h.isi, &dl, "");
            assert_eq!(csv.split("\r\n\r\n").next(), q["csv"][1].as_str(), "{nm} {u} csv per fleet");
            fn rata(j: &lb::Jumlah) -> Vec<f64> {
                [&j.t, &j.gt, &j.v, &j.xm, &j.xt].into_iter().flatten().copied().chain(j.kat.iter().flat_map(rata)).collect()
            }
            let sama = |j: &lb::Jumlah, v: &Value| {
                let (a, b) = (rata(j), v.as_array().unwrap());
                a.len() == b.len() && a.iter().zip(b).all(|(a, b)| dekat(*a, f(b)))
            };
            for (i, (a, b)) in rows.iter().zip(q["r"].as_array().unwrap()).enumerate() {
                for (a, b) in a.iter().zip(b.as_array().unwrap()) {
                    assert!(sama(a, b), "{nm} {u} periode {i}: {a:?} vs {b}");
                }
            }
            assert!(sama(&tot, &q["tot"]), "{nm} {u} total {tot:?} vs {}", q["tot"]);
            // CSV tanpa rincian fleet
            let (rows, tot) = h.agregasi(&rt, r.np, nk, 1);
            let baris: Vec<_> = rt.iter().zip(&rows).map(|(r, j)| ([r.lab.as_str()], &j[0])).collect();
            let csv = lb::csv_kolom(["Periode"], &baris, (["Total Fase 1"], &tot), &at.kelas, &h.isi, &dl, "");
            assert_eq!(csv.split("\r\n\r\n").next(), q["csv"][0].as_str(), "{nm} {u} csv");
        }
        println!("{nm}: {} blok, {} rekaman", h.n_in, h.rek.len());
    }
}

#[test]
fn gt_jadwal_jalur_demo_k() {
    cek("gt_jalur_k.json", "demo_k.mdl");
}
#[test]
fn gt_jadwal_jalur_oktree() {
    cek("gt_jalur_oktree.json", "cadangan/oktree_k.mdl");
}
