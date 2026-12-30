//! Lereng menurut azimut (0.9.9): sudut muka dan berm diukur dari string hasil, per arah dinding, dan dibandingkan dengan isian.
mod umum;
use serde_json::{Value, json};

type P2 = [f64; 2];
fn dekat(p: P2, r: &[[f64; 3]]) -> (f64, P2) {
    let mut o = (1e18, p);
    for w in r.windows(2) {
        let (dx, dy) = (w[1][0] - w[0][0], w[1][1] - w[0][1]);
        let l = dx * dx + dy * dy;
        let t = if l > 0.0 { (((p[0] - w[0][0]) * dx + (p[1] - w[0][1]) * dy) / l).clamp(0.0, 1.0) } else { 0.0 };
        let q = [w[0][0] + dx * t, w[0][1] + dy * t];
        let d = (q[0] - p[0]).hypot(q[1] - p[1]);
        if d < o.0 {
            o = (d, q);
        }
    }
    o
}
/// persegi panjang 300 × 200 m di pusat data
fn proyek(mode: &str) -> (Value, P2) {
    let mut pj = umum::json("proyek/k.pit.json");
    pj["rOn"] = false.into();
    pj["ovr"] = json!([]);
    let a: Vec<P2> = pj["base"]["src"].as_array().unwrap().iter().map(|q| [q[0].as_f64().unwrap(), q[1].as_f64().unwrap()]).collect();
    let n = a.len() as f64;
    let c = a.iter().fold([0.0, 0.0], |m, q| [m[0] + q[0] / n, m[1] + q[1] / n]);
    let (x, y) = if mode == "bot" { (100.0, 60.0) } else { (190.0, 160.0) };
    pj["base"] = json!({"kind": "poly", "mode": mode, "z": 300.0, "src": [[c[0] - x, c[1] - y], [c[0] + x, c[1] - y], [c[0] + x, c[1] + y], [c[0] - x, c[1] + y]]});
    // topografi datar RL 350: sisi utara, timur, selatan, barat hanya berbeda karena aturan azimut
    let l = 700.0;
    let g: Vec<Vec<[f64; 3]>> = (0..=20).map(|i| (0..=20).map(|j| [c[0] - l + 70.0 * j as f64, c[1] - l + 70.0 * i as f64, 350.0]).collect()).collect();
    for t in pj["topo"].as_array_mut().unwrap() {
        t["L"] = json!(g);
    }
    (pj, c)
}
/// median sudut muka dan berm per sisi (utara, timur, selatan, barat); sampel di 40 % tengah tiap sisi
fn ukur(pj: &Value, c: P2) -> Result<([f64; 4], [f64; 4], f64), String> {
    let p = ps_core::pit_final::buat(pj)?;
    let s = &p.hasil.s;
    let h = p.prm[0];
    let (mut a, mut b): ([Vec<f64>; 4], [Vec<f64>; 4]) = Default::default();
    for q in s.iter().filter(|q| q.t == "crest") {
        // ruas lurus ≥ 10 m yang tepat menghadap utara / timur / selatan / barat, 5 titik di tengahnya
        let l2: f64 = q.pts.windows(2).map(|w| w[0][0] * w[1][1] - w[1][0] * w[0][1]).sum();
        for w in q.pts.windows(2) {
            let (dx, dy) = ((w[1][0] - w[0][0]) * l2.signum(), (w[1][1] - w[0][1]) * l2.signum());
            if dx.hypot(dy) < 10.0 || dx.abs().min(dy.abs()) > 0.02 * dx.hypot(dy) {
                continue;
            }
            let k = if dx.abs() > dy.abs() { if dx < 0.0 { 0 } else { 2 } } else if dy > 0.0 { 1 } else { 3 };
            for i in 2..7 {
            let u = i as f64 / 8.0;
            let p = [w[0][0] + (w[1][0] - w[0][0]) * u, w[0][1] + (w[1][1] - w[0][1]) * u];
            for (z, o) in [(q.z - h, &mut a[k]), (q.z, &mut b[k])] {
                let d = s.iter().filter(|r| (r.t == "toe" || r.t == "floor") && (r.z - z).abs() < 0.01).map(|r| dekat([p[0], p[1]], &r.pts).0).fold(1e18, f64::min);
                if d > 0.5 && d < 25.0 {
                    o.push(d);
                }
            }
            }
        }
    }
    let med = |mut v: Vec<f64>| {
        v.sort_by(f64::total_cmp);
        if v.is_empty() { f64::NAN } else { v[v.len() / 2] }
    };
    let a = a.map(|v| (h / med(v)).atan().to_degrees());
    Ok((a, b.map(med), p.vol.tot))
}

