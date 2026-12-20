//! Paritas Sayatan + block model Pit Studio HTML 0.1.39 (a48: `sy2Blocks`, ringkasan ore / waste `SY2.sum`): demo K (prepK) +
//! `data/demo_k.mdl` (jendela yang dimuat gtEnsure direkam apa adanya). Kunci `data/sayatan/say2_k.json.gz` dari `ekspor_say2.js`.
mod umum;
use indexmap::IndexMap;
use ps_core::mdl::ModelBlok;
use ps_core::sayatan::{say_geo, sy2_blocks, sy2_ringkas};
use serde_json::Value;

fn f(v: &Value) -> f64 {
    v.as_f64().unwrap_or(f64::NAN)
}
fn vf(v: &Value) -> Vec<f64> {
    v.as_array().unwrap().iter().map(f).collect()
}
fn v32(v: &Value) -> Vec<f32> {
    vf(v).into_iter().map(|x| x as f32).collect()
}

#[test]
fn say2_sama_dengan_html() {
    let h = umum::json("sayatan/say2_k.json");
    let mm = &h["M"];
    let mut num = IndexMap::new();
    num.insert("au".to_string(), v32(&mm["g"]));
    let m = ModelBlok::dari_larik(vf(&mm["x"]), vf(&mm["y"]), vf(&mm["z"]), v32(&mm["sx"]), v32(&mm["sy"]), v32(&mm["sz"]), num);
    let kadar = v32(&mm["g"]);
    let sga = if mm["sg"].is_null() { None } else { Some(v32(&mm["sg"])) };
    let aturan: Vec<(f64, Option<f64>)> = h["rules"].as_array().unwrap().iter().map(|r| (f(&r["lo"]), r["hi"].as_f64())).collect();
    let kelas = |g: f64| -> i32 {
        if g.is_nan() {
            return -1;
        }
        aturan.iter().position(|&(lo, hi)| g >= lo && hi.is_none_or(|x| g < x)).map_or(-1, |i| i as i32)
    };
    let sgc = f(&h["sgc"]);
    for (gi, g) in h["G"].as_array().unwrap().iter().enumerate() {
        let geo = say_geo([f(&g["a"][0]), f(&g["a"][1])], [f(&g["b"][0]), f(&g["b"][1])], f(&g["off"])).unwrap();
        assert_eq!(geo.l, f(&g["geo"]["L"]), "G{gi} L");
        let blk = sy2_blocks(&m, &kadar, &geo);
        let hb = g["blk"].as_array().unwrap();
        assert_eq!(blk.len(), hb.len(), "G{gi}: jumlah blok");
        for (a, b) in blk.iter().zip(hb) {
            let ok = a.d0 == f(&b[0]) && a.d1 == f(&b[1]) && a.z0 == f(&b[2]) && a.z1 == f(&b[3]) && a.b as f64 == f(&b[5]) && (a.g == f(&b[4]) || (a.g.is_nan() && b[4].is_null()));
            assert!(ok, "G{gi}: blok {a:?} vs {b}");
        }
        let tp = vf(&g["tp"]);
        let ds = vf(&g["ds"]);
        let r = sy2_ringkas(&blk, geo.l, Some(&tp), Some(&ds), &kelas, sga.as_deref(), sgc);
        let s = &g["sum"];
        assert_eq!((r.oa, r.g, r.wa, r.ot), (f(&s["oa"]), f(&s["g"]), f(&s["wa"]), f(&s["ot"])), "G{gi}: ringkasan");
    }
}
