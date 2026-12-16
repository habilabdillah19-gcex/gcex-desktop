//! Grade × tonase per periode (`laporan_bm::per_periode`): blok tambang hasil cadangan demo K (block model `data/demo_k.mdl`
//! dibaca penuh) + jadwal otomatis bawaan (`data/jadwal/input.json`, `v_bawaan.json`). Per periode, ore / logam / waste BCM
//! hasil per kelas × fraksi galian harus sama dengan angka periode jadwal (`PeriodeHasil`), dan per periode + sisa = total.
mod umum;
use ps_core::jadwal::{Fleet, InputJadwal, Pengaturan, PeriodeKal, jalankan};
use ps_core::{Proyek, cadangan, laporan_bm, mdl};
use serde_json::Value;

#[test]
fn per_periode_sama_dengan_jadwal() {
    let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data");
    let p = Proyek::dari_json(&std::fs::read_to_string(dir.join("demo_k.json")).unwrap()).unwrap();
    let s = cadangan::siapkan(&p).unwrap();
    let mut f = umum::mdl("demo_k.mdl");
    let m = mdl::baca_mdl(&mut f, "demo_k.mdl", &mdl::OpsiMdl::default(), &mut |_, _, _| {}).unwrap();
    let h = s.hitung(Some(&m)).unwrap();
    let k = s.aturan.kelas.len();
    let inp: InputJadwal = serde_json::from_str(&std::fs::read_to_string(dir.join("jadwal/input.json")).unwrap()).unwrap();
    let v: Value = serde_json::from_str(&std::fs::read_to_string(dir.join("jadwal/v_bawaan.json")).unwrap()).unwrap();
    let cfg = Pengaturan { tg: v["tg"].as_object().unwrap().clone(), sq: v["sq"].as_object().unwrap().clone() };
    let fleet: Vec<Fleet> = serde_json::from_value(v["fleet"].clone()).unwrap();
    let kal: Vec<PeriodeKal> = serde_json::from_value(v["cal"].clone()).unwrap();
    let jd = jalankan(&inp, &cfg, &fleet, &kal).unwrap();
    // indeks blok jadwal → indeks blok cadangan (menurut kunci)
    let idx: std::collections::HashMap<String, usize> = h.blok.iter().enumerate().map(|(i, o)| (o.key(), i)).collect();
    let alok: Vec<Vec<(usize, f64)>> = jd.periode.iter().map(|q| q.frac.iter().map(|&(i, f)| (idx[&inp.blok[i].key], f)).collect()).collect();
    let (rows, sisa, tot) = laporan_bm::per_periode(&h.blok, k, &alok);
    let dekat = |a: f64, b: f64| (a - b).abs() <= 1e-6 * b.abs().max(1.0);
    let mut beda = Vec::new();
    for (q, j) in jd.periode.iter().zip(&rows) {
        for (nm, a, b) in [("ore", j.ore(), q.ore), ("logam", j.logam(), q.met), ("waste BCM", j.waste(), q.wv), ("waste t", j.t[k], q.wt)] {
            if !dekat(a, b) {
                beda.push(format!("{} {nm}: {a} vs jadwal {b}", q.lab));
            }
        }
    }
    for c in 0..=k {
        let s: f64 = rows.iter().map(|j| j.t[c]).sum::<f64>() + sisa.t[c];
        if !dekat(s, tot.t[c]) {
            beda.push(format!("kelas {c}: per periode + sisa {s} vs total {}", tot.t[c]));
        }
    }
    let (ore, met): (f64, f64) = h.blok.iter().fold((0.0, 0.0), |a, o| (a.0 + o.ore, a.1 + o.met));
    assert!(dekat(tot.ore(), ore) && dekat(tot.logam(), met));
    println!("{} periode · ore total {:.0} t · sisa {:.0} t", rows.len(), tot.ore(), sisa.ore());
    assert!(beda.is_empty(), "{} selisih:\n{}", beda.len(), beda[..beda.len().min(10)].join("\n"));
}
