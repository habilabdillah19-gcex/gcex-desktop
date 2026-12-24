//! Ekspor data bor terfilter (CSV): keluaran dibandingkan dengan tombol `f2exp` Ore Works HTML 0.40.2
//! pada project sintetis (fiktif). `OW_UJI_TULIS=<dir>` menulis `ekspor.owproj` + `ekspor.json` untuk skrip acuan HTML.
use oreworks::ekspor::{ekspor_terfilter, iv_lolos};
use oreworks::model::Project;
use oreworks::poligon::{FilterPos, Poligon};
use oreworks::saring::FilterBor;
use std::collections::HashMap;

mod umum;
use umum::project;

include!("acuan_ekspor.in");

fn kasus() -> Vec<(&'static str, FilterBor, Option<&'static str>, FilterPos)> {
    let f = |id: &str, bench: &str, rl0: &str, rl1: &str, kadar: Option<(&str, &str)>| FilterBor {
        id: id.into(),
        bench: bench.into(),
        rl0: rl0.into(),
        rl1: rl1.into(),
        kadar: kadar.is_some(),
        g0: kadar.map(|k| k.0.to_string()).unwrap_or_default(),
        g1: kadar.map(|k| k.1.to_string()).unwrap_or_default(),
        ..Default::default()
    };
    let t = FilterPos::default;
    let geo = |codes: &[&str]| FilterPos { gc: "Lith".into(), codes: Some(codes.iter().map(|c| c.to_string()).collect()), ..Default::default() };
    let pg = |id: u64, on: bool, pts: &[[f64; 2]]| Poligon { id, nm: format!("A{id}"), on, col: "#ff6d00".into(), pts: pts.to_vec(), z: Some(0.0) };
    // segitiga di sekitar GC_01 / GC_02, kotak di sekitar EX_01 bagian dangkal
    let p_gc = pg(1, true, &[[400000.0, 8000000.0], [400045.0, 8000000.0], [400020.0, 8000040.0]]);
    let p_ex = pg(2, true, &[[400095.0, 8000095.0], [400112.0, 8000095.0], [400112.0, 8000112.0], [400095.0, 8000112.0]]);
    vec![
        ("semua", FilterBor::default(), None, t()),
        ("id", f("EX ; gc_01", "", "", "", None), None, t()),
        ("kadar", f("", "", "", "", Some(("0.5", "5"))), None, t()),
        ("kadar_min", f("", "", "", "", Some(("2", ""))), None, t()),
        ("rl", f("", "", "200", "225", None), None, t()),
        ("ore_ada", FilterBor { ore: "ada".into(), ..Default::default() }, None, t()),
        ("kosong", f("TIDAKADA", "", "", "", None), None, t()),
        ("kp_eks", f("GC", "", "", "", Some(("1", "2"))), Some("eks"), t()),
        ("kp_gc", FilterBor::default(), Some("gc"), t()),
        ("geo_sap_and", FilterBor::default(), None, geo(&["SAP", "AND"])),
        ("geo_tanpa_data", FilterBor::default(), None, geo(&["", "TUF"])),
        ("geo_kadar", f("", "", "", "", Some(("0.5", ""))), None, geo(&["SAP", "AND;TUF", "Q\"\"V"])),
        ("poli_gc", FilterBor::default(), None, FilterPos { poly: vec![p_gc.clone()], ..Default::default() }),
        ("poli_dua", FilterBor::default(), None, FilterPos { poly: vec![p_gc.clone(), p_ex.clone()], ..Default::default() }),
        ("poli_mati", FilterBor::default(), None, FilterPos { poly: vec![pg(1, false, &p_gc.pts), p_ex.clone()], ..Default::default() }),
        ("poli_pon_mati", FilterBor::default(), None, FilterPos { pon: false, poly: vec![p_ex.clone()], ..Default::default() }),
        ("poli_geo_kp", FilterBor::default(), Some("eks"), FilterPos { gc: "Lith".into(), codes: Some(vec!["AND".into()]), poly: vec![p_ex.clone()], ..Default::default() }),
    ]
}

fn jalankan(p: &Project, fl: &FilterBor, hanya: Option<&str>, f2: &FilterPos) -> Vec<(String, String)> {
    let kp = &p.lap.kampanye;
    let on: Vec<bool> = kp.list.iter().map(|c| c.on).collect();
    let c = hanya.and_then(|id| kp.get(id));
    let lolos = |h: &oreworks::model::Lubang| match c {
        Some(c) => kp.anggota(c, h, 0),
        None => fl.lolos(h, kp, &on),
    };
    // HTML: `ivPass` terbungkus KP.hanya tidak mengenai closure f2exp → filter kadar / topo tetap berlaku pada ekspor kampanye
    let ga: HashMap<&str, &Vec<oreworks::model::Iv>> = oreworks::ekspor::interval_aktif(p, &|i| p.dataset[i].on, |d| &d.geo).into_iter().collect();
    let uji = oreworks::poligon::penguji(f2, &ga, None, None, p.origin);
    let pos = f2.aktif(false).then_some(&uji as &dyn Fn(&oreworks::model::Lubang, [f64; 3], f64) -> bool);
    let ivl = |h: &oreworks::model::Lubang, f: f64, t: f64| iv_lolos(fl, None, pos, None, h, f, t);
    let nama = |h: &oreworks::model::Lubang| kp.dasar(h).map(|k| k.nm.clone()).unwrap_or_default();
    let r = ekspor_terfilter(p, &|i| p.dataset[i].on, &lolos, &ivl, &nama);
    r.berkas.into_iter().map(|(n, s)| (n.to_string(), s)).collect()
}

#[test]
fn ekspor_sama_dengan_html() {
    let dir = std::env::temp_dir().join(format!("owrs_eks_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let berkas = project(&dir);
    let p = Project::buka(&berkas).unwrap();
    if let Ok(d) = std::env::var("OW_UJI_TULIS") {
        std::fs::copy(&berkas, std::path::Path::new(&d).join("ekspor.owproj")).unwrap();
        let k: Vec<_> = kasus()
            .iter()
            .map(|(n, f, h, f2)| serde_json::json!({"n": n, "flid": f.id, "flbe": f.bench, "flr0": f.rl0, "flr1": f.rl1, "flore": f.ore, "gf": f.kadar, "g0": f.g0, "g1": f.g1, "hanya": h, "f2": f2.json()}))
            .collect();
        std::fs::write(std::path::Path::new(&d).join("ekspor.json"), serde_json::to_string(&k).unwrap()).unwrap();
    }
    let acuan: HashMap<&str, Vec<(&str, &str)>> = ACUAN.iter().map(|(n, v)| (*n, v.to_vec())).collect();
    let mut gagal = vec![];
    for (n, fl, h, f2) in kasus() {
        let rs = jalankan(&p, &fl, h, &f2);
        let html = &acuan[n];
        let sama = rs.len() == html.len() && rs.iter().zip(html).all(|(a, b)| a.0 == b.0 && a.1 == b.1);
        if !sama {
            gagal.push(format!("{n}:\nRust {rs:#?}\nHTML {html:#?}"));
        }
    }
    std::fs::remove_dir_all(&dir).ok();
    assert!(gagal.is_empty(), "{}", gagal.join("\n"));
}
