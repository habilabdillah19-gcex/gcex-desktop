//! Paritas Sayatan Pit Studio HTML 0.1.39 (`a30_sayatan`: sayGeo / sayProfiles / sayX / sayCsv) demo K tanpa & dengan jalan.
//! Kunci `data/sayatan/sayatan_k.json.gz` dibuat `data/sayatan/ekspor_sayatan.js`; permukaan desain dari `data/desain/permukaan_k.json`.
mod umum;
use ps_core::permukaan_pit::surf_of;
use ps_core::sayatan::{Permukaan, StringSayat, say_csv, say_geo, say_profiles};
use ps_core::tin_pit::{grid_of, grid_z, tin_from, topo_z};
use serde_json::Value;

fn f(v: &Value) -> f64 {
    v.as_f64().unwrap_or(f64::NAN)
}
fn pts3(v: &Value) -> Vec<[f64; 3]> {
    v.as_array().unwrap().iter().map(|p| [f(&p[0]), f(&p[1]), f(&p[2])]).collect()
}
fn p2(v: &Value) -> [f64; 2] {
    [f(&v[0]), f(&v[1])]
}
fn sama(a: f64, b: &Value) -> bool {
    if a.is_nan() { b.is_null() } else { b.as_f64() == Some(a) }
}

#[test]
fn sayatan_sama_dengan_html() {
    let h = umum::json("sayatan/sayatan_k.json");
    let pm = umum::json("desain/permukaan_k.json");
    let pj = umum::json("proyek/k.pit.json");
    let o = [f(&pm["O"][0]), f(&pm["O"][1]), f(&pm["O"][2])];
    let l: Vec<Vec<[f64; 3]>> = pj["topo"][0]["L"].as_array().unwrap().iter().map(pts3).collect();
    let gt = grid_of(&tin_from(&l, 0.0, false, o).unwrap(), None);
    let tz = |x: f64, y: f64| topo_z(&[&gt], x, y);
    let ztp = |x: f64, y: f64| grid_z(&gt, x, y);
    let mut beda = Vec::new();
    for nm in ["tanpa_jalan", "jalan"] {
        let k = &h[nm];
        let kp = &pm["kasus"][nm];
        assert_eq!(k["S"], kp["S"], "{nm}: S kunci sayatan = S permukaan_k");
        let s: Vec<(String, Vec<[f64; 3]>)> = k["S"].as_array().unwrap().iter().map(|q| (q["t"].as_str().unwrap().to_string(), pts3(&q["pts"]))).collect();
        let foot: Vec<Vec<[f64; 2]>> = kp["foot"].as_array().unwrap().iter().map(|r| r.as_array().unwrap().iter().map(p2).collect()).collect();
        let surf = surf_of(s.iter().map(|q| (q.0.as_str(), q.1.as_slice())), &foot, 0.0, false, true, &tz, o).unwrap();
        let zds = |x: f64, y: f64| grid_z(&surf.g, x, y);
        let ss: Vec<StringSayat> = s.iter().map(|q| StringSayat { t: &q.0, pts: &q.1 }).collect();
        for (gi, g) in k["G"].as_array().unwrap().iter().enumerate() {
            let geo = say_geo(p2(&g["a"]), p2(&g["b"]), f(&g["off"]));
            assert_eq!(geo.is_none(), g["geo"].is_null(), "{nm} G{gi}: geo null");
            let Some(geo) = geo else { continue };
            let hg = &g["geo"];
            for (a, b, w) in [(geo.l, &hg["L"], "L"), (geo.az, &hg["az"], "az"), (geo.a[0], &hg["a"][0], "a0"), (geo.b[1], &hg["b"][1], "b1")] {
                if !sama(a, b) {
                    beda.push(format!("{nm} G{gi} {w}: {a} vs {b}"));
                }
            }
            let po = &g["prof"]["out"];
            let prm: Vec<Permukaan> = po
                .as_array()
                .unwrap()
                .iter()
                .map(|q| Permukaan { id: q["id"].as_str().unwrap().into(), nm: q["nm"].as_str().unwrap().into(), z: if q["topo"].as_bool().unwrap() { &ztp } else { &zds }, topo: q["topo"].as_bool().unwrap() })
                .collect();
            let r = say_profiles(&geo, &prm, &tz, &ss, &[]);
            for (a, b) in r.out.iter().zip(po.as_array().unwrap()) {
                let bp = b["P"].as_array().unwrap();
                assert_eq!(a.z.len(), bp.len(), "{nm} G{gi} {}: n", a.id);
                let nb = a.z.iter().zip(bp).filter(|(x, y)| !sama(**x, y)).count();
                if nb > 0 {
                    beda.push(format!("{nm} G{gi} {}: {nb} RL beda", a.id));
                }
            }
            let hx = g["prof"]["X"].as_array().unwrap();
            if r.x.len() != hx.len() || r.x.iter().zip(hx).any(|(a, b)| !sama(a.d, &b["d"]) || !sama(a.z, &b["z"]) || a.t != b["t"].as_str().unwrap()) {
                beda.push(format!("{nm} G{gi}: X {} vs {}", r.x.len(), hx.len()));
            }
            if say_csv(&r) != g["csv"].as_str().unwrap() {
                beda.push(format!("{nm} G{gi}: csv beda"));
            }
        }
    }
    assert!(beda.is_empty(), "{} selisih:\n{}", beda.len(), beda[..beda.len().min(15)].join("\n"));
}
