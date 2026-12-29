//! Kasus validasi rekayasa (VALIDASI.md): pit fiktif dibangun mesin yang sama dengan aplikasi, lalu diekspor seperti tombol Ekspor
//! (+ topografi utuh dan angka yang ditampilkan aplikasi). `cargo run --release --example validasi -- <folder>`
use ps_core::permukaan_pit::Potong;
use ps_core::pit_final::{self, PitFinal};
use serde_json::{Value, json};
use std::io::Read;

fn pit(nm: &str) -> Value {
    let f = std::fs::File::open(format!("{}/../data/proyek/{nm}.pit.json.gz", env!("CARGO_MANIFEST_DIR"))).unwrap();
    let mut v = Vec::new();
    flate2::read::GzDecoder::new(f).read_to_end(&mut v).unwrap();
    serde_json::from_slice(&v).unwrap()
}
/// topografi sintetis: garis tiap 20 m, 600 x 600 m
fn topo(z: impl Fn(f64, f64) -> f64) -> Value {
    let l: Vec<Value> = (0..=30).map(|j| (0..=30).map(|i| (500_000.0 + 20.0 * i as f64, 9_100_000.0 + 20.0 * j as f64)).map(|(e, n)| json!([e, n, z(e, n)])).collect()).collect();
    json!([{"nm": "topo_uji.str", "on": true, "L": l}])
}
/// segi-n beraturan dengan jari-jari dalam `r` di tengah topografi sintetis
fn segi(n: usize, r: f64) -> Value {
    let t = std::f64::consts::PI / n as f64;
    (0..n).map(|i| (2 * i + 1) as f64 * t).map(|a| json!([500_300.0 + r / t.cos() * a.cos(), 9_100_300.0 + r / t.cos() * a.sin()])).collect()
}
fn prm(pj: &mut Value, l: &[(&str, &str)]) {
    pj["ovr"] = json!([]);
    for (k, v) in l {
        pj["prm"][*k] = json!(v);
    }
}
fn tulis(dir: &str, nm: &str, pj: &Value, p: &PitFinal, x: Value) {
    let d = format!("{dir}/{nm}");
    std::fs::create_dir_all(&d).unwrap();
    let w = |f: &str, s: String| std::fs::write(format!("{d}/{f}"), s).unwrap();
    w("pit.str", p.teks_str("29/12/2026", true, false));
    w("pit_permukaan.dxf", p.teks_dxf_permukaan());
    w("volume.csv", p.teks_csv());
    let t: Vec<Potong> = p.topo_t.iter().map(|t| Potong { x: t.x.clone(), y: t.y.clone(), z: t.z.clone(), t: t.t.clone() }).collect();
    w("topo.dxf", ps_core::ekspor_pit::tulis_dxf_permukaan(&Potong { x: vec![], y: vec![], z: vec![], t: vec![] }, &t.iter().collect::<Vec<_>>()));
    let l = p.lereng_total();
    w("info.json", json!({"nama": nm, "prm": pj["prm"], "jalan": pj["rOn"], "volume": p.vol.tot, "zmin": p.hasil.zmin, "lereng_rata": l.map(|l| l.rata), "lereng_curam": l.map(|l| l.curam), "warn": p.hasil.warn, "analitik": x}).to_string());
    println!("{nm}: {:.0} m³ · {:?}", p.vol.tot, p.hasil.warn);
}

