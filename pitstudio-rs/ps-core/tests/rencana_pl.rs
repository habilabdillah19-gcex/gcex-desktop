//! Paritas a54 `plRun` (cara gali Klik blok + Otomatis non-pintar) dengan Pit Studio HTML 0.1.39 —
//! kunci `data/jadwal/pl_*.json.gz` dari `data/ekspor_jadwal_pl.js`, masukan blok `data/jadwal/input.json`.
mod umum;
use ps_core::jadwal::{Fleet, InputJadwal, Pengaturan, PeriodeKal};
use ps_core::rencana::{Klik, jalankan_pl};
use serde_json::Value;

const VAR: [&str; 18] = [
    "auto", "auto_sr4", "auto_ore_gmin", "auto_bcm", "auto_strip", "auto_prec_acc", "klik", "klik_isi", "klik_isi_lastO", "klik_kunci", "klik_sebagian", "klik_acc",
    "klik_dua_fleet", "auto_fleet_kembar", "auto_acc_bcm", "klik_isi_acc_bcm", "klik_kunci_jauh", "klik_kunci_prec",
];

fn strs(v: &Value) -> Vec<String> {
    v.as_array().unwrap().iter().map(|x| x.as_str().unwrap().to_string()).collect()
}

fn uji_satu(inp: &InputJadwal, nama: &str) -> Vec<String> {
    let v = umum::json(&format!("jadwal/pl_{nama}.json"));
    let cfg = Pengaturan { tg: v["tg"].as_object().unwrap().clone(), sq: v["sq"].as_object().unwrap().clone() };
    let fleet: Vec<Fleet> = serde_json::from_value(v["fleet"].clone()).unwrap();
    let kal: Vec<PeriodeKal> = serde_json::from_value(v["cal"].clone()).unwrap();
    let kl = Klik {
        man: v["man"].as_bool().unwrap(),
        isi_otomatis: v["fill"].as_bool().unwrap(),
        antrean: strs(&v["q"]),
        n_antrean: v["qN"].as_u64().unwrap() as usize,
        kunci: v["lock"].as_array().unwrap().iter().map(|x| (x[0].as_str().unwrap().to_string(), x[1].as_u64().unwrap() as usize)).collect(),
    };
    let key = |i: usize| inp.blok[i].key.clone();
    let mut e = Vec::new();
    let h = match jalankan_pl(inp, &cfg, &fleet, &kal, &kl) {
        Err(g) => {
            if v["galat"].as_str() != Some(g.as_str()) {
                e.push(format!("{nama}: galat {g} vs {}", v["galat"]));
            }
            return e;
        }
        Ok(h) => h,
    };
    let jp = v["periode"].as_array().unwrap();
    if jp.len() != h.periode.len() {
        e.push(format!("{nama}: jumlah periode {} vs {}", h.periode.len(), jp.len()));
    }
    for (q, j) in h.periode.iter().zip(jp) {
        let kb: Vec<String> = q.blok.iter().map(|&i| key(i)).collect();
        if q.lab != j["lab"].as_str().unwrap() || kb != strs(&j["blok"]) {
            e.push(format!("{nama}: periode {} ({}) blok {:?} vs {:?}", q.p, q.lab, kb, strs(&j["blok"])));
            break;
        }
        let jf: Vec<f64> = j["fu"].as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect();
        if [q.cap, q.vol, q.ore, q.met, q.wv, q.wt] != ["cap", "vol", "ore", "met", "wv", "wt"].map(|k| j[k].as_f64().unwrap()) || q.fu != jf || q.viol as u64 != j["viol"].as_u64().unwrap() {
            e.push(format!("{nama}: periode {} angka / fu / viol", q.p));
            break;
        }
    }
    let sel: Vec<(String, u64)> = h.selesai.iter().map(|(&k, &p)| (key(k), p as u64)).collect();
    let jsel: Vec<(String, u64)> = v["done"].as_array().unwrap().iter().map(|x| (x[0].as_str().unwrap().to_string(), x[1].as_u64().unwrap())).collect();
    if sel != jsel {
        e.push(format!("{nama}: selesai {} vs {}", sel.len(), jsel.len()));
    }
    let seb: Vec<(String, f64)> = h.sebagian.iter().map(|(&k, &r)| (key(k), r)).collect();
    let jseb: Vec<(String, f64)> = v["rem"].as_array().unwrap().iter().map(|x| (x[0].as_str().unwrap().to_string(), x[1].as_f64().unwrap())).collect();
    if seb != jseb {
        e.push(format!("{nama}: sebagian {seb:?} vs {jseb:?}"));
    }
    let fb: Vec<(String, u64)> = h.fleet_blok.iter().map(|(&k, &f)| (key(k), f as u64)).collect();
    let jfb: Vec<(String, u64)> = v["fleetOf"].as_array().unwrap().iter().map(|x| (x[0].as_str().unwrap().to_string(), x[1].as_u64().unwrap())).collect();
    if fb != jfb {
        e.push(format!("{nama}: fleet per blok beda"));
    }
    let bg: Vec<(String, Vec<(u64, f64, u64)>)> = h.bagian.iter().map(|(&k, l)| (key(k), l.iter().map(|&(p, f, fi)| (p as u64, f, fi as u64)).collect())).collect();
    let jbg: Vec<(String, Vec<(u64, f64, u64)>)> = v["part"]
        .as_array()
        .unwrap()
        .iter()
        .map(|x| (x[0].as_str().unwrap().to_string(), x[1].as_array().unwrap().iter().map(|q| (q["p"].as_u64().unwrap(), q["f"].as_f64().unwrap(), q["fi"].as_u64().unwrap())).collect()))
        .collect();
    if bg != jbg {
        e.push(format!("{nama}: bagian per blok beda"));
    }
    if h.sisa.iter().map(|&i| key(i)).collect::<Vec<_>>() != strs(&v["left"]) {
        e.push(format!("{nama}: sisa {} vs {}", h.sisa.len(), v["left"].as_array().unwrap().len()));
    }
    if h.isi.iter().map(|&i| key(i)).collect::<Vec<_>>() != strs(&v["fillK"]) {
        e.push(format!("{nama}: isi otomatis {} vs {}", h.isi.len(), v["fillK"].as_array().unwrap().len()));
    }
    e
}

#[test]
fn pl_run_sama_dengan_html() {
    let inp: InputJadwal = serde_json::from_value(umum::json("jadwal/input.json")).unwrap();
    let e: Vec<String> = VAR.iter().flat_map(|v| uji_satu(&inp, v)).collect();
    assert!(e.is_empty(), "{} beda:\n{}", e.len(), e.join("\n"));
}
