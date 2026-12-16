//! Ujung ke ujung: proyek demo K (`data/demo_k.json`) + berkas block model demo (`data/demo_k.mdl`, rekaan, diekspor dari
//! HTML) dibaca penuh oleh pembaca native → cadangan per blok tambang dibandingkan dengan MB.R HTML 0.1.39
//! (`data/cadangan/cadangan_k.json`, cara pusat dengan TIN presisi).
mod umum;
use ps_core::{Proyek, cadangan, mdl};
use serde_json::Value;

#[test]
fn demo_k_dari_berkas_mdl() {
    let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data");
    let p = Proyek::dari_json(&std::fs::read_to_string(dir.join("demo_k.json")).unwrap()).unwrap();
    let s = cadangan::siapkan(&p).unwrap();
    assert!(s.topo.is_some() && s.desain.is_some(), "permukaan presisi");
    let mut f = umum::mdl("demo_k.mdl");
    let m = mdl::baca_mdl(&mut f, "demo_k.mdl", &mdl::OpsiMdl::default(), &mut |_, _, _| {}).unwrap();
    let h = s.hitung(Some(&m)).unwrap();
    let e: Value = umum::json("cadangan/cadangan_k.json");
    let e = e["pusat_tin"]["L"].as_array().unwrap();
    assert_eq!(h.blok.len(), e.len());
    let mut beda = Vec::new();
    let (mut o1, mut o2, mut w1, mut w2) = (0.0, 0.0, 0.0, 0.0);
    for (o, x) in h.blok.iter().zip(e) {
        assert_eq!(o.key(), x["key"].as_str().unwrap());
        o1 += o.ore;
        o2 += x["ore"].as_f64().unwrap();
        w1 += o.wv;
        w2 += x["wv"].as_f64().unwrap();
        for (k, v) in [("vol", o.vol), ("ore", o.ore), ("met", o.met), ("bw", o.bw), ("unc", o.unc), ("wv", o.wv)] {
            let ex = x[k].as_f64().unwrap();
            if (v - ex).abs() > 1e-9 * ex.abs().max(1.0) {
                beda.push(format!("{} {k} {v} vs {ex}", o.key()));
            }
        }
    }
    // masukan jadwal otomatis (data/jadwal/input.json = plBlocks HTML) harus sama dengan hasil cadangan native
    let inp: Value = serde_json::from_str(&std::fs::read_to_string(dir.join("jadwal/input.json")).unwrap()).unwrap();
    let ib = inp["blok"].as_array().unwrap();
    assert_eq!(ib.len(), h.blok.len(), "jumlah blok jadwal");
    for (o, x) in h.blok.iter().zip(ib) {
        assert_eq!(o.key(), x["key"].as_str().unwrap());
        for (k, v) in [
            ("vol", o.vol),
            ("ore", o.ore),
            ("met", o.met),
            ("g", o.g),
            ("waste", o.waste),
            ("wv", o.wv),
            ("i0", o.i0 as f64),
            ("i1", o.i1 as f64),
            ("j0", o.j0 as f64),
            ("j1", o.j1 as f64),
        ] {
            let ex = x[k].as_f64().unwrap();
            if (v - ex).abs() > 1e-9 * ex.abs().max(1.0) {
                beda.push(format!("jadwal {} {k} {v} vs {ex}", o.key()));
            }
        }
    }
    println!("ore native {o1:.1} html {o2:.1} · waste BCM native {w1:.1} html {w2:.1}");
    assert!(beda.is_empty(), "{} selisih:\n{}", beda.len(), beda[..beda.len().min(15)].join("\n"));
}
