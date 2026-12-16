//! Laporan block model per bench (jendela Block model HTML 0.1.39: `gtDesign` / `gtTopo`) — proyek demo K + berkas
//! `data/demo_k.mdl` / model octree rekaan dibaca penuh oleh pembaca native, dibandingkan dengan kunci jawaban
//! `data/laporan_bm/laporan_k.json` / `laporan_oktree.json`
//! (dibuat dengan `data/laporan_bm/ekspor_laporan.js`). Raster topografi & desain (gridOf / tinFrom) juga dicek.
mod umum;
use ps_core::laporan_bm::{self, OpsiLaporan, Permukaan, Raster};
use ps_core::{Proyek, cadangan, mdl};
use serde_json::Value;

fn dekat(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-9 * b.abs().max(1.0)
}

fn cek_raster(nm: &str, r: &Raster, e: &Value) -> Vec<String> {
    let mut beda = Vec::new();
    for (k, v) in [("x0", r.x0), ("y0", r.y0), ("cell", r.cell), ("nx", r.nx as f64), ("ny", r.ny as f64)] {
        if v != e[k].as_f64().unwrap() {
            beda.push(format!("raster {nm} {k} {v} vs {}", e[k]));
        }
    }
    let (mut n, mut s) = (0usize, 0f64);
    for z in &r.z {
        if !z.is_nan() {
            n += 1;
            s += *z as f64;
        }
    }
    if n as f64 != e["n"].as_f64().unwrap() || !dekat(s, e["s"].as_f64().unwrap()) {
        beda.push(format!("raster {nm} terisi {n} / jumlah {s} vs {} / {}", e["n"], e["s"]));
    }
    for c in e["c"].as_array().unwrap() {
        let i = c[0].as_u64().unwrap() as usize;
        let ez = c[1].as_f64().map_or(f64::NAN, |v| v as f32 as f64);
        let z = r.z[i] as f64;
        if !(z == ez || (z.is_nan() && ez.is_nan())) {
            beda.push(format!("raster {nm} sel {i}: {z} vs {ez}"));
        }
    }
    beda
}

#[test]
fn laporan_bm_sama_dengan_html() {
    cek("laporan_k.json", "demo_k.mdl");
}

/// model octree rekaan (`data/cadangan/oktree_k.mdl`: blok induk 40 / 20 / 10 m + sub-blok 5 m)
#[test]
fn laporan_bm_oktree_sama_dengan_html() {
    cek("laporan_oktree.json", "cadangan/oktree_k.mdl");
}

