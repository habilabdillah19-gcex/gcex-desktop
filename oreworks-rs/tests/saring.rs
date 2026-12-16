//! Tahap 5c: filter lubang bor (`holePass` terbungkus kampanye) terhadap HTML 0.40.2.
//! Data sintetis dibuat di sini; `OW_UJI_TULIS=<dir>` menulis `saring.json` untuk skrip acuan HTML.
use oreworks::format::V;
use oreworks::lapangan::SetKampanye;
use oreworks::model::Lubang;
use oreworks::saring::{h_bench, rngs, FilterBor};

include!("acuan_saring.in");

/// pembangkit acak sederhana (LCG) agar data sama di setiap jalan
struct Acak(u64);
impl Acak {
    fn f(&mut self) -> f64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
}

/// 80 lubang fiktif: (id, src, kp, p dalam desimeter relatif origin 0, au per segmen)
fn lubang() -> Vec<(String, String, Option<String>, Vec<i64>, Vec<f64>)> {
    let mut a = Acak(7);
    (0..80)
        .map(|i| {
            let bench = [285, 290, 295, 300, 305, 310][i % 6];
            let (id, src) = match i % 5 {
                0 => (format!("GC_{bench}_{i:03}"), "GC"),
                1 => (format!("PDH-{i:03}"), "EKS"),
                2 => (format!("RC_{bench}_{i:02}"), "GC"),
                3 => (format!("X{i}"), "GC"),
                _ => (format!("DDH{i}_A"), "EKS"),
            };
            let kp = (i % 7 == 2).then(|| "k1".to_string());
            let z0 = 2800 + (a.f() * 450.0) as i64;
            let (e, n) = ((a.f() * 2000.0) as i64, (a.f() * 2000.0) as i64);
            let ns = 2 + (a.f() * 6.0) as usize;
            let mut p = Vec::new();
            for k in 0..=ns {
                p.extend([e + k as i64 * 3, n, z0 - k as i64 * 15]);
            }
            let au = (0..ns).map(|_| if a.f() < 0.2 { f64::NAN } else { (a.f() * a.f() * 4.0 * 1000.0).round() / 1000.0 }).collect();
            (id, src.to_string(), kp, p, au)
        })
        .collect()
}

fn kampanye() -> serde_json::Value {
    serde_json::json!({"list": [
        {"id": "gc", "nm": "GC", "jenis": "GC", "col": "#1565c0", "on": true},
        {"id": "eks", "nm": "Eksplorasi", "jenis": "EKS", "col": "#222222", "on": true},
        {"id": "k1", "nm": "RC", "jenis": "GC", "col": "#e53935", "on": true},
        {"id": "k2", "nm": "Filter 295", "jenis": "GC", "col": "#43a047", "on": false, "par": ["gc"], "f": {"id": "", "bench": "295", "rl0": "", "rl1": "", "ore": ""}},
        {"id": "k3", "nm": "Ore GC", "jenis": "GC", "col": "#fb8c00", "on": false, "par": ["gc", "k1"], "f": {"id": "", "bench": "", "rl0": "", "rl1": "300", "ore": "ada", "cut": 0.5, "len": 1, "el": "Au"}}
    ], "atur": [], "cw": {"m": "kp", "cut": "", "len": 1, "st": "max", "kls": "", "kol": ""}, "n": 4})
}

/// (nama, filter, kampanye menyala)
fn kasus() -> Vec<(&'static str, FilterBor, [bool; 5])> {
    let f = |id: &str, bench: &str, rl0: &str, rl1: &str, ore: &str, kp: &str| FilterBor {
        id: id.into(),
        bench: bench.into(),
        rl0: rl0.into(),
        rl1: rl1.into(),
        ore: ore.into(),
        kp: kp.into(),
        ..Default::default()
    };
    let on = [true, true, true, false, false];
    vec![
        ("kosong", f("", "", "", "", "", ""), on),
        ("id", f("_295_ ; pdh", "", "", "", "", ""), on),
        ("bench", f("", "295; 300-310", "", "", "", ""), on),
        ("bench_rl", f("", "-5-290", "", "", "", ""), on),
        ("rl", f("", "", "290", "310.5", "", ""), on),
        ("ore_ada", f("", "", "", "", "ada", ""), on),
        ("ore_tak_k1", f("", "", "", "", "tak", "k1"), on),
        ("eks_id_gc", f("GC", "", "", "", "", "eks"), on),
        ("eks_mati", f("", "", "", "", "", ""), [true, false, true, false, false]),
        ("bench_huruf", f("", "abc", "", "", "", ""), on),
        ("rl_huruf", f("", "", "x", "", "", ""), on),
        ("turunan_k2", f("", "", "", "", "", ""), [false, false, false, true, false]),
        ("turunan_k3", f("", "", "", "", "", ""), [false, false, false, false, true]),
        ("k3_id", f("RC", "", "", "", "", "k3"), [true, true, true, false, true]),
    ]
}

