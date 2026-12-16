//! Paritas TIN topografi, permukaan pit, potongan topografi dan volume terhadap Pit Studio HTML 0.1.39
//! (kunci jawaban `data/desain/permukaan_k.json`, dibuat `data/desain/ekspor_permukaan.js` dari demo K tanpa jalan).
mod umum;
use ps_core::permukaan_pit::{potong_topo, surf_of, vol_of};
use ps_core::tin_pit::{Grid, grid_of, grid_z, tin_from, topo_z};
use serde_json::Value;

fn f(v: &Value) -> f64 {
    v.as_f64().unwrap_or(f64::NAN) // null = NaN
}
fn sama(a: f64, b: f64) -> bool {
    a == b || (a.is_nan() && b.is_nan())
}
fn pts3(v: &Value) -> Vec<[f64; 3]> {
    v.as_array().unwrap().iter().map(|p| [f(&p[0]), f(&p[1]), f(&p[2])]).collect()
}
fn u32s(v: &Value) -> Vec<u32> {
    v.as_array().unwrap().iter().map(|x| x.as_u64().unwrap() as u32).collect()
}
fn f64s(v: &Value) -> Vec<f64> {
    v.as_array().unwrap().iter().map(f).collect()
}
fn cek_grid(nm: &str, g: &Grid, h: &Value) {
    assert_eq!(g.x0, f(&h["x0"]), "{nm} x0");
    assert_eq!(g.y0, f(&h["y0"]), "{nm} y0");
    assert_eq!(g.cell, f(&h["cell"]), "{nm} cell");
    assert_eq!(g.nx as u64, h["nx"].as_u64().unwrap(), "{nm} nx");
    assert_eq!(g.ny as u64, h["ny"].as_u64().unwrap(), "{nm} ny");
    let z = f64s(&h["Z"]);
    assert_eq!(g.z.len(), z.len(), "{nm} jumlah Z");
    let beda = g.z.iter().zip(&z).filter(|(a, b)| !sama(**a as f64, **b)).count();
    assert_eq!(beda, 0, "{nm}: {beda} simpul grid berbeda");
}

#[test]
fn permukaan_pit_sama_dengan_html() {
    let h = umum::json("desain/permukaan_k.json");
    let pj = umum::json("proyek/k.pit.json");
    let o = [f(&h["O"][0]), f(&h["O"][1]), f(&h["O"][2])];

    // 1. topografi: tinFrom(L, 0) + gridOf
    let l: Vec<Vec<[f64; 3]>> = pj["topo"][0]["L"].as_array().unwrap().iter().map(pts3).collect();
    let topo = tin_from(&l, 0.0, false, o).unwrap();
    assert_eq!(topo.x.len() as u64, h["topo"]["n"].as_u64().unwrap(), "jumlah titik topo");
    assert_eq!(topo.t, u32s(&h["topo"]["T"]), "segitiga topo");
    assert_eq!((topo.z0, topo.z1), (f(&h["topo"]["z0"]), f(&h["topo"]["z1"])));
    let gt = grid_of(&topo, None);
    cek_grid("grid topo", &gt, &h["topo"]["G"]);
    let tz = |x: f64, y: f64| topo_z(&[&gt], x, y);

    for (nm, k) in h["kasus"].as_object().unwrap() {
        // 2. permukaan pit: surfOf(S, foot, 0, false)
        let s: Vec<(String, Vec<[f64; 3]>)> = k["S"].as_array().unwrap().iter().map(|q| (q["t"].as_str().unwrap().to_string(), pts3(&q["pts"]))).collect();
        let foot: Vec<Vec<[f64; 2]>> =
            k["foot"].as_array().unwrap().iter().map(|r| r.as_array().unwrap().iter().map(|p| [f(&p[0]), f(&p[1])]).collect()).collect();
        let t0 = std::time::Instant::now();
        let pm = surf_of(s.iter().map(|(t, p)| (t.as_str(), p.as_slice())), &foot, 0.0, false, true, &tz, o).unwrap();
        let ms = t0.elapsed().as_secs_f64() * 1e3;
        let hs = &k["surf"];
        assert_eq!(pm.tin.x.len(), hs["X"].as_array().unwrap().len(), "jumlah titik permukaan");
        assert!(pm.tin.x == f64s(&hs["X"]) && pm.tin.y == f64s(&hs["Y"]) && pm.tin.z == f64s(&hs["Z"]), "titik permukaan");
        assert_eq!(pm.tin.t, u32s(&hs["T"]), "segitiga permukaan (garis patah + tapak)");
        cek_grid("grid permukaan", &pm.g, &hs["G"]);

        // 3. pitMesh: potong di garis topografi
        let sp = potong_topo(&pm.tin, true, &tz);
        let n0 = pm.tin.x.len();
        assert_eq!(sp.x.len() as u64, k["split"]["n"].as_u64().unwrap(), "jumlah titik potong");
        assert!(sp.x[n0..] == f64s(&k["split"]["X"])[..] && sp.y[n0..] == f64s(&k["split"]["Y"])[..] && sp.z[n0..] == f64s(&k["split"]["Z"])[..]);
        assert_eq!(sp.t, u32s(&k["split"]["T"]), "segitiga potong");

        // 4. sampel topoZ / gridZ permukaan
        for q in k["smp"].as_array().unwrap() {
            let (x, y) = (f(&q[0]), f(&q[1]));
            assert!(sama(tz(x, y), f(&q[2])), "topoZ {x} {y}");
            assert!(sama(grid_z(&pm.g, x, y), f(&q[3])), "gridZ {x} {y}");
        }

        // 5. volume
        let v = vol_of(&foot, &pm.g, f(&k["zmin"]), f(&h["H"]), &tz, None);
        let hv = &k["vol"];
        assert_eq!((v.tot, v.area, v.cell), (f(&hv["tot"]), f(&hv["area"]), f(&hv["cell"])), "volume total / luas / sel");
        let rows = hv["rows"].as_array().unwrap();
        assert_eq!(v.rows.len(), rows.len());
        for (a, b) in v.rows.iter().zip(rows) {
            assert_eq!((a.lo, a.hi, a.v), (f(&b["lo"]), f(&b["hi"]), f(&b["v"])), "baris volume");
        }
        println!(
            "{nm}: topo {} segitiga · permukaan {} segitiga ({ms:.0} ms) · potong {} · volume {:.1} m³ · {} baris",
            topo.t.len() / 3,
            pm.tin.t.len() / 3,
            sp.t.len() / 3,
            v.tot,
            v.rows.len()
        );
    }
}
