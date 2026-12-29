//! a31 "Desain dari face position" terhadap Pit Studio HTML 0.1.45 — kunci `data/jalur/muka_k.json.gz` dari `ekspor_muka.js`.
mod umum;
use ps_core::desain::{Konteks, muka};
use ps_core::jalur::{self, Desain, Setelan, Tugas};
use serde_json::Value;
use std::sync::atomic::{AtomicBool, AtomicUsize};

fn f(v: &Value) -> f64 {
    v.as_f64().unwrap_or(f64::NAN)
}
fn dekat(a: f64, b: f64) -> bool {
    a == b || (a - b).abs() <= 1e-7 * b.abs().max(1.0)
}

fn uji(nm: &str) {
    umum::kunci_baru();
    let kunci = &umum::json("jalur/muka_k.json")[nm];
    let mut pj = umum::json("proyek/k.pit.json");
    for (k, v) in kunci["prm"].as_object().into_iter().flatten() {
        pj["prm"][k] = v.to_string().into();
    }
    let p = ps_core::pit_final::buat(&pj).unwrap();
    let s = &kunci["set"];
    let g = |n: &str| s[n].as_f64().unwrap_or(0.0);
    let a = Setelan { bx: g("schbx"), by: g("schby"), h: g("schh2"), az: g("schaz"), tepi: g("schmg"), sg: g("schsg"), shift: g("schsd"), lereng: g("schlr"), off: 0, mulai: None };
    let t: Vec<Tugas> = serde_json::from_value(kunci["tugas"].clone()).unwrap();
    let r = jalur::jalankan(&t, None, &a, &|x, y| p.topo_z(x, y), &[Desain::dari_pit(&p)]).unwrap();
    assert!(dekat(r.vtot, f(&kunci["vtot"])), "volume jadwal {} vs {}", r.vtot, kunci["vtot"]);
    let k = Konteks::dari_pit(&pj).unwrap();
    let b = muka::batas(&k, &r).unwrap();
    let kb = kunci["ring"].as_array().unwrap();
    assert!(b.len() == kb.len() && b.iter().zip(kb).all(|(a, b)| dekat(a[0], f(&b[0])) && dekat(a[1], f(&b[1]))), "batas {} vs {}", b.len(), kb.len());
    assert_eq!(muka::lantai(&r).unwrap(), f(&kunci["zf"]));
    let maju = AtomicUsize::new(0);
    let h = muka::jalankan(&k, &r, 3, &maju, &AtomicBool::new(false));
    let kr = kunci["res"].as_array().unwrap();
    if kr.is_empty() {
        let g = h.err().expect("HTML gagal");
        assert_eq!(kunci["galat"].as_str().unwrap().trim(), format!("Gagal: {g}"));
        return;
    }
    let h = h.unwrap();
    assert_eq!(h.len(), kr.len());
    let mut e = Vec::new();
    for (i, (a, b)) in h.iter().zip(kr).enumerate() {
        let n = match &a.nilai {
            Ok(n) if b["err"].is_null() => n,
            x => {
                if x.is_ok() || b["err"].is_null() || b["nm"] != a.nama {
                    e.push(format!("{i} {}: {:?} vs {b}", a.nama, x.as_ref().err()));
                }
                continue;
            }
        };
        for (kunci, v) in [("o", a.o), ("zf", a.zf), ("floor", n.lantai), ("vol", n.vol), ("dv", a.dv), ("sc", a.skor), ("noAcc", n.tanpa_akses), ("sb", n.sb as f64), ("brk", n.putus as f64), ("off", n.off), ("len", n.panjang)] {
            if !dekat(v, f(&b[kunci])) {
                e.push(format!("{i} {} {kunci}: {v} vs {}", a.nama, b[kunci]));
            }
        }
        if b["nm"] != a.nama {
            e.push(format!("{i}: {} vs {}", a.nama, b["nm"]));
        }
    }
    assert!(e.is_empty(), "\n{}", e.join("\n"));
    // Pakai sebagai desain: pit yang terpasang = simulasi yang dipilih
    let q = ps_core::pit_final::muka(&pj, &h[0]).unwrap();
    let v = h[0].nilai.as_ref().unwrap().vol;
    assert!((q.vol.tot - v).abs() < 0.02 * v, "pakai {} vs {v}", q.vol.tot);
}

#[test]
fn area() {
    uji("area");
}
#[test]
fn miring() {
    uji("miring");
}
#[test]
fn dangkal() {
    uji("dangkal");
}
#[test]
fn sedang() {
    uji("sedang");
}
