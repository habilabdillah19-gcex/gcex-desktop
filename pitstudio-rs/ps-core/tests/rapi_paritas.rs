//! Kerapian string & permukaan (a11 tidyGet) dan "Cari pengaturan yang lebih rapi" (tidySearch): tiap pengaturan yang diuji HTML
//! memberi angka yang sama, dan pengaturan yang disarankan sama. Kunci `data/rapi/rapi.json.gz` (`ekspor_rapi.js`).
mod umum;
use ps_core::desain::klip::Sudut;
use ps_core::desain::rapi::{Nilai, Setelan, cari, kandidat, psm_efektif, setelan_project};
use ps_core::desain::{Konteks, Opsi};
use serde_json::Value;
use std::sync::atomic::{AtomicBool, AtomicUsize};

fn project(sk: &Value) -> Value {
    let mut pj = umum::json(["proyek/k.pit.json", "stage/stg.pit.json", "rapi/dua.pit.json"][sk["f"].as_u64().unwrap() as usize]);
    for (k, v) in sk["ubah"].as_object().unwrap() {
        pj[k] = v.clone();
    }
    pj
}

/// `o` HTML → pengaturan yang benar-benar dipakai (tombol Bulat menaikkan penghalusan < 6 m menjadi 8 m)
fn setelan(o: &Value, k0: &Setelan) -> Setelan {
    let sudut = if o["cor"] == "round" { Sudut::Round } else { Sudut::Miter };
    let b = |v: &Value, d: bool| v.as_bool().unwrap_or(d);
    Setelan {
        psm: psm_efektif(o["psm"].as_str().unwrap(), sudut),
        sudut,
        sf: b(&o["sf"], true),
        lipatan: b(&o["fold"], false),
        arah: o["dir"].as_f64().unwrap(),
        pola: o["pat"].as_str().unwrap_or(&k0.pola).into(),
        tanpa_jalan: o["off"].as_array().map_or(k0.tanpa_jalan.clone(), |a| a.iter().map(|x| x.as_u64().unwrap() as usize).collect()),
        ujung_bulat: b(&o["rnd"], true),
        besar: b(&o["big"], false),
    }
}

fn beda(n: &Nilai, c: &Value) -> Vec<String> {
    let mut e = Vec::new();
    let mut f = |k: &str, a: f64, b: f64| {
        if !((a - b).abs() <= 1e-6 * b.abs().max(1.0)) {
            e.push(format!("{k} {a} ≠ {b}"));
        }
    };
    let j = |k: &str| c[k].as_f64().unwrap_or(0.0);
    for (k, v) in [("ends", n.ujung), ("dang", n.gantung), ("crossDz", n.silang), ("noReason", n.tak_patuh), ("seg", n.ruas), ("wavy", n.gelombang), ("wavyN", n.n_gelombang), ("rr", n.tepi), ("zj", n.lompat), ("brk", n.putus)] {
        f(k, v as f64, j(k));
    }
    f("vol", n.vol, j("vol"));
    f("zf", n.z_lantai, j("zf"));
    f("step", n.anak.map_or(0.0, |a| a.dz), c["step"]["dz"].as_f64().unwrap_or(0.0));
    for (k, v) in [("wavyx", n.x_gelombang), ("rrx", n.x_tepi)] {
        for i in 0..3 {
            f(k, v.map_or(0.0, |p| p[i]), c[k][i].as_f64().unwrap_or(0.0));
        }
    }
    e
}

#[test]
fn kerapian_dan_saran_sama_dengan_html() {
    umum::kunci_baru();
    let kunci = umum::json("rapi/rapi.json");
    let pilih = std::env::var("ONLY").unwrap_or_default();
    let mut e: Vec<String> = Vec::new();
    for (nm, sk) in kunci.as_object().unwrap().iter().filter(|q| pilih.is_empty() || pilih == *q.0) {
        let pj = project(sk);
        let mut k = Konteks::dari_pit(&pj).unwrap();
        if sk["stage"] == true {
            k = k.staging().unwrap();
        }
        let op = Opsi::default();
        let maju = AtomicUsize::new(0);
        let c = cari(&k, &op, 4, &maju, &AtomicBool::new(false));
        assert_eq!(c.baris.len(), kandidat(&k, &op).len());
        assert_eq!(maju.into_inner(), c.baris.len());
        let rows = sk["rows"].as_array().unwrap();
        for r in rows {
            let s = setelan(&r["o"], &c.baris[0].set);
            let Some(b) = c.baris.iter().find(|b| b.set.sama(&s)) else {
                e.push(format!("{nm} · {}: tidak diuji Rust ({s:?})", r["nm"]));
                continue;
            };
            match (&b.nilai, r["err"].as_str()) {
                (Ok(n), None) => e.extend(beda(n, &r["c"]).into_iter().map(|x| format!("{nm} · {}: {x}", r["nm"]))),
                (Err(a), Some(b)) if a == b => {}
                (a, b) => e.push(format!("{nm} · {}: {:?} ≠ {b:?}", r["nm"], a.as_ref().err())),
            }
        }
        let bh = setelan(&rows[sk["best"].as_u64().unwrap() as usize]["o"], &c.baris[0].set);
        let br = &c.baris[c.terbaik];
        println!("{nm}: {} pengaturan · terbaik {} {:?} skor {:?} → {:?}", c.baris.len(), c.terbaik, br.set, c.baris[0].nilai.as_ref().map(|n| n.skor()), br.nilai.as_ref().map(|n| n.skor()));
        if !br.set.sama(&bh) {
            e.push(format!("{nm}: saran {:?} ≠ {bh:?}", br.set));
        }
        // Pakai: pengaturan disimpan ke project lalu dibaca lagi sama
        if sk["stage"] != true {
            for b in &c.baris {
                let mut p2 = pj.clone();
                b.set.ke_project(&mut p2);
                let s2 = setelan_project(&p2).unwrap();
                assert!(s2.sama(&b.set), "{nm}: {s2:?} ≠ {:?}", b.set);
            }
        }
    }
    assert!(e.is_empty(), "\n{}", e.join("\n"));
}

#[test]
fn saran_peringatan_html() {
    use ps_core::desain::rapi::{perlu_saran, saran_peringatan};
    assert!(!perlu_saran("ℹ Jalan dibulatkan"));
    assert!(!perlu_saran("Cek jalan: 370 m · tersambung"));
    assert!(perlu_saran("⚠ Cek jalan: 370 m · ⚠ 30 titik jalan bertumpuk"));
    assert!(perlu_saran("⚠ Lantai RL 285.0 s/d RL 295.0 belum punya akses jalan"));
    let s = saran_peringatan("RL bawah 250 tidak tercapai — lantai RL 285.0.", 15.0, 300.0).unwrap();
    assert!(s.starts_with("Saran: isi RL bawah galian = 285.0 ") && s.contains("dasar RL 250 memang") && s.contains("(15 m)") && s.contains("(300 m²)"), "{s}");
    assert!(saran_peringatan("Bench RL 5: lantai lebih sempit dari 15 m dibuang", 15.0, 300.0).is_some());
    assert!(saran_peringatan("x. Saran: y lantai lebih sempit dari", 15.0, 300.0).is_none());
}
