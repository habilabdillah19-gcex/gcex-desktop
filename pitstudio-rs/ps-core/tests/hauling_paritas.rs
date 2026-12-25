//! Paritas Hauling Road (a15 `xrBuild`) vs Pit Studio HTML 0.1.45: alinyemen, profil RL, volume, string, permukaan, DXF, pesan
//! galat — pola Lurus / Berkelok / Zigzag / Spiral, dari ujung jalan pit atau titik klik (`data/hauling/ekspor_hauling.js`).
mod umum;
use ps_core::hauling::{Masukan, Pola, dxf_wajah};
use serde_json::Value;

fn f(v: &Value) -> f64 {
    v.as_f64().or_else(|| v.as_str().and_then(|s| s.parse().ok())).unwrap_or(f64::NAN)
}
fn p2(v: &Value) -> Option<[f64; 2]> {
    v.is_array().then(|| [f(&v[0]), f(&v[1])])
}

#[test]
fn hauling_road_sama_dengan_html() {
    let k = umum::json("hauling/hauling_k.json");
    let mut pit = Vec::new();
    for ron in [false, true] {
        let mut pj = umum::json("proyek/k.pit.json");
        pj["rOn"] = Value::Bool(ron);
        let h = ps_core::pit_final::buat(&pj).unwrap();
        pit.push((pj, h));
    }
    let mut beda: Vec<String> = Vec::new();
    let mut n_varian = 0;
    for c in k.as_array().unwrap() {
        let nm = c["nm"].as_str().unwrap();
        let u = &c["u"];
        let m = Masukan {
            bebas: u["bebas"].as_bool().unwrap(),
            awal: p2(&u["awal"]),
            tujuan: p2(&u["tujuan"]),
            belok: u["belok"].as_array().unwrap().iter().filter_map(p2).collect(),
            pola: match u["pola"].as_str().unwrap() { "lurus" => Pola::Lurus, "sb" => Pola::Zigzag, "sp" => Pola::Spiral, _ => Pola::Berkelok },
            rl_awal: f(&u["xrzs"]),
            rl_akhir: f(&u["xrze"]),
            grade: f(&u["xrgr"]),
            lebar: f(&u["xrwd"]),
            grade_tikung: f(&u["xrgh"]),
            pelebaran: f(&u["xrwx"]),
            jari: f(&u["xrrr"]),
            lintasan: f(&u["xram"]),
            lereng_potong: f(&u["xrac"]),
            lereng_timbun: f(&u["xraf"]),
            hindari: u["xrav"].as_bool().unwrap(),
        };
        let (pj, h) = &pit[c["jalan"].as_u64().unwrap() as usize];
        let r = ps_core::pit_final::hauling(pj, Some(h), &m);
        let (v, best) = match (r, c["galat"].as_str()) {
            (Err(g), Some(k)) => {
                if g != k {
                    beda.push(format!("{nm}: galat '{g}' vs '{k}'"));
                }
                continue;
            }
            (Ok(x), None) => x,
            (Err(g), None) => {
                beda.push(format!("{nm}: galat {g}"));
                continue;
            }
            (Ok(_), Some(k)) => {
                beda.push(format!("{nm}: seharusnya galat {k}"));
                continue;
            }
        };
        let kv = c["v"].as_array().unwrap();
        if v.len() != kv.len() || best as u64 != c["best"].as_u64().unwrap() {
            beda.push(format!("{nm}: {} varian terbaik {best} vs {} / {}", v.len(), kv.len(), c["best"]));
            continue;
        }
        for (i, (a, b)) in v.iter().zip(kv).enumerate() {
            n_varian += 1;
            let mut cek = |nama: &str, x: f64, y: f64| {
                if x != y && !(x.is_nan() && y.is_nan()) {
                    beda.push(format!("{nm}[{i}] {nama}: {x} vs {y}"));
                }
            };
            for (n, x) in [("L", a.l), ("gmax", a.gmax), ("Vc", a.vc), ("Vf", a.vf), ("dcM", a.dc_m), ("dfM", a.df_m), ("brM", a.berm as f64), ("ze", a.ze), ("zs", a.zs), ("need", a.need), ("Lf", a.lf), ("eMax", a.e_max), ("sb", a.balik as f64), ("rr", a.jari)] {
                cek(n, x, f(&b[n]));
            }
            cek("nQ", a.q.len() as f64, b["Q"].as_array().unwrap().len() as f64);
            if let Some(j) = a.q.iter().zip(b["Q"].as_array().unwrap()).position(|(q, k)| q[0] != f(&k[0]) || q[1] != f(&k[1]) || q[3] != f(&k[2])) {
                cek(&format!("Q titik {j}"), a.q[j][0], f(&b["Q"][j][0]));
                cek(&format!("Q titik {j} N"), a.q[j][1], f(&b["Q"][j][1]));
                cek(&format!("Q titik {j} tikungan"), a.q[j][3], f(&b["Q"][j][2]));
            }
            if let Some(j) = a.zz.iter().zip(b["zz"].as_array().unwrap()).position(|(q, k)| *q != f(k)) {
                cek(&format!("zz {j}"), a.zz[j], f(&b["zz"][j]));
            }
            let ks = b["S"].as_array().unwrap();
            cek("string", a.s.len() as f64, ks.len() as f64);
            for (j, (s, k)) in a.s.iter().zip(ks).enumerate() {
                let kp: Vec<[f64; 3]> = k[2].as_array().unwrap().iter().map(|p| [f(&p[0]), f(&p[1]), f(&p[2])]).collect();
                if s.0 != k[0].as_str().unwrap() || s.1 != f(&k[1]) || s.2 != kp {
                    cek(&format!("string {j} {} n{} vs {} n{}", s.0, s.2.len(), k[0], kp.len()), 0.0, 1.0);
                }
            }
            let sf = a.surf.as_ref().unwrap();
            cek("segitiga", 3.0 * sf.t.len() as f64, f(&b["nt"]));
            cek("sT", sf.t.iter().flatten().fold(7u64, |a, &b| (a * 31 + b as u64) % 1000000007) as f64, f(&b["sT"]));
            cek("K", sf.k.iter().fold(7u64, |a, &b| (a * 3 + b as u64) % 1000000007) as f64, f(&b["K"]));
            cek("X", sf.p.iter().fold(0.0, |a, p| a + p[0]), f(&b["xs"]));
            cek("Z", sf.p.iter().fold(0.0, |a, p| a + p[2]), f(&b["zss"]));
            if a.capai != b["tie"].as_bool().unwrap() || a.label != b["lab"].as_str().unwrap() || a.asal != b["src"].as_str().unwrap() {
                beda.push(format!("{nm}[{i}] {} {} {} vs {} {} {}", a.capai, a.label, a.asal, b["tie"], b["lab"], b["src"]));
            }
        }
        let t = dxf_wajah(v[best].surf.as_ref().unwrap());
        let t = ps_core::ekspor_pit::dxf_head() + &t + "0\nENDSEC\n0\nEOF\n";
        let h = t.chars().fold(7u64, |a, c| (a * 31 + c as u64) % 1000000007);
        if t.chars().count() as u64 != c["dxf"][0].as_u64().unwrap() || h != c["dxf"][1].as_u64().unwrap() {
            beda.push(format!("{nm}: dxf {} {h} vs {}", t.len(), c["dxf"]));
        }
    }
    assert!(n_varian >= 15, "kunci hanya memuat {n_varian} varian");
    assert!(beda.is_empty(), "{} beda:\n{}", beda.len(), beda[..beda.len().min(40)].join("\n"));
}

