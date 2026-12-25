//! Paritas block model 3D di dalam desain (a60 `b3Run` / `b3Draw`) dan kelas / filter per unsur (a84) dengan Pit Studio HTML 0.1.45.
//! Kunci `data/bm3d/bm3d_k.json.gz` (demo_k.mdl) dan `bm3d_oktree.json.gz` (octree rekaan, tiga atribut); perekam `ekspor_bm3d.js`.
mod umum;
use ps_core::bm3d::{self, Atur, KelasUnsur, Saring, Skema};
use ps_core::laporan_bm::{self, Permukaan};
use ps_core::{Proyek, cadangan, mdl};
use serde_json::Value;

fn f(v: &Value) -> f64 {
    v.as_f64().unwrap()
}
/// angka atau teks isian; kosong = None
fn isi(v: &Value) -> Option<f64> {
    v.as_f64().or_else(|| v.as_str().and_then(|s| s.parse().ok()))
}
/// {"0":true,"w":true} → {0, −1}; `k` = jumlah kelas (indeks k = waste di `hide`)
fn tutup(v: &Value, k: i32) -> std::collections::BTreeSet<i32> {
    v.as_object().into_iter().flatten().filter(|(_, v)| **v == true).map(|(q, _)| q.parse().map_or(-1, |i: i32| if i >= k { -1 } else { i })).collect()
}

