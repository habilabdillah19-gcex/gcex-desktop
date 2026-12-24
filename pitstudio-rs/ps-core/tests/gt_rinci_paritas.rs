//! Paritas kategori ore, unsur lain, tujuan material (a36 `GT.cats` / `GT.ex` / `GT.destR`, `gtAgg`, `gtCsvX`) dan preset kelas GC-Ex
//! (`gtPreset`) dengan Pit Studio HTML 0.1.45. Kunci `data/gt_rinci/*.json.gz` dari `ekspor_gt_rinci.js`.
mod umum;
use ps_core::cadangan::{self, Kategori, Rinci, Tujuan};
use ps_core::laporan_bm::{self as lb, OpsiLaporan, Permukaan};
use ps_core::{Proyek, mdl};
use serde_json::Value;

fn f(v: &Value) -> f64 {
    v.as_f64().unwrap_or(f64::NAN)
}
fn dekat(a: f64, b: f64) -> bool {
    a == b || (a - b).abs() <= 1e-9 * b.abs().max(1.0)
}
fn kategori(v: &Value) -> Vec<Kategori> {
    v.as_array().into_iter().flatten().map(|c| Kategori { nama: c["nm"].as_str().unwrap().into(), lo: c["lo"].as_f64(), hi: c["hi"].as_f64() }).collect()
}
fn tujuan(v: &Value) -> Vec<Tujuan> {
    let sf = |v: &Value| match v.as_str() {
        Some("yes") => Some(true),
        Some("no") => Some(false),
        _ => None,
    };
    v.as_array().into_iter().flatten().map(|r| Tujuan { kelas: r["m"].as_str().unwrap().into(), sulfida: sf(&r["sf"]), ke: r["d"].as_str().unwrap().into() }).collect()
}
fn sama(j: &lb::Jumlah, v: &Value) -> bool {
    let b = v["v"].as_array().unwrap();
    let a: Vec<f64> = [&j.t, &j.gt, &j.v, &j.xm, &j.xt].into_iter().flatten().copied().collect();
    let c = v["c"].as_array().map_or(&[][..], |c| c);
    a.len() == b.len() && a.iter().zip(b).all(|(a, b)| dekat(*a, f(b))) && j.kat.len() == c.len() && j.kat.iter().zip(c).all(|(j, c)| sama(j, c))
}

fn cek(kunci: &str, berkas: &str) {
    let p = Proyek::dari_json(&String::from_utf8(umum::byte("demo_k.json")).unwrap()).unwrap();
    let s = cadangan::siapkan(&p).unwrap();
    let (rt, rd) = lb::raster_proyek(p.hitung.as_ref().unwrap());
    let (rt, rd) = (rt.unwrap(), rd.unwrap());
    let topo = Permukaan { raster: &rt, tin: s.topo.as_ref() };
    let des = Permukaan { raster: &rd, tin: s.desain.as_ref() };
    let e = umum::json(&format!("gt_rinci/{kunci}"));
    let m = mdl::baca_mdl(&mut umum::mdl(berkas), berkas, &mdl::OpsiMdl::default(), &mut |_, _, _| {}).unwrap();
    for (nm, v) in e["v"].as_object().unwrap() {
        let o = &v["o"];
        let teks = |k: &str| o[k].as_str().unwrap_or("").to_string();
        let mut a = s.aturan.clone();
        a.proporsional = v["r"]["rule"] == "prop";
        a.rinci = Rinci {
            atribut: (o["sfOn"] == true).then(|| teks("sx")),
            // yang benar-benar dilaporkan HTML (gtExList membuang atribut SG hanya saat block model dimuat)
            unsur: serde_json::from_value(v["ex"].clone()).unwrap(),
            umum: teks("dest"),
            waste: teks("wdest"),
            ..Default::default()
        };
        // kategori & tujuan yang diganti skenario; selain itu bawaan
        if o["cats"].is_array() {
            a.rinci.kategori = kategori(&o["cats"]);
        } else {
            let b = kunci.contains("oktree").then_some(2.7).unwrap_or(1.28);
            a.rinci.kategori = Rinci::oksida(b);
        }
        if o["destR"].is_array() {
            a.rinci.tujuan = tujuan(&o["destR"]);
        }
        let op = OpsiLaporan { hb: f(&v["hb"]), poli: Vec::new(), luar: false, presisi: true };
        let h = if v["r"]["md"] == "des" { lb::laporan_desain(&m, topo, des, &a, &op) } else { lb::laporan_topo(&m, topo, &a, &op) }.unwrap();
        assert_eq!(serde_json::json!(h.isi.unsur), v["ex"], "{nm}: unsur");
        assert_eq!(serde_json::json!(h.isi.kat), if v["cats"].is_null() { serde_json::json!([]) } else { v["cats"].clone() }, "{nm}: kategori");
        let r = lb::agregasi(&h, a.kelas.len());
        assert!(sama(&r.total, &v["tot"]), "{nm} total {:?} vs {}", r.total, v["tot"]);
        for b in &r.baris {
            let i = h.atas.iter().position(|q| *q == b.atas).unwrap();
            assert!(sama(&b.j, &v["rows"][i]), "{nm} bench {}", b.atas);
        }
        let dl = lb::tujuan(&h.rek, &h.isi, &a);
        let baris: Vec<(String, &lb::Jumlah)> = r.baris.iter().map(|b| (lb::label_bench(b), &b.j)).collect();
        let baris: Vec<([&str; 1], &lb::Jumlah)> = baris.iter().map(|b| ([b.0.as_str()], b.1)).collect();
        let c = lb::csv_kolom(["Bench"], &baris, ([&format!("Total {}", v["nm"].as_str().unwrap())], &r.total), &a.kelas, &h.isi, &dl, "KET");
        // selain baris keterangan
        let bersih = |s: &str| s.split("\r\n").filter(|l| !l.starts_with("\"KET") && !l.starts_with("\"Block model:")).map(String::from).collect::<Vec<_>>();
        assert_eq!(bersih(&c), bersih(v["csv"].as_str().unwrap()), "{nm} csv");
    }
    let pr = lb::preset_gcex(&e["preset"]).unwrap();
    let k = e["pr"].as_array().unwrap();
    assert_eq!(pr.len(), k.len());
    for (p, k) in pr.iter().zip(k) {
        assert_eq!(p.nama, k["nm"].as_str().unwrap());
        let r: Vec<_> = k["rules"].as_array().unwrap().iter().map(|r| (r["m"].as_str().unwrap(), f(&r["lo"]), r["hi"].as_f64())).collect();
        assert_eq!(p.kelas.iter().map(|q| (q.nama.as_str(), q.lo, q.hi)).collect::<Vec<_>>(), r);
        assert_eq!((&p.tujuan, p.umum.as_str(), Rinci::oksida(p.batas.unwrap())), (&tujuan(&k["destR"]), k["dest"].as_str().unwrap(), kategori(&k["cats"])));
        assert_eq!(p.atribut.as_deref(), k["attr"].as_str());
    }
    assert_eq!(pr[0].kategori, Some(true));
    assert!(lb::preset_gcex(&serde_json::json!({"a": [1]})).is_err());
}

#[test]
fn rinci_demo_k() {
    cek("rinci_k.json", "demo_k.mdl");
}
#[test]
fn rinci_oktree() {
    cek("rinci_oktree.json", "cadangan/oktree_k.mdl");
}
