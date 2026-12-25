//! Blok tambang dari pit yang didesain (a40 mbCalc, a31 schGridFit, a41 uxBndDesign), pustaka unit (a53), kalender (a54 / a67)
//! terhadap Pit Studio HTML 0.1.45 — kunci `data/blok/blok_k.json.gz` dari `data/blok/ekspor_blok.js`.
mod umum;
use ps_core::bentuk_blok::{self as bb, Dasar, Kalender, Ukuran, Unit};
use ps_core::cadangan::{AturanData, siapkan};
use serde_json::Value;

fn f(v: &Value) -> f64 {
    v.as_f64().unwrap_or(f64::NAN)
}
fn dekat(a: f64, b: f64) -> bool {
    a == b || (a - b).abs() <= 1e-9 * b.abs().max(1.0)
}
fn fnv(b: impl Iterator<Item = [u8; 4]>) -> u64 {
    b.flatten().fold(0x811c9dc5u32, |h, x| (h ^ x as u32).wrapping_mul(0x01000193)) as u64
}

/// `plQClick`: antrean sesudah tiap klik (Shift = keluarkan; "!" = Jalankan)
fn klik(b: &[ps_core::jadwal::BlokJ], kunci: &Value) {
    let mut k = ps_core::rencana::Klik::default();
    for (n, q) in kunci.as_array().unwrap().iter().enumerate() {
        if q[0] == "!" {
            k.n_antrean = k.antrean.len();
            continue;
        }
        let i = b.iter().position(|o| q[0] == o.key.as_str()).unwrap();
        k.klik(b, i, f(&q[1]) == 1.0);
        assert_eq!(serde_json::json!(k.antrean), q[2], "klik ke-{n}");
    }
}

