//! Ujung ke ujung: project demo K (`data/proyek/k.pit.json`, jalan dimatikan) → `pit_final::buat` → berkas ekspor
//! .str / .dxf (3 varian opsi), .dxf permukaan dan .csv harus identik dengan tombol Ekspor HTML 0.1.39
//! (`data/ekspor/keluaran_k.json`, skenario tanpa_jalan).
mod umum;

fn fnv(s: &str) -> u64 {
    s.encode_utf16().fold(0x811c9dc5u32, |h, c| (h ^ c as u32).wrapping_mul(0x01000193)) as u64
}

#[test]
fn buat_pit_sampai_ekspor_sama_dengan_html() {
    let h = umum::json("ekspor/keluaran_k.json");
    let k = &h["tanpa_jalan"];
    let mut pj = umum::json("proyek/k.pit.json");
    pj["rOn"] = serde_json::Value::Bool(false);
    let p = ps_core::pit_final::buat(&pj).unwrap();
    println!("buat pit: {} bench · {} string · vol {:.1} m³ · {} ms", p.hasil.bench.len(), p.hasil.s.len(), p.vol.tot, p.ms);
    assert_eq!(p.nama, k["pjn"].as_str().unwrap());
    assert_eq!(p.vol.tot, k["volUlang"].as_f64().unwrap(), "volume");
    let tgl = k["tgl"].as_str().unwrap();
    for (var, potong, tutup) in [("biasa", true, true), ("tanpa_potong", false, true), ("tanpa_tutup", true, false)] {
        assert!(p.teks_str(tgl, potong, tutup) == k[var]["str"]["txt"].as_str().unwrap(), "{var} .str");
        assert!(p.teks_dxf(potong, tutup) == k[var]["dxf"]["txt"].as_str().unwrap(), "{var} .dxf");
    }
    let s = p.teks_dxf_permukaan();
    assert_eq!(s.len() as u64, k["srf"]["n"].as_u64().unwrap(), ".dxf permukaan panjang");
    assert_eq!(fnv(&s), k["srf"]["fnv"].as_u64().unwrap(), ".dxf permukaan sidik");
    assert!(p.teks_csv() == k["csv"]["txt"].as_str().unwrap(), ".csv");
    assert!(k["csv"]["nm"].as_str().unwrap().starts_with(&format!("{}_volume_", p.awalan())));
}