fn cek(kunci: &str, berkas: &str) {
    let p: Proyek = Proyek::dari_json(&String::from_utf8(umum::byte("demo_k.json")).unwrap()).unwrap();
    let s = cadangan::siapkan(&p).unwrap();
    let (rt, rd) = laporan_bm::raster_proyek(p.hitung.as_ref().unwrap());
    let (rt, rd) = (rt.unwrap(), rd.unwrap());
    let e = umum::json(&format!("bm3d/{kunci}"));
    let m = mdl::baca_mdl(&mut umum::mdl(berkas), berkas, &mdl::OpsiMdl::default(), &mut |_, _, _| {}).unwrap();
    let q = bm3d::siapkan(&m, Permukaan { raster: &rt, tin: s.topo.as_ref() }, Permukaan { raster: &rd, tin: s.desain.as_ref() }).unwrap();
    assert_eq!(q.m.n as f64, f(&e["mn"]));
    let mut a = s.aturan.clone();
    (a.attr, a.sg, a.sgc) = (e["attr"].as_str().unwrap().into(), Some(e["sg"].as_str().unwrap().into()), f(&e["sgc"]));
    let mut kls: KelasUnsur = q.m.num.iter().map(|(k, v)| (k.clone(), bm3d::kelas_otomatis(v))).collect();
    for (k, v) in e["kls"].as_object().unwrap() {
        let r: Vec<(String, f64, Option<f64>, String)> =
            v.as_array().unwrap().iter().map(|r| (r["m"].as_str().unwrap().into(), f(&r["lo"]), isi(&r["hi"]), r["c"].as_str().unwrap().into())).collect();
        assert_eq!(kls[k].iter().map(|r| (r.m.clone(), r.lo, r.hi, format!("#{:06x}", r.c))).collect::<Vec<_>>(), r, "kelas otomatis {k}");
    }
    kls.insert(a.attr.clone(), bm3d::kelas_utama(&a));
    for (nm, v) in e["v"].as_object().unwrap() {
        let o = &v["o"];
        let teks = |k: &str| o[k].as_str().filter(|s| !s.is_empty()).unwrap_or(&a.attr).to_string();
        let mut u = Atur { attr: teks("attr"), ka: teks("ka"), gradasi: o["mode"] == "grad", dalam: o["inDes"] != false, zlo: isi(&o["zlo"]), zhi: isi(&o["zhi"]), lo: isi(&o["lo"]), hi: isi(&o["hi"]), ..Default::default() };
        if let Some(r) = o["ramp"].as_str() {
            u.skema = Skema::SEMUA.into_iter().find(|s| s.nama() == r).unwrap();
        }
        let k = kls[&u.ka].len() as i32;
        let h = if u.ka == a.attr { &o["hide"] } else { &o["hideK"][&u.ka] };
        u.tutup.insert(u.ka.clone(), tutup(h, k));
        for q in o["flt"].as_array().into_iter().flatten() {
            let a = q["a"].as_str().unwrap().to_string();
            let t = tutup(&q["h"], kls[&a].len() as i32);
            u.saring.push(Saring { kelas: q["md"] == "kls", lo: isi(&q["lo"]), hi: isi(&q["hi"]), tutup: t, a });
        }
        let h = q.pilih(&u, &a, &kls);
        assert_eq!(h.n.iter().map(|n| *n as f64).collect::<Vec<_>>(), v["c"].as_array().unwrap().iter().map(f).collect::<Vec<_>>(), "{nm}");
        for (x, y) in h.ton.iter().zip(v["t"].as_array().unwrap()) {
            assert!((x - f(y)).abs() <= 1e-9 * x.max(1.0), "{nm} ton {x} {y}");
        }
        assert_eq!((h.v.unwrap().to_vec(), h.z.unwrap().to_vec()), (vec![f(&v["v"][0]), f(&v["v"][1])], vec![f(&v["z"][0]), f(&v["z"][1])]), "{nm}");
        let hash = h.blok.iter().fold(0i64, |h, &b| {
            let b = b as usize;
            (h * 31 + ps_core::desain::klip::js_round((q.m.x[b] * 7.0 + q.m.y[b] * 3.0 + q.m.z[b] * 11.0) * 8.0) as i64) % 1_000_000_007
        });
        assert_eq!(hash as f64, f(&v["h"]), "{nm}: blok / urutan");
        let w = bm3d::warna(&q, &h, &u, &kls);
        for (c, i) in v["q"].as_array().unwrap().iter().zip((0..).step_by((h.blok.len() / 150).max(1))) {
            assert!((0..3).all(|j| (w[i][j] as f64 - f(&c[3 + j])).abs() < 2e-5), "{nm} warna {i}: {:?} ≠ {c}", w[i]);
        }
        if u.gradasi {
            assert_eq!(bm3d::batas(&u, &h).to_vec(), v["lohi"].as_array().unwrap().iter().map(f).collect::<Vec<_>>(), "{nm}");
        }
    }
    // kursor: sinar tegak lurus di atas blok terpilih mengenai blok teratas di kolom itu
    let u = Atur { attr: a.attr.clone(), ka: a.attr.clone(), ..Default::default() };
    let h = q.pilih(&u, &a, &kls);
    let b = h.blok[h.blok.len() / 2] as usize;
    let o = [q.m.x[b], q.m.y[b], 0.0];
    let k = bm3d::kena(&q, &h, &o, [0.0, 0.0, 9000.0], [0.0, 0.0, -1.0], u.celah).unwrap();
    let atas = |b: usize| q.m.z[b] + q.m.sz[b] as f64 * 0.47;
    let di = |i: usize| (q.m.x[i] - o[0]).abs() <= q.m.sx[i] as f64 * 0.47 && (q.m.y[i] - o[1]).abs() <= q.m.sy[i] as f64 * 0.47;
    let maks = h.blok.iter().map(|&i| i as usize).filter(|&i| di(i)).map(atas).fold(f64::MIN, f64::max);
    assert!((atas(k.0 as usize) - maks).abs() < 1e-3 && (9000.0 - k.1 as f64 - maks).abs() < 0.01);
    assert!(bm3d::kena(&q, &h, &o, [0.0, 0.0, 9000.0], [0.0, 0.0, 1.0], u.celah).is_none());
}

#[test]
fn block_model_di_desain_demo_k() {
    cek("bm3d_k.json", "demo_k.mdl");
}
#[test]
fn block_model_di_desain_oktree() {
    cek("bm3d_oktree.json", "cadangan/oktree_k.mdl");
}