fn main() {
    let dir = std::env::args().nth(1).expect("folder keluaran");
    let k = pit("k");
    // argumen ke-2: hanya kasus dengan awalan ini
    let hanya = std::env::args().nth(2).unwrap_or_default();
    let buat = |nm: &str, pj: Value, x: Value| {
        if !nm.starts_with(&hanya) {
            return None;
        }
        let p = pit_final::buat(&pj).unwrap_or_else(|e| panic!("{nm}: {e}"));
        if let Some(r) = &p.rapi {
            println!("{nm}: menggantung {} · silang {} · tidak dipatuhi {} · bergelombang {} · tepi jalan {} · melompat {} · putus {}", r.gantung, r.silang, r.tak_patuh, r.gelombang, r.tepi, r.lompat, r.putus);
        }
        tulis(&dir, nm, &pj, &p, x);
        Some(p)
    };
    let datar = |n: usize, r: f64, z: f64, mode: &str, l: &[(&str, &str)], t: Value| {
        let mut pj = k.clone();
        prm(&mut pj, l);
        pj["name"] = json!("validasi");
        pj["topo"] = t;
        pj["O"] = json!([500_300.0, 9_100_300.0, 280.0]);
        pj["rOn"] = json!(false);
        pj["base"] = json!({"kind": "poly", "src": segi(n, r), "z": z, "mode": mode, "extra": []});
        pj
    };
    let a = |n: usize, r: f64, naik: bool, z0: f64, z1: f64| json!({"n": n, "r": r, "naik": naik, "z0": z0, "z1": z1});
    let p1 = [("pH", "5"), ("pA", "70"), ("pB", "4"), ("pN", "1"), ("srl", "250")];
    buat("1_kotak_naik", datar(4, 50.0, 250.0, "bot", &p1, topo(|_, _| 300.0)), a(4, 50.0, true, 250.0, 300.0));
    let p2 = [("pH", "10"), ("pA", "60"), ("pB", "6"), ("pN", "2"), ("srl", "240")];
    buat("2_segi_enam_naik", datar(6, 60.0, 240.0, "bot", &p2, topo(|_, _| 300.0)), a(6, 60.0, true, 240.0, 300.0));
    let p3 = [("pH", "5"), ("pA", "65"), ("pB", "5"), ("pN", "2"), ("srl", "300"), ("pZmin", "260")];
    buat("3_kotak_turun", datar(4, 120.0, 300.0, "top", &p3, topo(|_, _| 300.0)), a(4, 120.0, false, 260.0, 300.0));
    buat("4_topo_miring", datar(4, 50.0, 250.0, "bot", &p1, topo(|e, n| 300.0 + 0.10 * (e - 500_300.0) + 0.05 * (n - 9_100_300.0))), Value::Null);
    let mut pj = k.clone();
    prm(&mut pj, &[]);
    pj["rOn"] = json!(false);
    buat("5_urat_tanpa_jalan", pj.clone(), Value::Null);
    pj["rOn"] = json!(true);
    let p6 = buat("6_urat_dengan_jalan", pj.clone(), Value::Null);
    let sw = pit("switchback");
    buat("7_switchback", sw, Value::Null);
    // batas topografi 200 x 160 m, turun sampai RL 310 (adegan video)
    let bt = |u0: f64, v0: f64, rot: f64, zb: &str, jalan: bool, l: &[(&str, &str)]| {
        let mut pt = k.clone();
        prm(&mut pt, &[("pA", "60"), ("pB", "5"), ("pN", "2"), ("srl", "330"), ("pZmin", zb)]);
        prm(&mut pt, l);
        pt["rOn"] = json!(jalan);
        let (s, c) = rot.sin_cos();
        let q: Vec<[f64; 2]> = [[-u0, -v0], [u0, -v0], [u0, v0], [-u0, v0]].iter().map(|[u, v]| [500_826.0 + u * c - v * s, 9_100_575.0 + u * s + v * c]).collect();
        pt["base"] = json!({"kind": "poly", "src": ps_core::desain::ramp_luar::rapat(&q), "z": 330.0, "mode": "topo", "extra": []});
        pt
    };
    buat("8_batas_topo", bt(100.0, 80.0, 0.5, "310", true, &[]), Value::Null);
    buat("8b_batas_topo_tanpa_jalan", bt(100.0, 80.0, 0.5, "310", false, &[]), Value::Null);
    buat("8c_batas_topo_besar", bt(170.0, 120.0, 0.2, "290", true, &[]), Value::Null);
    buat("8d_batas_topo_bench_10", bt(150.0, 110.0, 1.1, "290", false, &[("pH", "10"), ("pA", "65"), ("pB", "6"), ("pN", "1")]), Value::Null);
    // bidang miring: batas segi enam, tanpa jalan
    let mut pt = datar(6, 90.0, 300.0, "topo", &p1, topo(|e, n| 300.0 + 0.12 * (e - 500_300.0) + 0.05 * (n - 9_100_300.0)));
    prm(&mut pt, &[("pB", "4"), ("pN", "2"), ("srl", "300"), ("pZmin", "270")]);
    buat("8e_batas_topo_bidang_miring", pt, Value::Null);
    // pit 6 dibaca ulang sebagai string tanpa tipe lalu diperdalam 15 m
    let Some(p6) = p6 else { return };
    let l: Vec<Vec<[f64; 3]>> = p6.hasil.s.iter().map(|q| q.pts.clone()).collect();
    let z = p6.hasil.zmin - 15.0;
    let (p, _) = pit_final::perdalam(&pj, &l, z).unwrap();
    tulis(&dir, "9_impor_diperdalam", &pj, &p, Value::Null);
}