fn ke_lubang(l: &[(String, String, Option<String>, Vec<i64>, Vec<f64>)]) -> Vec<Lubang> {
    l.iter()
        .map(|(id, src, kp, p, au)| Lubang {
            id: id.clone(),
            src: src.clone(),
            p: p.chunks_exact(3).map(|c| [c[0] as f64 / 10.0, c[1] as f64 / 10.0, c[2] as f64 / 10.0]).collect(),
            au: au.clone(),
            kp: kp.clone(),
            collar_rl: p[2] as f64 / 10.0,
            cx: Vec::new(),
        })
        .collect()
}

fn sidik(v: &[usize]) -> u64 {
    v.iter().fold(0u64, |h, &x| (h * 31 + x as u64) % 1_000_000_007)
}

#[test]
fn saring_sama_dengan_html() {
    let l = lubang();
    if let Ok(d) = std::env::var("OW_UJI_TULIS") {
        std::fs::create_dir_all(&d).unwrap();
        let holes: Vec<_> = l.iter().map(|(id, src, kp, p, au)| serde_json::json!({"id": id, "src": src, "kp": kp, "p": p, "au": au.iter().map(|x| if x.is_nan() { serde_json::Value::Null } else { serde_json::json!(x) }).collect::<Vec<_>>()})).collect();
        let ks: Vec<_> = kasus().iter().map(|(n, f, on)| serde_json::json!({"nm": n, "id": f.id, "bench": f.bench, "rl0": f.rl0, "rl1": f.rl1, "ore": f.ore, "kp": f.kp, "on": on})).collect();
        std::fs::write(format!("{d}/saring.json"), serde_json::json!({"holes": holes, "kampanye": kampanye(), "kasus": ks}).to_string()).unwrap();
    }
    let hs = ke_lubang(&l);
    let mut kp = SetKampanye::dari(&V::dari_json(&kampanye()));
    let mut hasil = Vec::new();
    for (nm, f, on) in kasus() {
        for (c, o) in kp.list.iter_mut().zip(on) {
            c.on = o;
        }
        let lolos: Vec<usize> = hs.iter().enumerate().filter(|(_, h)| f.lolos(h, &kp, &on)).map(|(i, _)| i).collect();
        hasil.push((nm, lolos.len(), sidik(&lolos)));
    }
    let bench: Vec<f64> = hs.iter().map(h_bench).collect();
    let sb = bench.iter().map(|b| *b as i64 as u64).fold(0u64, |h, x| (h * 31 + x) % 1_000_000_007);
    assert_eq!(sb, ACUAN_BENCH, "hBench");
    assert_eq!(hasil.len(), ACUAN_SARING.len(), "{hasil:?}");
    for (a, b) in hasil.iter().zip(ACUAN_SARING.iter()) {
        assert_eq!((a.0, a.1, a.2), (b.0, b.1, b.2), "kasus {}", a.0);
    }
}

#[test]
fn rngs_seperti_html() {
    assert_eq!(rngs("295; 300-310"), vec![(295.0, 295.0), (300.0, 310.0)]);
    assert_eq!(rngs("-5-290 abc 1e2"), vec![(-5.0, 290.0), (100.0, 100.0)]);
    assert!(rngs("abc").is_empty());
}

/// Bagian `kampanye` yang ditulis ulang utuh mempertahankan kunci HTML (`mrg`, `f` mentah, `ids`, `cw` string).
#[test]
fn kampanye_json_bolak_balik() {
    let mut j = kampanye();
    j["list"].as_array_mut().unwrap().push(serde_json::json!({"id": "k4", "nm": "Gab", "jenis": "GC", "col": "#00acc1", "on": true, "par": ["gc", "eks"], "mrg": true}));
    j["list"].as_array_mut().unwrap().push(serde_json::json!({"id": "k5", "nm": "Beku", "jenis": "EKS", "col": "#6d4c41", "on": false, "ids": ["PDH-001", "X3"]}));
    j["cw"]["kls"] = "0,5 ; 1".into();
    j["atur"] = serde_json::json!([{"aw": "RC", "kp": "k1"}]);
    let kp = SetKampanye::dari(&V::dari_json(&j));
    let on: Vec<bool> = kp.list.iter().map(|c| c.on).collect();
    let k = kp.json(&on);
    assert_eq!(k["list"], j["list"]);
    assert_eq!(k["cw"], j["cw"]);
    assert_eq!(k["atur"], j["atur"]);
    assert_eq!(k["n"], j["n"]);
    assert_eq!(kp.cw_kls, vec![0.5, 1.0]);
    // bagian kosong → kampanye bawaan + CW0
    let b = SetKampanye::dari(&V::Null).json(&[true, true]);
    assert_eq!(b["list"][0]["id"], "gc");
    assert_eq!(b["cw"]["m"], "kp");
}
