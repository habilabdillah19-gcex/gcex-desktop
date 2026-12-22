//! Pengukur performa PSO native (studi kasus sama dengan tools/bench/bench_pso.py untuk HTML).
//! Pemakaian: cargo run --release --example bench -- '<json parameter>' [ulang]
//! Keluaran: satu baris JSON {tahap: [detik per ulangan], hasil: ringkasan paritas, vmhwm_kb}.
use pso_core::sesi::*;
use serde_json::{json, Map, Value};
use std::time::Instant;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let par: Map<String, Value> = serde_json::from_str(a.get(1).map_or("{}", |s| s.as_str())).expect("json parameter");
    let ulang: usize = a.get(2).and_then(|s| s.parse().ok()).unwrap_or(3);
    let mut t: Map<String, Value> = Map::new();
    let mut catat = |k: &str, d: f64| t.entry(k).or_insert_with(|| json!([])).as_array_mut().unwrap().push(json!(d));
    let mut ringkas = Value::Null;
    let berkas = std::env::temp_dir().join(format!("bench_{}.owproj", std::process::id()));
    for _ in 0..ulang {
        let mut s = Sesi::baru();
        for (k, v) in &par { s.nilai.insert(k.clone(), v.clone()); }
        let t0 = Instant::now();
        s.bangun_model(&|_, _| {}).unwrap();
        catat("model", t0.elapsed().as_secs_f64());
        let t0 = Instant::now();
        s.jalankan(&|_, _| {}).unwrap(); // mesin + NPV (sama dengan HTML: perbaruiNPV dipanggil setelah hasil diterima)
        catat("alur", t0.elapsed().as_secs_f64());
        catat("mesin", s.hasil.as_ref().unwrap().detik);
        let t0 = Instant::now();
        s.hitung_npv();
        let _ = s.sensitivitas();
        catat("npv", t0.elapsed().as_secs_f64());
        let tg = tanggal_surpac(1_797_724_800);
        let t0 = Instant::now();
        let e = s.ekspor_str(&tg).unwrap();
        catat("strdtm", t0.elapsed().as_secs_f64());
        let t0 = Instant::now();
        let m = s.ekspor_mdl().unwrap();
        catat("mdl", t0.elapsed().as_secs_f64());
        let t0 = Instant::now();
        s.simpan_proyek(&berkas, "2026-12-21T00:00:00.000Z").unwrap();
        catat("simpan", t0.elapsed().as_secs_f64());
        let ukuran = std::fs::metadata(&berkas).map(|m| m.len()).unwrap_or(0);
        let t0 = Instant::now();
        let mut b = Sesi::baru();
        b.buka_proyek(&berkas).unwrap();
        catat("buka", t0.elapsed().as_secs_f64());
        let h = s.hasil.as_ref().unwrap();
        let g = s.model.as_ref().unwrap();
        ringkas = json!({
            "blok": g.nx * g.ny * g.nz, "shell": h.k.shell.len(), "simpul": h.k.simpul,
            "tot": h.k.shell.iter().map(|x| x.st.tot).collect::<Vec<_>>(),
            "nilai": h.k.shell.iter().map(|x| x.st.nilai).collect::<Vec<_>>(),
            "mask": h.k.shell.iter().map(|x| x.mask.iter().map(|&v| v as u64).sum::<u64>()).collect::<Vec<_>>(),
            "str_b": e.iter().map(|x| x.1.len()).sum::<usize>(), "mdl_b": m.iter().map(|x| x.1.len()).sum::<usize>(), "owproj_b": ukuran,
        });
    }
    let _ = std::fs::remove_file(&berkas);
    let hwm = std::fs::read_to_string("/proc/self/status").ok().and_then(|s| s.lines().find(|l| l.starts_with("VmHWM")).and_then(|l| l.split_whitespace().nth(1)?.parse::<u64>().ok())).unwrap_or(0);
    println!("{}", json!({"t": t, "hasil": ringkas, "vmhwm_kb": hwm}));
}
