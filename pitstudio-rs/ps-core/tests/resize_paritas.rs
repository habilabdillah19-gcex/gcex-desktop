//! Paritas Edit pit → Push Back / Shrinkage (a6 runResize Pit Studio HTML 0.1.50) pada demo K: pit Desain baru (dengan /
//! tanpa jalan) digeser seluruhnya atau di dalam poligon zona; termasuk galat lantai minimum dan bench tambahan ke atas.
//! Kunci `data/edit/resize_k.json.gz` dibuat `ekspor_resize.js` (Chromium).
mod umum;
use ps_core::desain::edit_resize;
use serde_json::Value;

fn f(v: &Value) -> f64 {
    v.as_f64().unwrap_or(f64::NAN)
}
fn pts3(v: &Value) -> Vec<[f64; 3]> {
    v.as_array().unwrap().iter().map(|p| [f(&p[0]), f(&p[1]), f(&p[2])]).collect()
}
fn sama(a: f64, b: &Value) -> bool {
    if a.is_nan() { b.is_null() } else { b.as_f64() == Some(a) }
}

#[test]
fn resize_sama_dengan_html() {
    umum::kunci_baru();
    banding("edit/resize_k.json");
}

/// Pit terbuka (tanpa lantai tertutup, mis. staging yang menempel pit lain): cincin acuan dari penampang permukaan (`tinSec`).
/// Dulu ditolak native; di HTML sampai 0.1.48 permukaannya hilang (volume 0). Kunci: `ekspor_resize_buka.js` (HTML 0.1.50).
#[test]
fn resize_pit_terbuka_sama_dengan_html() {
    umum::kunci_baru();
    banding("edit/resize_buka.json");
    for sk in umum::json("edit/resize_buka.json").as_array().unwrap() {
        assert!(sk["terbuka"] == true && f(&sk["out"]["vol"]) > 1e5, "{}", sk["nm"]);
        assert_eq!(f(&sk["out"]["vol"]) > f(&sk["v0"]), sk["kind"] == "push", "{}", sk["nm"]);
    }
}

fn banding(berkas: &str) {
    let k = umum::json(berkas);
    let mut pj = umum::json("proyek/k.pit.json");
    let mut beda: Vec<String> = Vec::new();
    // KTM a92 global di halaman HTML: bertambah sepanjang skenario (urutan kunci)
    let mut ktm: Vec<ps_core::desain::kt::KtM> = Vec::new();
    for sk in k.as_array().unwrap() {
        let nm = sk["nm"].as_str().unwrap();
        pj["rOn"] = sk["ron"].clone();
        let l: Vec<Vec<[f64; 3]>> = sk["L"].as_array().unwrap().iter().map(pts3).collect();
        let zona: Option<Vec<Vec<[f64; 2]>>> = sk["Z"].as_array().map(|z| z.iter().map(|r| r.as_array().unwrap().iter().map(|p| [f(&p[0]), f(&p[1])]).collect()).collect());
        let push = sk["kind"] == "push";
        let d = f(&sk["d"]);
        let ktm0 = ktm.clone();
        let r = edit_resize::ubah_ukuran(&pj, &l, push, d, zona.as_deref(), &mut ktm);
        match (&r, sk["galat"].as_str()) {
            (Err(g), Some(kg)) => {
                if g != kg {
                    beda.push(format!("{nm}: galat «{g}» vs «{kg}»"));
                }
                continue;
            }
            (Err(g), None) => {
                beda.push(format!("{nm}: galat {g}"));
                continue;
            }
            (Ok(_), Some(kg)) => {
                beda.push(format!("{nm}: tanpa galat, kunci «{kg}»"));
                continue;
            }
            _ => {}
        }
        let h = r.unwrap();
        let o = &sk["out"];
        let os = o["S"].as_array().unwrap();
        println!("{nm}: S {} vs {} · n {} vs {} · zmin {} vs {} · aF {} vs {}", h.s.len(), os.len(), h.n, o["n"], h.zmin, o["zmin"], h.a_f, sk["res"]["aF"]);
        if h.n as f64 != f(&o["n"]) || !sama(h.zmin, &o["zmin"]) {
            beda.push(format!("{nm}: n/zmin beda"));
        }
        if !sama(h.a_f, &sk["res"]["aF"]) || !sama(h.a_f0, &sk["res"]["aF0"]) || !sama(h.rl, &sk["res"]["rl"]) {
            beda.push(format!("{nm}: aF/aF0/rl {} {} {} vs {} {} {}", h.a_f, h.a_f0, h.rl, sk["res"]["aF"], sk["res"]["aF0"], sk["res"]["rl"]));
        }
        if h.s.len() != os.len() {
            beda.push(format!("{nm}: jumlah string {} vs {}", h.s.len(), os.len()));
        }
        let mut nb = 0;
        for (i, (a, b)) in h.s.iter().zip(os).enumerate() {
            if a.0 != b["t"].as_str().unwrap() || !sama(a.1, &b["z"]) || a.2 != pts3(&b["pts"]) {
                if nb < 4 {
                    let kp = pts3(&b["pts"]);
                    let j = a.2.iter().zip(&kp).position(|(x, y)| x != y);
                    beda.push(format!("{nm}: string {i} {} z{} n{} vs {} z{} n{} · titik beda pertama {:?}: {:?} vs {:?}", a.0, a.1, a.2.len(), b["t"], b["z"], kp.len(), j, j.map(|j| a.2[j]), j.map(|j| kp[j])));
                }
                nb += 1;
            }
        }
        if nb > 0 {
            beda.push(format!("{nm}: {nb} string beda"));
        }
        let foot: Vec<Vec<[f64; 2]>> = o["foot"].as_array().unwrap().iter().map(|r| r.as_array().unwrap().iter().map(|p| [f(&p[0]), f(&p[1])]).collect()).collect();
        if h.foot != foot {
            beda.push(format!("{nm}: foot beda ({} vs {} cincin)", h.foot.len(), foot.len()));
        }
        let mut ktm1 = ktm0.clone();
        match ps_core::pit_final::ubah_ukuran(&pj, &l, push, d, zona.as_deref(), &mut ktm1) {
            Ok((pf, _)) => {
                let kv = f(&o["vol"]);
                if (pf.vol.tot - kv).abs() > 1e-6 * kv.abs().max(1.0) {
                    beda.push(format!("{nm}: vol {} vs {}", pf.vol.tot, kv));
                }
            }
            Err(g) => beda.push(format!("{nm}: pit_final galat {g}")),
        }
        if false {
            beda.push(format!("{nm}: foot beda ({} vs {} cincin)", h.foot.len(), foot.len()));
        }
    }
    assert!(beda.is_empty(), "{} beda:\n{}", beda.len(), beda.join("\n"));
}