/// jarak crest → toe terkecil pada dinding yang menghadap 180° ± 40° terhadap bentuk awal (termasuk daerah transisi di dekatnya)
fn terkecil_utara(pj: &Value) -> f64 {
    let mut pj = pj.clone();
    pj["pss"] = json!("0"); // tanpa penghalusan gelombang string
    let p = ps_core::pit_final::buat(&pj).unwrap();
    let mut b: Vec<[f64; 3]> = pj["base"]["src"].as_array().unwrap().iter().map(|q| [q[0].as_f64().unwrap(), q[1].as_f64().unwrap(), 0.0]).collect();
    b.push(b[0]);
    let mut o = 1e18f64;
    for q in p.hasil.s.iter().filter(|q| q.t == "crest") {
        for w in q.pts.windows(2) {
            let m = [(w[0][0] + w[1][0]) / 2.0, (w[0][1] + w[1][1]) / 2.0];
            let (d, n) = dekat(m, &b);
            let r: Vec<P2> = b.iter().map(|q| [q[0], q[1]]).collect();
            let s = if ps_core::desain::klip::in_poly(m, &r) { -1.0 } else { 1.0 };
            let az = ((n[0] - m[0]) * s).atan2((n[1] - m[1]) * s).to_degrees().rem_euclid(360.0);
            if d < 1.0 || (az - 180.0).abs() > 40.0 {
                continue;
            }
            let e = p.hasil.s.iter().filter(|r| (r.t == "toe" || r.t == "floor") && (r.z - q.z + p.prm[0]).abs() < 0.01).map(|r| dekat(m, &r.pts).0).fold(1e18, f64::min);
            o = o.min(e);
        }
    }
    o
}

#[test]
fn dari_dasar() {
    periksa("bot");
}
#[test]
fn dari_puncak() {
    periksa("top");
}
#[test]
fn batas_topo() {
    periksa("topo");
}

fn periksa(mode: &str) {
    umum::kunci_baru();
    // dinding utara menghadap selatan (180°); sisi selatan ikut umum (65°, berm 4 m)
    let saz = json!([
        {"nm": "Utara", "az0": 135, "az1": 225, "A": 45, "B": 8},
        {"nm": "Timur", "az0": 225, "az1": 315, "A": 70, "B": 5},
        {"nm": "Barat", "az0": 45, "az1": 135, "A": 55},
    ]);
    let mut salah = Vec::new();
    {
        for jalan in [false, true] {
            let (mut pj, c) = proyek(mode);
            pj["rOn"] = jalan.into();
            for l in [-1.0, 0.0, 30.0] {
                let (ma, mb) = if l < 0.0 { ([65.0; 4], [4.0; 4]) } else { ([45.0, 70.0, 65.0, 55.0], [8.0, 5.0, 4.0, 4.0]) };
                if l >= 0.0 {
                    pj["saz"] = saz.clone();
                    pj["sazl"] = json!(l);
                }
                let t0 = std::time::Instant::now();
                let r = ukur(&pj, c).unwrap();
                let dt = t0.elapsed().as_secs_f64();
                println!("{mode} jalan {jalan} transisi {l}: muka U T S B {:.2?} berm {:.2?} vol {:.0} · {dt:.1} dtk", r.0, r.1, r.2);
                for k in 0..4 {
                    // dari puncak dengan jalan: lekuk jalan dihaluskan ke dalam (`smBelow`), dinding boleh lebih landai dari rencana
                    let landai = mode == "top" && jalan && r.0[k] < ma[k];
                    if !((landai || (r.0[k] - ma[k]).abs() <= 0.7) && (r.1[k] - mb[k]).abs() <= 0.1) {
                        salah.push(format!("{mode} jalan {jalan} transisi {l} sisi {k}: {:.2}° berm {:.2} m, rencana {}° / {} m", r.0[k], r.1[k], ma[k], mb[k]));
                    }
                }
                if l > 0.0 && !jalan {
                    let d = terkecil_utara(&pj);
                    println!("  sisi 45° paling curam {:.1}°", (5.0 / d).atan().to_degrees());
                    if d < 5.0 - 0.35 {
                        salah.push(format!("{mode}: dinding 45° menjadi {:.1}° di dekat transisi", (5.0 / d).atan().to_degrees()));
                    }
                }
            }
        }
    }
    assert!(salah.is_empty(), "{}", salah.join("\n"));
}

