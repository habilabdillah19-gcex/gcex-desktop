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

/// Ujung ke ujung dengan jalan (rOn project demo K): string akhir (sesudah smVerify) = curR().S HTML, garis potong topo &
/// volume dihitung dari permukaan akhir = dayOf(r) / volOf(r) HTML yang dihitung ulang (MIGRASI.md bug 4: r.day / r.vol
/// HTML basi dari sebelum smVerify, jadi .str/.csv HTML tidak dipakai sebagai pembanding di skenario ini)
#[test]
fn buat_pit_jalan_sama_dengan_html() {
    let h = umum::json("ekspor/keluaran_k.json");
    let k = &h["jalan"];
    let mut pj = umum::json("proyek/k.pit.json");
    pj["rOn"] = serde_json::Value::Bool(true);
    let p = ps_core::pit_final::buat(&pj).unwrap();
    println!("buat pit jalan: {} bench · {} string · vol {:.1} m³ · {} ms", p.hasil.bench.len(), p.hasil.s.len(), p.vol.tot, p.ms);
    assert!(!p.hasil.warn.iter().any(|w| w.contains("belum termigrasi")), "{:?}", p.hasil.warn);
    let hs = k["S"].as_array().unwrap();
    assert_eq!(p.hasil.s.len(), hs.len(), "jumlah string");
    for (i, (a, b)) in p.hasil.s.iter().zip(hs).enumerate() {
        assert_eq!(a.t, b["t"].as_str().unwrap(), "string #{i} tipe");
        let bp = b["pts"].as_array().unwrap();
        assert_eq!(a.pts.len(), bp.len(), "string #{i} jumlah titik");
        for (q, r) in a.pts.iter().zip(bp) {
            for j in 0..3 {
                assert_eq!(q[j].to_bits(), r[j].as_f64().unwrap().to_bits(), "string #{i} titik");
            }
        }
    }
    assert_eq!(p.vol.tot, k["volUlang"].as_f64().unwrap(), "volume");
    let du = k["dayUlang"].as_array().unwrap();
    assert_eq!(p.day.len(), du.len(), "jumlah garis potong");
    for (a, b) in p.day.iter().zip(du) {
        let b = b.as_array().unwrap();
        assert_eq!(a.pts.len(), b.len(), "titik garis potong");
        for (q, r) in a.pts.iter().zip(b) {
            for j in 0..3 {
                assert_eq!(q[j].to_bits(), r[j].as_f64().unwrap().to_bits(), "garis potong");
            }
        }
    }
}

/// Tombol Ekspor untuk Staging (`data/ekspor/staging.json.gz`): .str / .dxf tiga varian opsi, .csv, dan nama berkas.
fn staging_ekspor(nm: &str) {
    let h = umum::json("ekspor/staging.json");
    let k = &h[nm];
    let mut pj = umum::json(&format!("stage/{nm}.pit.json"));
    ps_core::proyek_pit::pilih_staging(&mut pj, true);
    let p = ps_core::pit_final::buat(&pj).unwrap();
    assert!(p.staging);
    assert_eq!(p.vol.tot, k["vol"].as_f64().unwrap(), "volume");
    let tgl = k["tgl"].as_str().unwrap();
    let sama = |s: &str, q: &serde_json::Value, ket: &str| {
        assert!(s.starts_with(q["awal"].as_str().unwrap()), "{ket}: {}", &s[..300.min(s.len())]);
        assert_eq!((s.encode_utf16().count() as u64, fnv(s)), (q["n"].as_u64().unwrap(), q["fnv"].as_u64().unwrap()), "{ket}");
        assert!(q["nm"].as_str().unwrap().starts_with(&p.awalan()), "{ket}: {} vs {}", q["nm"], p.awalan());
    };
    for (var, potong, tutup) in [("biasa", true, true), ("tanpa_potong", false, true), ("tanpa_tutup", true, false)] {
        sama(&p.teks_str(tgl, potong, tutup), &k[var]["str"], &format!("{var} .str"));
        sama(&p.teks_dxf(potong, tutup), &k[var]["dxf"], &format!("{var} .dxf"));
    }
    sama(&p.teks_csv(), &k["csv"], ".csv");
}

#[test]
fn ekspor_staging_sama_dengan_html() {
    staging_ekspor("stg");
}

#[test]
fn ekspor_staging_sektor_sama_dengan_html() {
    staging_ekspor("stg_sec");
}
