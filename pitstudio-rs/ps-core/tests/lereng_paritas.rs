//! Overall slope aktual (`PitFinal::lereng_total`) vs Pit Studio HTML 0.1.49 `slopeStat` (a5) pada demo K, dan pit yang sama
//! setelah diimpor sebagai string tanpa tipe. Kunci `data/desain/lereng.json` (perekam `ekspor_lereng.js`).
mod umum;

#[test]
fn lereng_total_sama_dengan_html() {
    let k = umum::json("desain/lereng.json");
    let mut pj = umum::json("proyek/k.pit.json");
    // kunci direkam dari HTML 0.1.49, yang sudah memakai perbaikan cincin runtuh
    ps_core::desain::CINCIN_RUNTUH_SEPERTI_HTML.store(false, std::sync::atomic::Ordering::Relaxed);
    for c in k.as_array().unwrap() {
        pj["rOn"] = c["ron"].clone();
        let p = ps_core::pit_final::buat(&pj).unwrap();
        let l = p.lereng_total().unwrap();
        println!("{} {l:?} vol {} vs {}", c["nm"], p.vol.tot, c["vol"]);
        for (nm, a) in [("rata", l.rata), ("curam", l.curam), ("landai", l.landai)] {
            let b = c[nm].as_f64().unwrap();
            assert!((a - b).abs() < 1e-6, "{} {nm}: {a} vs {b}", c["nm"]);
        }
        // pit impor (tipe hilang) tetap terukur, dekat dengan pit asalnya
        let s: Vec<Vec<[f64; 3]>> = p.hasil.s.iter().map(|q| q.pts.clone()).collect();
        let (q, _) = ps_core::pit_final::muat(&pj, &s).unwrap();
        let i = q.lereng_total().unwrap();
        assert!((i.curam - l.curam).abs() < 1.5 && (i.rata - l.rata).abs() < 1.5, "impor {i:?} vs {l:?}");
    }
}