fn cek(kunci: &str, berkas: &str) {
    let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data");
    let p = Proyek::dari_json(&std::fs::read_to_string(dir.join("demo_k.json")).unwrap()).unwrap();
    let s = cadangan::siapkan(&p).unwrap();
    let (rt, rd) = laporan_bm::raster_proyek(p.hitung.as_ref().unwrap());
    let (rt, rd) = (rt.unwrap(), rd.unwrap());
    let e: Value = umum::json(&format!("laporan_bm/{kunci}"));
    let mut beda = cek_raster("topografi", &rt, &e["topo_g"]);
    beda.extend(cek_raster("desain", &rd, &e["des_g"]));
    let mut f = umum::mdl(berkas);
    let m = mdl::baca_mdl(&mut f, berkas, &mdl::OpsiMdl::default(), &mut |_, _, _| {}).unwrap();
    let topo = Permukaan { raster: &rt, tin: s.topo.as_ref() };
    let des = Permukaan { raster: &rd, tin: s.desain.as_ref() };
    let poli: Vec<Vec<[f64; 2]>> = e["poly"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r.as_array().unwrap().iter().map(|q| [q[0].as_f64().unwrap(), q[1].as_f64().unwrap()]).collect())
        .collect();
    let k = s.aturan.kelas.len();
    for (nama, x) in e["v"].as_object().unwrap() {
        let mut a = s.aturan.clone();
        a.proporsional = nama.ends_with("_prop");
        let o = OpsiLaporan {
            hb: e["hb"].as_f64().unwrap(),
            poli: if nama.contains("poli") { poli.clone() } else { Vec::new() },
            luar: nama.ends_with("_luar"),
            presisi: !nama.ends_with("_raster"),
        };
        let h = if nama.starts_with("des") { laporan_bm::laporan_desain(&m, topo, des, &a, &o) } else { laporan_bm::laporan_topo(&m, topo, &a, &o) }.unwrap();
        let mut b = Vec::new();
        if h.n_in as f64 != x["nIn"].as_f64().unwrap() || h.np as f64 != x["np"].as_f64().unwrap() || h.rek.len() as f64 != x["nr"].as_f64().unwrap() {
            b.push(format!("blok {} bench {} rekaman {} vs {} {} {}", h.n_in, h.np, h.rek.len(), x["nIn"], x["np"], x["nr"]));
        }
        if !dekat(h.unc, x["unc"].as_f64().unwrap()) {
            b.push(format!("unc {} vs {}", h.unc, x["unc"]));
        }
        for (i, l) in x["lab"].as_array().unwrap().iter().enumerate() {
            let at = h.atas.get(i).copied().unwrap_or(f64::NAN);
            let w = laporan_bm::label_rl(at, at - h.hb);
            if l.as_str().unwrap() != w {
                b.push(format!("label {i}: {w} vs {l}"));
            }
        }
        if let Some(out) = x["out"].as_array() {
            let vol = x["vol"].as_array().unwrap();
            for (i, r) in h.rek.iter().enumerate().take(out.len() / 4) {
                let q = &out[i * 4..i * 4 + 4];
                let eg = q[3].as_f64().unwrap_or(f64::NAN);
                if r.bi as f64 != q[0].as_f64().unwrap()
                    || r.kc as f64 != q[1].as_f64().unwrap()
                    || !dekat(r.t, q[2].as_f64().unwrap())
                    || !(r.g == eg || (r.g.is_nan() && eg.is_nan()))
                    || !dekat(r.vol, vol[i].as_f64().unwrap())
                {
                    b.push(format!("rekaman {i}: {:?} vs {:?} vol {}", r, q, vol[i]));
                }
            }
        }
        // agregat per bench × kelas
        let mut ag = std::collections::BTreeMap::<String, [f64; 3]>::new();
        for r in &h.rek {
            let a = ag.entry(format!("{}|{}", r.bi, if r.kc < 0 { k as i32 } else { r.kc })).or_default();
            a[0] += r.t;
            a[1] += r.t * if r.g.is_nan() { 0.0 } else { r.g };
            a[2] += r.vol;
        }
        let ea = x["ag"].as_object().unwrap();
        if ea.len() != ag.len() {
            b.push(format!("sel agregat {} vs {}", ag.len(), ea.len()));
        }
        for (kk, ev) in ea {
            let v = ag.get(kk).copied().unwrap_or([f64::NAN; 3]);
            for c in 0..3 {
                if !dekat(v[c], ev[c].as_f64().unwrap()) {
                    b.push(format!("agregat {kk}[{c}] {} vs {}", v[c], ev[c]));
                }
            }
        }
        let r = laporan_bm::agregasi(&h, k);
        // CSV (gtCsvX): tabel per bench + total sama persis dengan HTML (bagian sebelum baris keterangan)
        if let Some(ec) = x["csv"].as_str() {
            let c = laporan_bm::csv(&r, &a.kelas, &format!("Total {}", x["nm"].as_str().unwrap()), "");
            let potong = |s: &str| s.split("\r\n\r\n").next().unwrap().to_string();
            let (c, ec) = (potong(&c), potong(ec));
            if c != ec {
                let i = c.lines().zip(ec.lines()).position(|(p, q)| p != q).unwrap_or(0);
                b.push(format!("CSV baris {i}: {:?} vs {:?}", c.lines().nth(i), ec.lines().nth(i)));
            }
        }
        println!(
            "{nama:14} {} blok · {} bench · ore {:.0} t @ {:.3} · waste {:.0} BCM · unc {:.0} · {} selisih",
            h.n_in,
            r.baris.len(),
            r.total.ore(),
            r.total.kadar().unwrap_or(0.0),
            r.total.waste(),
            h.unc,
            b.len()
        );
        beda.extend(b.into_iter().take(8).map(|t| format!("{nama}: {t}")));
    }
    assert!(beda.is_empty(), "{} selisih:\n{}", beda.len(), beda.join("\n"));
}
