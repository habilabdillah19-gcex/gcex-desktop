//! Uji kesetaraan pembaca `.owproj` terhadap angka versi HTML, untuk project nyata milik pengguna.
//! Project dan angka harapannya TIDAK disimpan di repo (aturan repo: tanpa data proyek nyata);
//! keduanya ditunjuk lewat variabel lingkungan:
//!
//!   OW_PROJ=/path/project.owproj OW_HARAP=/path/harap.json cargo test --release -- --nocapture
//!
//! `harap.json` (semua kunci opsional kecuali `permukaan`):
//!   {"origin":[E,N,RL], "permukaan":[["nama",jumlah_segitiga],...], "semua_permukaan_tersembunyi":true,
//!    "wireframe_segitiga":[n,...], "dataset":[["nama",jumlah_lubang,on,pemetaan],...],
//!    "lubang_pertama":{"id":"..","collar":[E,N,RL],"kedalaman":m}, "orto":n, "gis":n, "fitur_pemetaan":n}
//! Angka diambil dari versi HTML: SF[i].tin.T.length/3, WI[i].t.length/3, DS[i].holes.length.
use oreworks::{model::Project, tin::tin};
use serde_json::Value;
use std::time::Instant;

#[test]
fn sama_dengan_html() {
    let (Ok(p), Ok(h)) = (std::env::var("OW_PROJ"), std::env::var("OW_HARAP")) else {
        eprintln!("OW_PROJ / OW_HARAP tidak diset, uji dilewati");
        return;
    };
    let harap: Value = serde_json::from_str(&std::fs::read_to_string(h).expect("baca harap")).expect("json harap");
    let f = |v: &Value| v.as_f64().unwrap();
    let t0 = Instant::now();
    let pr = Project::buka(p.as_ref()).expect("buka project");
    eprintln!("baca + dekode: {:?}", t0.elapsed());
    if let Some(o) = harap.get("origin").and_then(Value::as_array) {
        assert_eq!(pr.origin, [f(&o[0]), f(&o[1]), f(&o[2])]);
    }
    let ps = harap["permukaan"].as_array().expect("permukaan");
    assert_eq!(pr.permukaan.len(), ps.len());
    let sembunyi = harap.get("semua_permukaan_tersembunyi").and_then(Value::as_bool).unwrap_or(false);
    for (s, e) in pr.permukaan.iter().zip(ps) {
        let (nm, n) = (e[0].as_str().unwrap(), e[1].as_u64().unwrap() as usize);
        let t1 = Instant::now();
        let t = tin(s, pr.origin).expect("tin");
        eprintln!("{:45} {:>7} segitiga  {:?}  mask={}", s.nm, t.t.len() / 3, t1.elapsed(), t.dimask);
        assert_eq!(s.nm, nm);
        assert_eq!(t.t.len() / 3, n, "{nm}");
        if sembunyi {
            assert!(!s.on, "{nm} seharusnya tersembunyi");
        }
    }
    if let Some(w) = harap.get("wireframe_segitiga").and_then(Value::as_array) {
        assert_eq!(pr.wireframe.len(), w.len());
        for (m, n) in pr.wireframe.iter().zip(w) {
            assert_eq!(m.t.len() / 3, n.as_u64().unwrap() as usize);
            assert_eq!(m.v.len() % 3, 0);
        }
    }
    if let Some(d) = harap.get("dataset").and_then(Value::as_array) {
        let n: Vec<_> = pr.dataset.iter().map(|d| (d.nm.clone(), d.lubang.len(), d.on, d.pemetaan)).collect();
        eprintln!("dataset {n:?}");
        let e: Vec<_> = d
            .iter()
            .map(|x| (x[0].as_str().unwrap().to_string(), x[1].as_u64().unwrap() as usize, x[2].as_bool().unwrap(), x[3].as_bool().unwrap()))
            .collect();
        assert_eq!(n, e);
    }
    if let Some(l) = harap.get("lubang_pertama") {
        let h = &pr.dataset[0].lubang[0];
        assert_eq!(h.id, l["id"].as_str().unwrap());
        let c = [h.p[0][0] + pr.origin[0], h.p[0][1] + pr.origin[1], h.p[0][2] + pr.origin[2]];
        for k in 0..3 {
            assert!((c[k] - f(&l["collar"][k])).abs() < 1e-3, "{c:?}");
        }
        assert!((h.kedalaman() - f(&l["kedalaman"])).abs() < 0.05, "{}", h.kedalaman());
        assert_eq!(h.au.len(), h.p.len() - 1);
    }
    let cek = |k: &str, n: usize| {
        if let Some(e) = harap.get(k).and_then(Value::as_u64) {
            assert_eq!(n, e as usize, "{k}");
        }
    };
    cek("orto", pr.lap.orto.len());
    cek("gis", pr.lap.gis.len());
    cek("fitur_pemetaan", pr.lap.pemetaan.fitur.len());
}
