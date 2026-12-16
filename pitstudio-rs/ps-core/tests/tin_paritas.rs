//! Paritas permukaan TIN presisi native terhadap Pit Studio HTML 0.1.39 (pxTopoFn / pxDesFn demo K):
//! `data/tin/tin_k.json` dibuat `data/tin/ekspor_tin.js` (Playwright, butuh `sch.js` dari folder skrip ekspor).
mod umum;
use ps_core::tin;
use serde_json::Value;

fn titik(v: &Value) -> Vec<Vec<[f64; 3]>> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|l| {
            l.as_array()
                .unwrap()
                .iter()
                .map(|p| {
                    let a = p.as_array().unwrap();
                    let f = |i: usize| a[i].as_f64().unwrap_or(f64::NAN);
                    [f(0), f(1), f(2)]
                })
                .collect()
        })
        .collect()
}
fn arr(v: &Value) -> Vec<f64> {
    v.as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect()
}

#[test]
fn tin_sama_dengan_html() {
    let d: Value = umum::json("tin/tin_k.json");
    let ft = tin::dari_string(&titik(&d["topoL"])).expect("tin topo");
    let tn = &d["des"]["tin"];
    let tri: Vec<u32> = arr(&tn["T"]).iter().map(|&v| v as u32).collect();
    let fd = tin::tinz_tri(&arr(&tn["X"]), &arr(&tn["Y"]), &arr(&tn["Z"]), &tri).expect("tin desain");
    assert_eq!(ft.nt, 129_543, "jumlah segitiga topografi");
    assert_eq!(fd.nt, 59_883, "jumlah segitiga desain");
    let mut beda = Vec::new();
    for (i, q) in d["P"].as_array().unwrap().iter().enumerate() {
        let (x, y) = (q[0].as_f64().unwrap(), q[1].as_f64().unwrap());
        for (nm, f, h) in [("topo", &ft, &d["zt"][i]), ("desain", &fd, &d["zd"][i])] {
            let a = f.z(x, y);
            if a != h.as_f64() {
                beda.push(format!("{nm} #{i} ({x}, {y}): native {a:?} html {h}"));
            }
        }
    }
    assert!(beda.is_empty(), "{} selisih, mis.:\n{}", beda.len(), beda[..beda.len().min(10)].join("\n"));
}