#[test]
fn ekspor_dengan_jalan_sama_dengan_html() {
    let k = umum::json("hauling/keluaran_jalan.json");
    let mut pj = umum::json("proyek/k.pit.json");
    pj["rOn"] = Value::Bool(true);
    let h = ps_core::pit_final::buat(&pj).unwrap();
    let m = Masukan { tujuan: p2(&k["target"]), pola: Pola::Lurus, ..Default::default() };
    let (v, b) = ps_core::pit_final::hauling(&pj, Some(&h), &m).unwrap();
    h.pasang_jalan(Some(std::sync::Arc::new(v[b].clone())));
    let hash = |t: &str| t.chars().fold(7u64, |a, c| (a * 31 + c as u64) % 1000000007);
    for (nm, potong, tutup) in [("v11", true, true), ("v01", false, true), ("v10", true, false)] {
        let s = h.teks_str(k["tgl"].as_str().unwrap(), potong, tutup);
        let ks = k[nm]["str"].as_str().unwrap();
        if let Some((i, (a, b))) = s.lines().zip(ks.lines()).enumerate().find(|(_, (a, b))| a != b) {
            panic!("{nm} .str baris {i}: {a} vs {b}");
        }
        assert_eq!(s.len(), ks.len(), "{nm} panjang .str");
        let d = h.teks_dxf(potong, tutup);
        assert_eq!((d.len() as u64, hash(&d)), (k[nm]["dxf"][0].as_u64().unwrap(), k[nm]["dxf"][1].as_u64().unwrap()), "{nm} .dxf");
    }
    let d = h.teks_dxf_permukaan();
    assert_eq!(d.matches("JALAN_LUAR").count() as u64, k["srf"][2].as_u64().unwrap(), "wajah jalan luar");
    assert_eq!((d.len() as u64, hash(&d)), (k["srf"][0].as_u64().unwrap(), k["srf"][1].as_u64().unwrap()), ".dxf permukaan");
}

/// Hauling Road bebas tidak butuh desain pit (hanya topografi).
#[test]
fn tanpa_pit() {
    let mut pj = umum::json("proyek/k.pit.json");
    let n = pj["base"]["src"].as_array().unwrap().len() as f64;
    let (x, y) = pj["base"]["src"].as_array().unwrap().iter().fold((0.0, 0.0), |a, p| (a.0 + f(&p[0]) / n, a.1 + f(&p[1]) / n));
    pj.as_object_mut().unwrap().remove("base");
    let mut m = Masukan { bebas: true, awal: Some([x - 480.0, y + 60.0]), tujuan: Some([x + 500.0, y + 40.0]), ..Default::default() };
    let (v, b) = ps_core::pit_final::hauling(&pj, None, &m).unwrap();
    assert!(v[b].l > 980.0 && v[b].capai && v[b].gmax <= 0.1 + 1e-9);
    m.bebas = false;
    assert!(ps_core::pit_final::hauling(&pj, None, &m).unwrap_err().contains("Belum ada desain pit"));
}
