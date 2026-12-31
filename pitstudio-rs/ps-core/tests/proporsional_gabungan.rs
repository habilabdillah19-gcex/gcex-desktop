//! Regresi 0.9.10: aturan proporsional menilai blok gabungan dari 4 × 4 kolom untuk seluruh blok, dengan poligon dan bench menurut pusatnya.
//! Hasil blok gabungan harus sama dengan model yang sama yang ditulis dalam blok minimum. (Jadwal jalur alat: `gt_jalur_paritas`.)
mod umum;
use ps_core::laporan_bm::{self as lb, OpsiLaporan, Permukaan};
use ps_core::{Proyek, cadangan, mdl};
use std::collections::BTreeMap;

type Jml = BTreeMap<String, [f64; 3]>;

fn sama(nm: &str, a: &Jml, b: &Jml) {
    let nol = [0.0; 3];
    for k in a.keys().chain(b.keys()) {
        let (p, q) = (a.get(k).unwrap_or(&nol), b.get(k).unwrap_or(&nol));
        assert!(p.iter().zip(q).all(|(p, q)| (p - q).abs() <= 1e-6 * q.abs().max(1.0)), "{nm} {k}: gabungan {p:?} vs terpecah {q:?}");
    }
    assert!(b.len() > 5, "{nm}: {} baris", b.len());
}

#[test]
fn blok_gabungan_sama_dengan_model_terpecah() {
    let p = Proyek::dari_json(&std::fs::read_to_string(umum::data().join("demo_k.json")).unwrap()).unwrap();
    let s = cadangan::siapkan(&p).unwrap();
    let (rt, rd) = lb::raster_proyek(p.hitung.as_ref().unwrap());
    let (rt, rd) = (rt.unwrap(), rd.unwrap());
    let m = mdl::baca_mdl(&mut umum::mdl("cadangan/oktree_k.mdl"), "oktree_k.mdl", &Default::default(), &mut |_, _, _| {}).unwrap();
    let k = umum::pecah(&m);
    assert!(k.n > 5 * m.n && k.sub_min() == m.sub_min());
    let (topo, des) = (Permukaan { raster: &rt, tin: s.topo.as_ref() }, Permukaan { raster: &rd, tin: s.desain.as_ref() });
    // segi empat miring di tengah desain: tepinya memotong blok gabungan
    let (cx, cy) = (rd.x0 + rd.nx as f64 * rd.cell / 2.0, rd.y0 + rd.ny as f64 * rd.cell / 2.0);
    let poli = vec![vec![[cx - 71.0, cy - 13.0], [cx + 9.0, cy - 67.0], [cx + 63.0, cy + 21.0], [cx - 17.0, cy + 58.0]]];
    for prop in [true, false] {
        let mut a = s.aturan.clone();
        a.proporsional = prop;
        for presisi in [true, false] {
            for (nm, desain, poli, luar) in [("desain", true, vec![], false), ("desain poligon", true, poli.clone(), false), ("desain luar", true, poli.clone(), true), ("topografi poligon", false, poli.clone(), false)] {
                let hit = |m: &mdl::ModelBlok| {
                    let o = OpsiLaporan { hb: 10.0, poli: poli.clone(), luar, presisi };
                    let h = if desain { lb::laporan_desain(m, topo, des, &a, &o) } else { lb::laporan_topo(m, topo, &a, &o) }.unwrap();
                    let mut j = Jml::new();
                    for r in &h.rek {
                        let q = j.entry(format!("RL {} kelas {}", h.atas[r.bi], r.kc)).or_default();
                        (q[0], q[1], q[2]) = (q[0] + r.t, q[1] + r.vol, q[2] + if r.g.is_nan() { 0.0 } else { r.t * r.g });
                    }
                    j
                };
                sama(&format!("{nm}, proporsional {prop}, TIN {presisi}"), &hit(&m), &hit(&k));
            }
            let hit = |m: &mdl::ModelBlok| {
                let h = cadangan::hitung(&s.grid, &s.lantai, Some((m, s.topo.as_ref().filter(|_| presisi), s.desain.as_ref().filter(|_| presisi))), &a).unwrap();
                h.blok.iter().map(|b| (b.key(), [b.ore, b.met, b.waste])).collect::<Jml>()
            };
            sama(&format!("cadangan, proporsional {prop}, TIN {presisi}"), &hit(&m), &hit(&k));
        }
    }
}
