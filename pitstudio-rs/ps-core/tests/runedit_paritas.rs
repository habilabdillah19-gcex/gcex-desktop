//! Paritas a6 runEdit (bentuk ulang bench di bawah string terpilih, tanpa jalan) vs Pit Studio HTML 0.1.50.
//! Kunci: data/edit/runedit_k.json.gz (perekam data/edit/ekspor_runedit.js).
mod umum;
use serde_json::Value;

fn p3s(v: &Value) -> Vec<[f64; 3]> {
    v.as_array().unwrap().iter().map(|p| [p[0].as_f64().unwrap(), p[1].as_f64().unwrap(), p[2].as_f64().unwrap()]).collect()
}

#[test]
fn bentuk_ulang_sama_dengan_html() {
    umum::kunci_baru();
    cocokkan("edit/runedit_k.json");
}

/// Jalan lama mulai di bawah string terpilih (edRoadBelow; HTML 0.1.50, `ekspor_runedit.js … bawah`)
#[test]
fn jalan_di_bawah_string_sama_dengan_html() {
    umum::kunci_baru();
    let d = umum::json("edit/runedit_b.json");
    assert!(d.as_array().unwrap().iter().any(|c| !c["low"].is_null()), "kunci tidak memicu edRoadBelow");
    cocokkan("edit/runedit_b.json");
}

fn cocokkan(kunci: &str) {
    let pj0 = umum::json("proyek/k.pit.json");
    let d = umum::json(kunci);
    let mut e = Vec::new();
    for c in d.as_array().unwrap() {
        let nm = c["nm"].as_str().unwrap();
        let mut pj = pj0.clone();
        pj["rOn"] = Value::Bool(c["ron"].as_bool().unwrap_or(false));
        let l: Vec<Vec<[f64; 3]>> = c["L"].as_array().unwrap().iter().map(p3s).collect();
        let au = ps_core::desain::edit::uji_auto(&l, c["sel"].as_u64().unwrap() as usize);
        let ha = if c["au"].is_null() { None } else { Some(([c["au"]["p"][0].as_f64().unwrap(), c["au"]["p"][1].as_f64().unwrap()], c["au"]["dir"].as_f64().unwrap())) };
        if au != ha {
            e.push(format!("{nm}: autoRamp {au:?} vs {ha:?}"));
        }
        let r = ps_core::desain::edit::bentuk_ulang(&pj, &l, c["sel"].as_u64().unwrap() as usize, &p3s(&c["pts"]), c["type"] == "toe", c["eup"].as_bool().unwrap(), c["ekeep"].as_bool().unwrap(), c["eadp"].as_bool().unwrap_or(true));
        let o = &c["out"];
        let r = match r {
            Ok(r) => r,
            Err(x) => {
                e.push(format!("{nm}: galat {x}"));
                continue;
            }
        };
        let hs = o["S"].as_array().unwrap();
        if r.s.len() != hs.len() {
            e.push(format!("{nm}: jumlah string {} vs {}", r.s.len(), hs.len()));
        }
        for (i, (a, h)) in r.s.iter().zip(hs).enumerate() {
            if a.0 != h["t"].as_str().unwrap() || a.1 != h["z"].as_f64().unwrap() || a.2 != p3s(&h["pts"]) {
                e.push(format!("{nm}: string #{i} {} RL {} vs {} RL {}", a.0, a.1, h["t"], h["z"]));
            }
        }
        let hf: Vec<Vec<[f64; 2]>> = o["foot"].as_array().unwrap().iter().map(|r| r.as_array().unwrap().iter().map(|p| [p[0].as_f64().unwrap(), p[1].as_f64().unwrap()]).collect()).collect();
        if r.foot != hf {
            e.push(format!("{nm}: tapak"));
        }
        if r.zmin != o["zmin"].as_f64().unwrap() || r.n != o["n"].as_u64().unwrap() as usize {
            e.push(format!("{nm}: zmin {} n {} vs {} {}", r.zmin, r.n, o["zmin"], o["n"]));
        }
    }
    assert!(e.is_empty(), "{} beda:\n{}", e.len(), e.iter().take(30).cloned().collect::<Vec<_>>().join("\n"));
}
