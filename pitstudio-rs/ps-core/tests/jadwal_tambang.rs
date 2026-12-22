//! Aturan tambang jadwal otomatis Pit Studio HTML 0.1.42 (a112 `sq.ramp` drop cut dari jalan angkut, `sq.lead2` lantai kerja
//! bench atas, kuncian Grade `lackG` / richBelow): Rust harus IDENTIK dengan apRun HTML 0.1.44 (kunci di data/jadwal_tambang,
//! dibuat `ekspor_jadwal_tambang.js` pada demo K dengan jalan). Termasuk catatan pembukaan bench `PL._buka`.
use ps_core::jadwal::{Fleet, InputJadwal, Pengaturan, PeriodeKal, jalankan};
use serde_json::Value;

fn dekat(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-9 * a.abs().max(b.abs()).max(1.0)
}

fn uji_satu(nama: &str) -> Result<String, String> {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../data/jadwal_tambang/");
    let inp: InputJadwal = serde_json::from_str(&std::fs::read_to_string(format!("{dir}input.json")).unwrap()).unwrap();
    let v: Value = serde_json::from_str(&std::fs::read_to_string(format!("{dir}v_{nama}.json")).unwrap()).unwrap();
    let cfg = Pengaturan { tg: v["tg"].as_object().unwrap().clone(), sq: v["sq"].as_object().unwrap().clone() };
    let fleet: Vec<Fleet> = serde_json::from_value(v["fleet"].clone()).unwrap();
    let kal: Vec<PeriodeKal> = serde_json::from_value(v["cal"].clone()).unwrap();
    let t0 = std::time::Instant::now();
    let h = match jalankan(&inp, &cfg, &fleet, &kal) {
        Err(e) => {
            return if v["galat"].as_str() == Some(e.as_str()) { Ok("galat sama".into()) } else { Err(format!("galat Rust: {e} | JS: {}", v["galat"])) };
        }
        Ok(h) => h,
    };
    let ms = t0.elapsed().as_secs_f64() * 1e3;
    let jp = v["periode"].as_array().unwrap();
    if jp.len() != h.periode.len() {
        return Err(format!("jumlah periode Rust {} ≠ JS {}", h.periode.len(), jp.len()));
    }
    for (q, j) in h.periode.iter().zip(jp) {
        let kunci: Vec<&str> = q.blok.iter().map(|&i| inp.blok[i].key.as_str()).collect();
        let jk: Vec<&str> = j["blok"].as_array().unwrap().iter().map(|x| x.as_str().unwrap()).collect();
        if q.lab != j["lab"].as_str().unwrap() || kunci != jk {
            return Err(format!("periode {} ({}): blok Rust {:?} ≠ JS {:?}", q.p, q.lab, kunci, jk));
        }
        for (nm, a) in [("vol", q.vol), ("ore", q.ore), ("met", q.met), ("su", q.su), ("wv", q.wv), ("wt", q.wt)] {
            let bj = j[nm].as_f64().unwrap();
            if !dekat(a, bj) {
                return Err(format!("periode {} ({}): {nm} Rust {a} ≠ JS {bj}", q.p, q.lab));
            }
        }
        if q.miss != j["miss"].as_bool().unwrap() || q.tail != j["tail"].as_bool().unwrap() {
            return Err(format!("periode {}: miss/tail beda", q.p));
        }
    }
    let n_sel = h.selesai.iter().filter(|x| x.is_some()).count();
    if n_sel as u64 != v["selesai"].as_u64().unwrap() || h.sisa.len() as u64 != v["sisa"].as_u64().unwrap() {
        return Err("jumlah selesai/sisa beda".into());
    }
    if h.n_relax as u64 != v["n_relax"].as_u64().unwrap() || h.ok_pct != v["ok_pct"].as_i64().unwrap() {
        return Err(format!("n_relax/ok_pct beda: {} {} vs {} {}", h.n_relax, h.ok_pct, v["n_relax"], v["ok_pct"]));
    }
    match (&h.stop, v["stop"].is_null()) {
        (None, true) => {}
        (Some(s), false) => {
            if s.lab != v["stop"]["lab"].as_str().unwrap()
                || s.miss as u64 != v["stop"]["miss"].as_u64().unwrap()
                || s.left as u64 != v["stop"]["left"].as_u64().unwrap()
            {
                return Err("titik berhenti beda".into());
            }
        }
        _ => return Err("status berhenti beda".into()),
    }
    let jb: Vec<(i64, Option<bool>, u64, u64)> = v["buka"]
        .as_array()
        .unwrap()
        .iter()
        .map(|q| (q[0].as_i64().unwrap(), q[1].as_bool(), q[2].as_u64().unwrap(), q[3].as_u64().unwrap()))
        .collect();
    let rb: Vec<(i64, Option<bool>, u64, u64)> = h.buka.iter().map(|q| (q.k as i64, q.ramp, q.atas as u64, q.ada_atas as u64)).collect();
    if jb != rb {
        return Err(format!("pembukaan bench beda: Rust {:?} ≠ JS {:?}", &rb[..rb.len().min(8)], &jb[..jb.len().min(8)]));
    }
    Ok(format!("{} periode identik, {:.0} ms", h.periode.len(), ms))
}

#[test]
fn aturan_tambang_identik() {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../data/jadwal_tambang/");
    let mut nama: Vec<String> = std::fs::read_dir(dir)
        .unwrap()
        .filter_map(|e| e.ok()?.file_name().into_string().ok())
        .filter_map(|n| n.strip_prefix("v_")?.strip_suffix(".json").map(String::from))
        .collect();
    nama.sort();
    assert!(nama.len() >= 7);
    let mut gagal = Vec::new();
    for n in &nama {
        match uji_satu(n) {
            Ok(m) => println!("OK    {n:<22} {m}"),
            Err(e) => {
                println!("BEDA  {n:<22} {e:.400}");
                gagal.push(n.clone());
            }
        }
    }
    assert!(gagal.is_empty(), "variasi berbeda: {gagal:?}");
}
