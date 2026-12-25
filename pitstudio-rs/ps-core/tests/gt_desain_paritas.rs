//! Ringkasan grade × tonnage desain otomatis (a46 `agSum` lewat `gtDesign`) untuk pit hasil *Buat pit* terhadap Pit Studio HTML 0.1.45.
//! Kunci `data/gt_desain/gt_desain_k.json.gz` dari `ekspor_gt_desain.js`.
mod umum;
use ps_core::cadangan::{Aturan, Kelas};
use ps_core::laporan_bm::{self as lb, Permukaan, Raster, RingkasDesain};
use ps_core::mdl;

#[test]
fn ringkasan_desain_sama_dengan_html() {
    let k = umum::json("gt_desain/gt_desain_k.json");
    let mut pj = umum::json("proyek/k.pit.json");
    pj["rOn"] = false.into();
    let p = ps_core::pit_final::buat(&pj).unwrap();
    let l = &ps_core::proyek_pit::isi(&pj).topo[0].l;
    let (x, y, z, t) = lb::tin_html(l, [p.o[0], p.o[1]], 0.0).unwrap();
    let r = Raster::dari_tin(&x, &y, &z, &t, None);
    let tin = ps_core::tin::dari_string(l);
    let topo = Permukaan { raster: &r, tin: tin.as_ref() };
    let m = mdl::baca_mdl(&mut umum::mdl("cadangan/oktree_k.mdl"), "oktree_k.mdl", &mdl::OpsiMdl::default(), &mut |_, _, _| {}).unwrap();
    for nm in ["pusat", "prop"] {
        let q = &k[nm];
        let a = Aturan {
            attr: q["attr"].as_str().unwrap().into(),
            sg: q["sg"].as_str().filter(|s| !s.is_empty()).map(String::from),
            sgc: q["sgc"].as_f64().unwrap(),
            proporsional: q["rule"] == "prop",
            kelas: q["rules"].as_array().unwrap().iter().map(|r| Kelas { nama: r["m"].as_str().unwrap().into(), lo: r["lo"].as_f64().unwrap(), hi: r["hi"].as_f64() }).collect(),
            sg_vol: 2.5,
            rinci: Default::default(),
        };
        let h = lb::ringkas_pit(&m, topo, &p.surf, &a, q["hb"].as_f64().unwrap()).unwrap();
        let v = |s: &str| q["res"][s].as_f64().unwrap();
        for (n, a, b) in [("ore", h.ore, v("ot")), ("kadar", h.kadar, v("g")), ("waste t", h.waste_t, v("w")), ("waste", h.waste, v("wv")), ("luar", h.luar, v("unc")), ("SR", h.sr.unwrap(), v("sr")), ("oz", h.oz, v("oz"))] {
            assert!((a - b).abs() <= 1e-9 * b.abs(), "{nm} {n}: {a} vs {b}");
        }
        assert_eq!(h.n as f64, v("n"), "{nm}");
    }
    let a = RingkasDesain { ore: 10.0, ..Default::default() };
    assert!(!a.beda(&RingkasDesain { ore: 10.4, ..a.clone() }) && a.beda(&RingkasDesain { waste: 0.6, ..a.clone() }));
}