/// Perdalam pit impor: dinding baru di bawah lantai lama mengikuti sektor azimut (acuan = lantai lama), jalan tetap menyambung
#[test]
fn perdalam_mengikuti_azimut() {
    umum::kunci_baru();
    let (mut pj, c) = proyek("bot");
    let l: Vec<Vec<[f64; 3]>> = ps_core::pit_final::buat(&pj).unwrap().hasil.s.iter().map(|q| q.pts.clone()).collect();
    let v0 = ps_core::desain::edit::perdalam(&pj, &l, 285.0).unwrap();
    pj["saz"] = json!([{"nm": "Utara", "az0": 135, "az1": 225, "A": 40}]);
    pj["sazl"] = json!(20);
    let v1 = ps_core::desain::edit::perdalam(&pj, &l, 285.0).unwrap();
    let mut o = Vec::new();
    for h in [&v0, &v1] {
        // jarak crest 295 → toe 290 di tengah sisi utara dan selatan
        let y = |jenis: &[&str], z: f64, s: f64| {
            h.s.iter()
                .filter(|q| jenis.contains(&q.0.as_str()) && (q.1 - z).abs() < 0.01)
                .flat_map(|q| q.2.windows(2))
                .filter(|w| (w[0][0] - c[0]) * (w[1][0] - c[0]) <= 0.0)
                .map(|w| (w[0][1] - c[1]) * s)
                .fold(f64::MIN, f64::max)
        };
        for s in [1.0, -1.0] {
            o.push((5.0 / (y(&["crest"], 295.0, s) - y(&["toe", "crest"], 290.0, s))).atan().to_degrees());
        }
    }
    println!("muka U S sebelum {:.1} {:.1} · dengan azimut {:.1} {:.1}", o[0], o[1], o[2], o[3]);
    assert!((o[0] - 65.0).abs() < 0.6 && (o[1] - 65.0).abs() < 0.6 && (o[2] - 40.0).abs() < 0.6 && (o[3] - 65.0).abs() < 0.6, "{o:?}");
}

/// Paritas terhadap HTML 0.1.53 (a115): kunci `data/azimut/azimut_k.json.gz` dari `ekspor_azimut.js`. String hasil (tipe, RL, titik)
/// identik bit, volume sama, dan tabel lereng per sektor (.csv) sama persis.
fn paritas(sk: &str) {
    umum::kunci_baru();
    let k: Value = serde_json::from_slice(&umum::byte("azimut/azimut_k.json")).unwrap();
    let mut pj: Value = serde_json::from_slice(&umum::byte("proyek/k.pit.json")).unwrap();
    let r = &k[sk];
    for (a, b) in r["ubah"].as_object().unwrap() {
        pj[a] = b.clone();
    }
    let p = ps_core::pit_final::buat(&pj).unwrap();
    let js = r["S"].as_array().unwrap();
    let mut beda = Vec::new();
    for (i, (a, b)) in p.hasil.s.iter().zip(js).enumerate() {
        let pts: Vec<[f64; 3]> = b["pts"].as_array().unwrap().iter().map(|q| [0, 1, 2].map(|i| q[i].as_f64().unwrap())).collect();
        if a.t != b["t"].as_str().unwrap() || a.z != b["z"].as_f64().unwrap() || a.pts != pts {
            beda.push(format!("string {i}: {} RL {} n {} · HTML {} RL {} n {}", a.t, a.z, a.pts.len(), b["t"], b["z"], pts.len()));
        }
    }
    println!("{sk}: {} string (HTML {}), vol {:.3} (HTML {}), beda {}", p.hasil.s.len(), js.len(), p.vol.tot, r["vol"], beda.len());
    assert!(beda.is_empty() && p.hasil.s.len() == js.len(), "{}", beda[..beda.len().min(6)].join("\n"));
    let v = r["vol"].as_f64().unwrap();
    assert!((p.vol.tot - v).abs() <= 1e-6 * v.abs(), "volume {} ≠ {v}", p.vol.tot);
    let csv = ps_core::desain::azimut::teks_csv(&ps_core::desain::Konteks::dari_pit(&pj).unwrap(), Some(&p), false);
    for (a, b) in csv.lines().zip(r["csv"].as_str().unwrap().lines()) {
        assert_eq!(a, b);
    }
}
macro_rules! paritas {
    ($($n:ident),*) => { mod html { $(#[test] fn $n() { super::paritas(stringify!($n)); })* } };
}
paritas!(dasar, dasar_jalan, tegas_per_bench, zona_transisi, puncak, topo, topo_jalan);
