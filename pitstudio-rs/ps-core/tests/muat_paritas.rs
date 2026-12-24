//! Paritas `edLoad` pit impor: `oldS` + `ktRestore` (a92) dan tapak `footOf` + `ktFootRings` vs Pit Studio HTML 0.1.45.
//! Kunci `data/edit/muat_k.json.gz` (perekam `ekspor_muat.js`): pit dinaikkan / dipotong lurus di topo / overcut / trim.
mod umum;
use serde_json::Value;

type P3 = [f64; 3];
fn f(v: &Value) -> f64 {
    v.as_f64().unwrap_or(f64::NAN)
}
fn p3s(v: &Value) -> Vec<P3> {
    v.as_array().unwrap().iter().map(|p| [f(&p[0]), f(&p[1]), f(&p[2])]).collect()
}

#[test]
fn muat_pit_impor_sama_dengan_html() {
    let pj = umum::json("proyek/k.pit.json");
    let k = umum::json("edit/muat_k.json");
    let mut beda = Vec::new();
    let (mut pulih, mut buka) = (0, 0usize);
    for c in k.as_array().unwrap() {
        let nm = c["nm"].as_str().unwrap();
        let l: Vec<Vec<P3>> = c["L"].as_array().unwrap().iter().map(p3s).collect();
        pulih += c["ktr"].as_u64().unwrap();
        let kr: Vec<Vec<[f64; 2]>> = c["rings"].as_array().unwrap().iter().map(|r| r.as_array().unwrap().iter().map(|p| [f(&p[0]), f(&p[1])]).collect()).collect();
        buka += kr.len();
        let r = ps_core::desain::edit::uji_foot_rings(&pj, &l).unwrap();
        if r != kr {
            beda.push(format!("{nm}: cincin terbuka {:?} vs {:?}", r.iter().map(|q| q.len()).collect::<Vec<_>>(), kr.iter().map(|q| q.len()).collect::<Vec<_>>()));
        }
        let h = match ps_core::desain::edit::dari_l(&pj, &l) {
            Ok(h) => h,
            Err(g) => {
                beda.push(format!("{nm}: galat {g}"));
                continue;
            }
        };
        for (i, (a, m)) in h.s.iter().zip(c["meta"].as_array().unwrap()).enumerate() {
            let kp = if c["S"][i].is_null() { l[i].clone() } else { p3s(&c["S"][i]) };
            if a.2 != kp {
                let j = a.2.iter().zip(&kp).position(|(x, y)| x != y);
                beda.push(format!("{nm}: string {i} n{} vs n{} beda di {j:?}", a.2.len(), kp.len()));
            }
            if a.1 != f(&m[0]) || Some(a.3) != m[1].as_bool() || Some(a.4) != m[3].as_bool() {
                beda.push(format!("{nm}: string {i} z/flat/closed {} {} {} vs {m}", a.1, a.3, a.4));
            }
        }
        let kf: Vec<Vec<[f64; 2]>> = c["foot"].as_array().unwrap().iter().map(|r| r.as_array().unwrap().iter().map(|p| [f(&p[0]), f(&p[1])]).collect()).collect();
        if h.foot != kf {
            beda.push(format!("{nm}: tapak {:?} vs {:?}", h.foot.iter().map(|r| r.len()).collect::<Vec<_>>(), kf.iter().map(|r| r.len()).collect::<Vec<_>>()));
        }
    }
    assert!(pulih >= 5 && buka >= 40, "kunci tidak memicu ktRestore / ktFootRings");
    assert!(beda.is_empty(), "{} beda:\n{}", beda.len(), beda.join("\n"));
}

/// a6 `edLoad` + a52: volume galian pit impor dan parameter terbaca (`estOld`) sama dengan HTML, juga di project tanpa bentuk awal
#[test]
fn volume_dan_parameter_pit_impor() {
    let mut pj = umum::json("proyek/k.pit.json");
    pj.as_object_mut().unwrap().remove("base");
    let pj = ps_core::proyek_pit::untuk_edit(&pj);
    let (k, l0) = (umum::json("edit/vol_impor.json"), umum::json("edit/muat_k.json"));
    let mut beda = Vec::new();
    for c in k.as_array().unwrap() {
        let q = l0.as_array().unwrap().iter().find(|q| q["nm"] == c["nm"]).unwrap();
        let l: Vec<Vec<P3>> = q["L"].as_array().unwrap().iter().map(p3s).collect();
        let (p, e) = ps_core::pit_final::muat(&pj, &l).unwrap();
        for (n, a, b) in [("vol", p.vol.tot, &c["vol"]), ("luas", p.vol.area, &c["luas"]), ("zmin", p.hasil.zmin, &c["zmin"]), ("H", e.est.h, &c["H"]), ("A", e.est.a, &c["A"]), ("B", e.est.b, &c["B"]), ("N", e.est.n, &c["N"])] {
            if b.is_null() != !a.is_finite() || (a.is_finite() && a != f(b)) {
                beda.push(format!("{} {n}: {a} vs {b}", c["nm"]));
            }
        }
    }
    assert!(beda.is_empty(), "{} beda:\n{}", beda.len(), beda.join("\n"));
}
