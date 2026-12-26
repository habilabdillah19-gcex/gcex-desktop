//! Regresi: (1) string bench yang melingkar penuh tidak hilang oleh penghalusan, (2) di 3D tidak ada celah antara
//! permukaan pit dan topografi, (3) tampilan galian sampai RL tertentu.
use ps_core::desain::CINCIN_RUNTUH_SEPERTI_HTML;
use ps_core::permukaan_pit::Potong;
use ps_core::pit_final::{PitFinal, buat};
use serde_json::{Value, json};
use std::io::Read;
use std::sync::atomic::Ordering::Relaxed;

fn proyek(nm: &str) -> Value {
    let f = std::fs::File::open(format!("{}/../data/proyek/{nm}.pit.json.gz", env!("CARGO_MANIFEST_DIR"))).unwrap();
    let mut s = String::new();
    flate2::read::GzDecoder::new(f).read_to_string(&mut s).unwrap();
    serde_json::from_str(&s).unwrap()
}
fn elips(x: f64, y: f64) -> Value {
    json!((0..10).map(|i| { let w = i as f64 * std::f64::consts::TAU / 10.0; [x + 45.0 * w.cos(), y + 35.0 * w.sin()] }).collect::<Vec<_>>())
}
/// string crest / toe yang tinggal garis (≤ 3 titik)
fn runtuh(h: &PitFinal) -> usize {
    h.hasil.s.iter().filter(|s| matches!(s.t.as_str(), "crest" | "toe") && s.pts.len() <= 3).count()
}
fn luas(m: &Potong) -> f64 {
    let c = |i: u32| [m.x[i as usize], m.y[i as usize]];
    m.t.chunks_exact(3).map(|q| { let (a, b, d) = (c(q[0]), c(q[1]), c(q[2])); ((b[0] - a[0]) * (d[1] - a[1]) - (d[0] - a[0]) * (b[1] - a[1])).abs() / 2.0 }).sum()
}

#[test]
fn bench_melingkar_tidak_hilang() {
    let mut p = proyek("k");
    p["base"] = json!({"kind": "poly", "src": elips(500740.0, 9100560.0), "z": 260.0, "mode": "bot", "extra": [{"kind": "poly", "src": elips(500960.0, 9100620.0), "z": 260.0}]});
    CINCIN_RUNTUH_SEPERTI_HTML.store(true, Relaxed);
    let lama = runtuh(&buat(&p).unwrap());
    CINCIN_RUNTUH_SEPERTI_HTML.store(false, Relaxed);
    let baru = runtuh(&buat(&p).unwrap());
    println!("string runtuh: lama {lama}, baru {baru}");
    assert!(lama > 0, "kasus tidak lagi mereproduksi cacat lama");
    assert_eq!(baru, 0);
}

#[test]
fn bibir_pit_rapat_dan_galian_bertahap() {
    let h = buat(&proyek("k")).unwrap();
    let t = &h.topo_t[0];
    let utuh = luas(&Potong { x: t.x.clone(), y: t.y.clone(), z: t.z.clone(), t: t.t.clone() });
    // pit + topografi yang tersisa harus menutup denah topografi persis satu kali
    let celah = |a: &Potong, b: &[Potong]| (utuh - luas(a) - b.iter().map(luas).sum::<f64>()).abs();
    let (pit, topo) = h.mesh_tampil(f64::NEG_INFINITY);
    let (lama, baru) = (celah(&h.mesh_pit, &h.mesh_topo), celah(&pit, &topo));
    println!("celah denah: lama {lama:.0} m², baru {baru:.0} m² dari pit {:.0} m²", luas(&pit));
    assert!(lama > 1000.0 && baru < lama / 10.0, "lama {lama} baru {baru}");

    let (z0, z1) = (h.vol.rows.iter().map(|b| b.lo).fold(f64::MAX, f64::min), h.vol.rows.iter().map(|b| b.hi).fold(f64::MIN, f64::max));
    assert_eq!(h.galian_sampai(z1), 0.0);
    assert!((h.galian_sampai(z0) - h.vol.tot).abs() < 1.0);
    let tengah = (z0 + z1) / 2.0;
    assert!(h.galian_sampai(tengah) > 0.0 && h.galian_sampai(tengah) < h.vol.tot);
    let (s, _) = h.mesh_tampil(tengah);
    assert!(s.t.iter().all(|&i| s.z[i as usize] >= tengah - 1e-9), "permukaan di bawah RL galian");
    let (atas, _) = h.mesh_tampil(z1 - 0.1 * (z1 - z0));
    assert!(luas(&atas) > 0.0 && luas(&atas) < luas(&pit) * 0.9, "bukaan galian bertahap harus lebih kecil dari pit akhir");
    assert!(h.mesh_tampil(1e9).0.t.is_empty(), "belum digali = tidak ada permukaan pit");
}