#[test]
fn blok_dari_pit_sama_dengan_html() {
    let kunci = umum::json("blok/blok_k.json");
    let mut pj = umum::json("proyek/k.pit.json");
    pj["rOn"] = false.into();
    let p = ps_core::pit_final::buat(&pj).unwrap();
    assert!(dekat(p.vol.tot, f(&kunci["vol"])), "volume pit {} vs {}", p.vol.tot, kunci["vol"]);
    let isi = ps_core::proyek_pit::isi(&pj);
    let topo_l = &isi.topo[0].l;
    let tz = |x: f64, y: f64| p.topo_z(x, y);
    let batas = bb::batas_dari_pit(&p, &tz).unwrap();
    let html: Vec<[f64; 2]> = kunci["batas"].as_array().unwrap().iter().map(|q| [f(&q[0]), f(&q[1])]).collect();
    assert_eq!(batas.len(), html.len());
    assert!(batas.iter().zip(&html).all(|(a, b)| dekat(a[0], b[0]) && dekat(a[1], b[1])), "{batas:?}\n{html:?}");
    let mut e = Vec::new();
    for (nm, k) in kunci["blok"].as_object().unwrap() {
        let u: Ukuran = serde_json::from_value(k.get("u").cloned().unwrap_or(serde_json::json!({}))).unwrap();
        let bnd = k["bnd"].as_array().map_or(html.clone(), |b| b.iter().map(|q| [f(&q[0]), f(&q[1])]).collect());
        let at: AturanData = serde_json::from_value(k["aturan"].clone()).unwrap();
        let mut h = bb::bentuk(&bnd, &u, &tz, Some(topo_l), &Dasar::Pit(&p), at, None).unwrap();
        let mut c = |n: &str, ok: bool, t: String| {
            if !ok {
                e.push(format!("{nm} {n}: {t}"));
            }
        };
        let (a, b) = (&h.ukuran, &k["ukur"]);
        c("ukuran", [(a.bench, "bench"), (a.strip, "strip"), (a.blok, "blok"), (a.kotak, "kotak"), (a.lapis, "lapis")].iter().all(|q| dekat(q.0, f(&b[q.1]))), format!("{a:?} vs {b}"));
        let s = siapkan(&h.proyek).unwrap();
        let g = &k["grid"];
        c("grid", (s.grid.nx as f64, s.grid.ny as f64) == (f(&g["nx"]), f(&g["ny"])) && s.grid.s0 == f(&g["s0"]) && s.grid.t0 == f(&g["t0"]) && s.grid.ux == f(&g["ux"]) && s.grid.uy == f(&g["uy"]), format!("{} {} {} {} vs {g}", s.grid.nx, s.grid.ny, s.grid.s0, s.grid.t0));
        // Float32Array HTML: NaN kanonik 0x7fc00000
        let sidik = |v: &[f32]| fnv(v.iter().map(|z| if z.is_nan() { 0x7fc00000u32.to_le_bytes() } else { z.to_le_bytes() }));
        for (n, v, a, b) in [("topografi", &s.grid.z0, "z0", "z0s"), ("lantai", &s.lantai.fl, "fl", "fls")] {
            let jum: f64 = v.iter().map(|z| if z.is_nan() { 0.0 } else { *z as f64 }).sum();
            c(n, sidik(v) == k[a].as_u64().unwrap(), format!("jumlah RL {jum} vs {}", k[b]));
        }
        for (n, v, a) in [("strip", &h.proyek.strip, "cs"), ("blok", &h.proyek.blokx, "cb")] {
            c(n, fnv(v.iter().map(|x| x.unwrap_or(-1).to_le_bytes())) == k[a].as_u64().unwrap(), "beda".into());
        }
        let bm = (k["bm"] == true).then(|| ps_core::mdl::baca_mdl(&mut umum::mdl("demo_k.mdl"), "demo_k.mdl", &Default::default(), &mut |_, _, _| {}).unwrap());
        let r = s.hitung(bm.as_ref()).unwrap();
        let hb = k["blok"].as_array().unwrap();
        c("jumlah blok", r.blok.len() == hb.len(), format!("{} vs {}", r.blok.len(), hb.len()));
        let beda: Vec<String> = r
            .blok
            .iter()
            .zip(hb)
            .filter(|(o, q)| {
                let v = [o.vol, o.ore, o.met, o.waste, o.wv, o.nb, o.i0 as f64, o.i1 as f64, o.j0 as f64, o.j1 as f64];
                q[0] != o.key().as_str() || v.iter().enumerate().any(|(i, x)| !dekat(*x, f(&q[i + 1])))
            })
            .map(|(o, q)| format!("{} {} {} vs {q}", o.key(), o.vol, o.ore))
            .take(3)
            .collect();
        c("isi blok", beda.is_empty(), beda.join(" ; "));
        bb::isi_blok(&mut h.proyek, &r);
        let j = bb::masukan_jadwal(&h.proyek, &r, "", Vec::new()).unwrap();
        if nm == "kadar" {
            klik(&j.blok, &kunci["klik"]);
        }
        c("masukan jadwal", j.blok.len() == h.proyek.blok.len() && j.grid.cx.len() == s.grid.nx * s.grid.ny && j.bh == h.ukuran.bench, format!("{} {}", j.blok.len(), h.proyek.blok.len()));
    }
    assert!(e.is_empty(), "{} beda:\n{}", e.len(), e.join("\n"));
}

#[test]
fn unit_dan_kalender_sama_dengan_html() {
    let kunci = umum::json("blok/blok_k.json");
    let l = kunci["unit"].as_array().unwrap();
    for (i, u) in Unit::bawaan().iter().enumerate() {
        let (h, mut q) = (&l[i], serde_json::to_value(u).unwrap());
        // nama tampil dirapikan (HTML: "Excavator 20 t (PC200)")
        assert_eq!((q["id"].take(), q["alat"].take()), (h["id"].clone(), h["alat"].clone()));
        assert_eq!(q["nm"], h["nm"]);
    }
    for h in l {
        let u: Unit = serde_json::from_value(h.clone()).unwrap();
        assert_eq!(u.kapasitas(), f(&h["kap"]), "{}", u.nm);
    }
    for q in kunci["kal"].as_array().unwrap() {
        let c: Kalender = serde_json::from_value(q["c"].clone()).unwrap();
        let p = c.susun(40).unwrap();
        let iso = |h: i64| {
            let (y, m, d) = bb::tanggal(h);
            format!("{y}-{m}-{d}")
        };
        let a: Vec<Value> = p.iter().map(|x| serde_json::json!([x.0.lab, x.0.shifts, iso(x.1), iso(x.2)])).collect();
        assert_eq!(a.len(), q["P"].as_array().unwrap().len());
        for (x, y) in a.iter().zip(q["P"].as_array().unwrap()) {
            assert!(x[0] == y[0] && f(&x[1]) == f(&y[1]) && x[2] == y[2] && x[3] == y[3], "{} {x} vs {y}", q["c"]);
        }
    }
}
