//! Paritas a22 Trim Topografi (+ a20 trSplit) dengan Pit Studio HTML 0.1.39: garis hasil ttSplitL dan segitiga TIN yang tersisa
//! identik. Kunci `data/trim/trim_k.json.gz` dari `ekspor_trim.js` (demo K, 4 poligon dalam / luar).
mod umum;
use ps_core::trim_topo::terapkan;
use serde_json::Value;

fn pts(v: &Value) -> Vec<Vec<[f64; 3]>> {
    v.as_array().unwrap().iter().map(|l| l.as_array().unwrap().iter().map(|p| [p[0].as_f64().unwrap(), p[1].as_f64().unwrap(), p[2].as_f64().unwrap()]).collect()).collect()
}

#[test]
fn trim_topo_sama_dengan_html() {
    let k = umum::json("trim/trim_k.json");
    let pj = umum::json("proyek/k.pit.json");
    let isi = ps_core::proyek_pit::isi(&pj);
    let topo = &isi.topo[0].l;
    let ks: [(&str, Vec<[f64; 2]>, bool); 4] = [
        ("kotak_luar", vec![[500800.0, 9100500.0], [501000.0, 9100500.0], [501000.0, 9100700.0], [500800.0, 9100700.0]], true),
        ("kotak_dalam", vec![[500800.0, 9100500.0], [501000.0, 9100500.0], [501000.0, 9100700.0], [500800.0, 9100700.0]], false),
        ("segi5_luar", vec![[500650.0, 9100450.0], [501050.0, 9100420.0], [501150.0, 9100650.0], [500900.0, 9100800.0], [500600.0, 9100700.0]], true),
        ("L_dalam", vec![[500700.0, 9100500.0], [500950.0, 9100500.0], [500950.0, 9100560.0], [500760.0, 9100560.0], [500760.0, 9100750.0], [500700.0, 9100750.0]], false),
    ];
    let mut beda = Vec::new();
    for (nm, ring, keep_in) in ks {
        let d = &k[nm];
        let h = terapkan(topo, &ring, keep_in, isi.o).unwrap();
        if h.l != pts(&d["L"]) {
            beda.push(format!("{nm}: garis {} vs {}", h.l.len(), d["L"].as_array().unwrap().len()));
        }
        let t: Vec<u32> = d["T"].as_array().unwrap().iter().map(|x| x.as_u64().unwrap() as u32).collect();
        if h.tin.t != t {
            beda.push(format!("{nm}: segitiga {} vs {}", h.tin.t.len() / 3, t.len() / 3));
        }
        if Some(h.tin.z0) != d["z0"].as_f64() || Some(h.tin.z1) != d["z1"].as_f64() {
            beda.push(format!("{nm}: z0/z1"));
        }
    }
    assert!(beda.is_empty(), "{}", beda.join("\n"));
}
