//! Uji kesetaraan: jadwal Rust harus IDENTIK dengan apRun Pit Studio HTML (kunci jawaban di data/jadwal, dari HTML 0.1.39;
//! nama berkas tetap _v24). Variasi `grade` berubah di 0.1.38 (kuncian Grade): Rust lama GAGAL, Rust 0.3.1 lulus.
mod umum;
use ps_core::jadwal::{Fleet, InputJadwal, Pengaturan, PeriodeKal, jalankan, jalankan_kunci};
use serde_json::Value;

fn dekat(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-9 * a.abs().max(b.abs()).max(1.0)
}

fn uji_satu(nama: &str) -> Result<String, String> {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../data/jadwal/");
    let inp: InputJadwal = serde_json::from_str(&std::fs::read_to_string(format!("{dir}input.json")).unwrap()).unwrap();
    let v: Value = serde_json::from_str(&std::fs::read_to_string(format!("{dir}v_{nama}.json")).unwrap()).unwrap();
    banding(&inp, &v)
}

fn banding(inp: &InputJadwal, v: &Value) -> Result<String, String> {
    let cfg = Pengaturan { tg: v["tg"].as_object().unwrap().clone(), sq: v["sq"].as_object().unwrap().clone() };
    let fleet: Vec<Fleet> = serde_json::from_value(v["fleet"].clone()).unwrap();
    let kal: Vec<PeriodeKal> = serde_json::from_value(v["cal"].clone()).unwrap();
    let t0 = std::time::Instant::now();
    let kunci: Vec<(String, usize)> = serde_json::from_value(v.get("lock").cloned().unwrap_or(serde_json::json!([]))).unwrap();
    let h = match jalankan_kunci(inp, &cfg, &fleet, &kal, &kunci) {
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
        if let Some(w) = j["viol"].as_u64()
            && q.viol as u64 != w
        {
            return Err(format!("periode {}: viol {} ≠ {w}", q.p, q.viol));
        }
        if q.miss != j["miss"].as_bool().unwrap() || q.tail != j["tail"].as_bool().unwrap() {
            return Err(format!("periode {}: miss/tail beda", q.p));
        }
    }
    if let Some(m) = v["meleset"].as_u64()
        && h.meleset(&cfg.tg, true) as u64 != m
    {
        return Err(format!("meleset {} ≠ {m}", h.meleset(&cfg.tg, true)));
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
    Ok(format!("{} periode identik, {:.0} ms", h.periode.len(), ms))
}

/// kunci HTML 0.1.45: bawaan baru (kerucut, akses, drop cut dari jalan pit, lantai kerja) dan blok terkunci (`PL.lock`)
#[test]
fn identik_dengan_0145() {
    let d = umum::json("jadwal/v45.json");
    let inp: InputJadwal = serde_json::from_value(d["input"].clone()).unwrap();
    assert!(inp.jalan.len() > 1000);
    let gagal: Vec<String> = d["hasil"].as_array().unwrap().iter().filter_map(|v| banding(&inp, v).err().map(|e| format!("{}: {e:.300}", v["nama"]))).collect();
    assert!(gagal.is_empty(), "\n{}", gagal.join("\n"));
}

#[test]
fn identik_dengan_v24() {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../data/jadwal/");
    let mut nama: Vec<String> = std::fs::read_dir(dir)
        .unwrap()
        .filter_map(|e| e.ok()?.file_name().into_string().ok())
        .filter_map(|n| n.strip_prefix("v_")?.strip_suffix(".json").map(String::from))
        .collect();
    nama.sort();
    assert!(nama.len() >= 18);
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

/// blok terkunci yang bukan bench teratas: bench di atasnya tetap terjadwal dan tidak ada blok yang digali dua kali
/// (HTML melompati bench di atasnya; perbedaan yang disengaja)
#[test]
fn kunci_bench_dalam() {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../data/jadwal/");
    let inp: InputJadwal = serde_json::from_str(&std::fs::read_to_string(format!("{dir}input.json")).unwrap()).unwrap();
    let v: Value = serde_json::from_str(&std::fs::read_to_string(format!("{dir}v_bawaan.json")).unwrap()).unwrap();
    let cfg = Pengaturan { tg: v["tg"].as_object().unwrap().clone(), sq: v["sq"].as_object().unwrap().clone() };
    let fleet: Vec<Fleet> = serde_json::from_value(v["fleet"].clone()).unwrap();
    let kal: Vec<PeriodeKal> = serde_json::from_value(v["cal"].clone()).unwrap();
    // bench terbawah kolom terdalam → periode 3
    let n = |o: usize| inp.blok.iter().filter(|q| (q.s, q.b) == (inp.blok[o].s, inp.blok[o].b)).count();
    let kolom = (0..inp.blok.len()).max_by_key(|&o| n(o)).unwrap();
    let bawah = (0..inp.blok.len()).filter(|&o| (inp.blok[o].s, inp.blok[o].b) == (inp.blok[kolom].s, inp.blok[kolom].b)).min_by_key(|&o| inp.blok[o].k).unwrap();
    assert!(n(kolom) > 2);
    let h = jalankan_kunci(&inp, &cfg, &fleet, &kal, &[(inp.blok[bawah].key.clone(), 3)]).unwrap();
    assert_eq!(h.selesai[bawah], Some(3));
    assert_eq!(h.periode.iter().map(|q| q.viol).sum::<usize>(), 1);
    assert!(h.sisa.is_empty(), "sisa {}", h.sisa.len());
    let mut f = vec![0.0; inp.blok.len()];
    h.periode.iter().flat_map(|q| &q.frac).for_each(|q| f[q.0] += q.1);
    assert!(f.iter().all(|v| (v - 1.0f64).abs() < 1e-5));
    assert!(jalankan(&inp, &cfg, &fleet, &kal).unwrap().periode.iter().all(|q| q.viol == 0));
}

/// laporan CSV: sisa per bench & blok terjadwal sama per byte dengan `plCsv` (kunci `ekspor_csv.js`)
#[test]
fn csv_blok_sama() {
    let (d, c) = (umum::json("jadwal/v45.json"), umum::json("jadwal/csv45.json"));
    let inp: InputJadwal = serde_json::from_value(d["input"].clone()).unwrap();
    for u in c.as_array().unwrap() {
        let v = d["hasil"].as_array().unwrap().iter().find(|v| v["nama"] == u["nama"]).unwrap();
        let cfg = Pengaturan { tg: v["tg"].as_object().unwrap().clone(), sq: v["sq"].as_object().unwrap().clone() };
        let fleet: Vec<Fleet> = serde_json::from_value(v["fleet"].clone()).unwrap();
        let kal: Vec<PeriodeKal> = serde_json::from_value(v["cal"].clone()).unwrap();
        let h = jalankan(&inp, &cfg, &fleet, &kal).unwrap();
        let nm: Vec<String> = serde_json::from_value(u["fleet"].clone()).unwrap();
        let t = ps_core::laporan::csv_blok(&h, &inp, &nm);
        let j = u["csv"].as_str().unwrap();
        for (i, (a, b)) in t.lines().zip(j.lines()).enumerate() {
            assert_eq!(a, b, "{} baris {i}", u["nama"]);
        }
        assert_eq!(t, j);
    }
}
