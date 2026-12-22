//! Paritas ekspor Rust vs HTML (kunci: tools/ekspor_hasil.py): byte-per-byte.
use base64::Engine;
use pso_core::{ekspor::*, model::Grid};
use serde_json::Value;
use std::io::Read;

fn kunci() -> Vec<Value> {
    let b = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../data/mesin/ekspor_k.json.gz")).unwrap();
    let mut s = String::new();
    flate2::read::GzDecoder::new(&b[..]).read_to_string(&mut s).unwrap();
    serde_json::from_str(&s).unwrap()
}
fn nan(v: &Value) -> Vec<f64> { v.as_array().unwrap().iter().map(|x| x.as_f64().unwrap_or(f64::NAN)).collect() }

#[test]
fn fixed_js() {
    assert_eq!(fmt_fixed(0.0625, 3), "0.063");
    assert_eq!(fmt_fixed(2.5, 0), "3");
    assert_eq!(fmt_fixed(-0.0001, 3), "-0.000");
    assert_eq!(fmt_fixed(1.005, 2), "1.00");
    assert_eq!(fmt_fixed(123456.7895, 3), "123456.789");
    assert_eq!(fmt_fixed(999.9996, 3), "1000.000");
}

#[test]
fn ekspor_identik() {
    for k in kunci() {
        let nama = k["nama"].as_str().unwrap();
        let mj = &k["M"];
        let mut m = Grid { nx: mj["nx"].as_u64().unwrap() as usize, ny: mj["ny"].as_u64().unwrap() as usize, nz: mj["nz"].as_u64().unwrap() as usize,
            dx: mj["dx"].as_f64().unwrap(), dy: mj["dy"].as_f64().unwrap(), dz: mj["dz"].as_f64().unwrap(), x0: mj["x0"].as_f64().unwrap(), y0: mj["y0"].as_f64().unwrap(), z0: mj["z0"].as_f64().unwrap(), ..Default::default() };
        m.topo = nan(&mj["topo"]);
        if !mj["pit"].is_null() { m.pit = Some(nan(&mj["pit"])); }
        m.grade = nan(&mj["grade"]).iter().map(|&x| x as f32).collect();
        if !mj["dens"].is_null() { m.dens = Some(nan(&mj["dens"]).iter().map(|&x| x as f32).collect()); }
        let shells: Vec<(String, Option<f64>, Vec<u8>)> = k["shells"].as_array().unwrap().iter().map(|s| (s["label"].as_str().unwrap().to_string(), s["rl"].as_f64(), s["mask"].as_str().unwrap().bytes().map(|b| b - b'0').collect())).collect();
        let masks: Vec<&[u8]> = shells.iter().map(|s| &s.2[..]).collect();
        let labels: Vec<&str> = shells.iter().map(|s| s.0.as_str()).collect();
        for per in k["per"].as_array().unwrap() {
            let pil = per["pil"].as_i64().unwrap() as usize;
            let sh = ShellEks { label: &shells[pil].0, rl: shells[pil].1, mask: &shells[pil].2 };
            let hf: Vec<(&str, &str)> = per["files"].as_array().unwrap().iter().map(|f| (f["n"].as_str().unwrap(), f["t"].as_str().unwrap())).collect();
            let r = ekspor_str(&m, &sh, "20-Dec-26");
            assert_eq!(hf[0], (format!("{}.str", r.nama).as_str(), r.str_.as_str()), "{nama} str");
            assert_eq!(hf[1], (format!("{}.dtm", r.nama).as_str(), r.dtm.as_str()), "{nama} dtm");
            let o = teks_outline(&m, &sh, "20-Dec-26");
            assert_eq!(hf[2], (format!("{}.str", o.nama).as_str(), o.teks.as_str()), "{nama} outline");
            assert_eq!((o.crest as u64, o.lantai as u64), (per["outline"]["crest"].as_u64().unwrap(), per["outline"]["lantai"].as_u64().unwrap()));
            let blok = ekspor_blok(&m, &labels, &masks);
            assert_eq!(hf[3], ("PSO_blok_tergali.csv", blok.as_str()), "{nama} blok");
            let dens = k["densitas"].as_f64().unwrap();
            let (nm, bytes, n) = bangun_mdl(&m, &masks, pil as i64, k["namaProyek"].as_str().unwrap(), dens);
            let eks = base64::engine::general_purpose::STANDARD.decode(per["mdl"].as_str().unwrap()).unwrap();
            assert_eq!(n as u64, per["mdlN"].as_u64().unwrap());
            assert_eq!(nm, per["mdlNama"].as_str().unwrap());
            assert!(bytes == eks, "{nama} mdl berbeda (panjang {} vs {})", bytes.len(), eks.len());
            let (_, b0, _) = bangun_mdl(&m, &[], -1, k["namaProyek"].as_str().unwrap(), dens);
            assert!(b0 == base64::engine::general_purpose::STANDARD.decode(per["mdl0"].as_str().unwrap()).unwrap(), "{nama} mdl tanpa shell");
            let wp: Vec<[f64; 2]> = per["wilP"].as_array().unwrap().iter().map(|p| [p[0].as_f64().unwrap(), p[1].as_f64().unwrap()]).collect();
            assert_eq!(ekspor_wilayah(&wp, m.z0 + m.nz as f64 * m.dz, "20-Dec-26"), per["wilayah"].as_str().unwrap().replace("PSO_wilayah,", "PSO_wilayah,").to_string().as_str().replace(&format!(",{}", "20-Dec-26"), ",20-Dec-26"), "{nama} wilayah");
        }
    }
}
