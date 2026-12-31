//! Komposit sampel: inti `KM.hitung` dibandingkan dengan Ore Works HTML 0.40.2 pada interval sintetis (LCG)
//! × kombinasi parameter. `OW_UJI_TULIS=<dir>` menulis `komposit.json` untuk skrip acuan HTML.
use oreworks::komposit::{hitung, parse_float, to_fixed, to_fixed_s};
use serde_json::{json, Map, Value as J};

struct Lcg(u64);
impl Lcg {
    fn f(&mut self) -> f64 {
        self.0 = (self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407)) >> 1;
        (self.0 >> 11) as f64 / (1u64 << 52) as f64
    }
}

type Selang = Vec<(f64, f64, Option<f64>)>;

fn data() -> Vec<Selang> {
    let mut r = Lcg(20261216);
    (0..60)
        .map(|_| {
            let n = 3 + (r.f() * 25.0) as usize;
            let mut d = (r.f() * 5.0 * 4.0).round() / 4.0;
            let mut v = Vec::new();
            for _ in 0..n {
                let l = [0.5, 1.0, 1.0, 1.5, 2.0, 0.25, 3.0][(r.f() * 7.0) as usize];
                // celah / tumpang tindih sesekali
                let g = r.f();
                if g < 0.1 {
                    d += 0.75;
                } else if g < 0.15 {
                    d -= 0.5;
                }
                let x = r.f();
                let val = if x < 0.08 { None } else { Some((r.f() * r.f() * 4.0 * 1000.0).round() / 1000.0) };
                v.push((d, d + l, val));
                d += l;
            }
            v.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
            v
        })
        .collect()
}

fn param() -> Vec<J> {
    vec![
        json!({}),
        json!({"cut": "0,8", "minOre": "2", "maxCons": "1,5"}),
        json!({"cut": 0.3, "dir": "up", "maxInc": "2", "maxCons": ""}),
        json!({"cut": 1, "dir": "both", "miss": "avg", "cap": "2,5", "dua": true}),
        json!({"cut": "0.5", "minOre": 3, "keepS": true, "minLG": "1.2", "fix": "0,1"}),
        json!({"cut": 0.6, "maxInc": "0", "maxCons": "0", "minOre": "0,5", "dir": "both"}),
        json!({"cut": "1.5x", "minOre": "", "maxCons": "abc", "miss": "avg"}),
    ]
}

fn wt(f: f64, t: f64) -> f64 {
    (t - f) * (0.6 + 0.3 * ((f * 7.0).sin()).abs())
}

#[test]
fn komposit_sama_dengan_html() {
    let ds = data();
    let ps = param();
    if let Ok(d) = std::env::var("OW_UJI_TULIS") {
        let j = json!({"data": ds.iter().map(|v| v.iter().map(|a| json!([a.0, a.1, a.2])).collect::<Vec<_>>()).collect::<Vec<_>>(), "par": ps});
        std::fs::write(std::path::Path::new(&d).join("komposit.json"), j.to_string()).unwrap();
    }
    let acuan: J = serde_json::from_str(include_str!("acuan_komposit.json")).unwrap();
    let acuan = acuan.as_array().unwrap();
    let mut k = 0;
    let mut gagal = vec![];
    for (pi, p) in ps.iter().enumerate() {
        let p: Map<String, J> = p.as_object().unwrap().clone();
        for (di, a) in ds.iter().enumerate() {
            for pakai_wt in [false, true] {
                let w: Option<&dyn Fn(f64, f64) -> f64> = if pakai_wt { Some(&wt) } else { None };
                let rs = hitung(a, &p, w);
                let html: Vec<[f64; 8]> = acuan[k].as_array().unwrap().iter().map(|r| {
                    let mut o = [0.0; 8];
                    for (i, x) in r.as_array().unwrap().iter().enumerate() {
                        o[i] = x.as_f64().unwrap();
                    }
                    o
                }).collect();
                if rs != html {
                    gagal.push(format!("par {pi} data {di} wt {pakai_wt}:\nRust {rs:?}\nHTML {html:?}"));
                }
                k += 1;
            }
        }
    }
    assert!(gagal.is_empty(), "{} beda dari {k}\n{}", gagal.len(), gagal.iter().take(3).cloned().collect::<Vec<_>>().join("\n"));
}

#[test]
fn tofixed_dan_parsefloat_seperti_js() {
    assert_eq!(to_fixed_s(0.125, 2), "0.13");
    assert_eq!(to_fixed_s(1.005, 2), "1.00");
    assert_eq!(to_fixed_s(0.03125, 4), "0.0313");
    assert_eq!(to_fixed_s(-2.5, 0), "-3");
    assert_eq!(to_fixed_s(9.99996, 4), "10.0000");
    assert_eq!(to_fixed(1.23456789, 4), 1.2346);
    assert_eq!(parse_float("1.5abc"), Some(1.5));
    assert_eq!(parse_float(" -2e3x"), Some(-2000.0));
    assert_eq!(parse_float(".5"), Some(0.5));
    assert_eq!(parse_float("5."), Some(5.0));
    assert_eq!(parse_float("abc"), None);
    assert_eq!(parse_float("1e"), Some(1.0));
}

mod umum;

fn kasus_set() -> Vec<(&'static str, J)> {
    vec![
        ("Au dasar", json!({"el": "Au_ppm"})),
        ("Cu", json!({"el": "Cu_pct", "cut": "0,15", "minOre": "2"})),
        ("Au tt", json!({"el": "Au_ppm", "cut": "1", "tt": true, "dip": "60", "dd": "90", "dir": "both"})),
        ("", json!({"el": "Au_ppm", "kp": "gc", "cut": "0,3", "miss": "avg"})),
    ]
}

#[test]
fn set_komposit_sama_dengan_html() {
    use oreworks::komposit::{par_lengkap, simpan_set, Komposit};
    let dir = std::env::temp_dir().join(format!("owrs_km_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let berkas = umum::project(&dir);
    if let Ok(d) = std::env::var("OW_UJI_TULIS") {
        std::fs::copy(&berkas, std::path::Path::new(&d).join("komposit.owproj")).unwrap();
        let k: Vec<J> = kasus_set().into_iter().map(|(n, p)| json!({"nm": n, "par": p})).collect();
        std::fs::write(std::path::Path::new(&d).join("komposit_set.json"), J::Array(k).to_string()).unwrap();
    }
    let p = oreworks::model::Project::buka(&berkas).unwrap();
    let mut km = Komposit::default();
    let mut pesan = vec![];
    for (nm, par) in kasus_set() {
        km.par = par_lengkap(par.as_object().unwrap());
        pesan.push(simpan_set(&mut km, &p, &|i| p.dataset[i].on, nm).unwrap());
    }
    let acuan: J = serde_json::from_str(include_str!("acuan_komposit_set.json")).unwrap();
    assert_eq!(pesan, acuan["pesan"].as_array().unwrap().iter().map(|x| x.as_str().unwrap().to_string()).collect::<Vec<_>>());
    for (i, s) in km.sets.iter().enumerate() {
        let h = &acuan["sets"][i];
        assert_eq!(s.nm, h["nm"].as_str().unwrap());
        let rows: Vec<(String, Vec<[f64; 8]>)> = h["rows"].as_object().unwrap().iter().map(|(k, v)| (k.clone(), v.as_array().unwrap().iter().map(|r| {
            let mut o = [0.0; 8];
            for (j, x) in r.as_array().unwrap().iter().enumerate() { o[j] = x.as_f64().unwrap(); }
            o
        }).collect())).collect();
        let mut a = s.rows.clone();
        let mut b = rows;
        a.sort_by(|x, y| x.0.cmp(&y.0));
        b.sort_by(|x, y| x.0.cmp(&y.0));
        assert_eq!(a, b, "set {}", s.nm);
        km.act = Some(s.id.clone());
        assert_eq!(km.csv().unwrap(), h["csv"].as_str().unwrap(), "csv {}", s.nm);
        // Ekspor XYZ: baris sama dengan csv(), titik tengah dihitung ulang di sini dengan jalan kaki di lintasan lubang
        let x = km.csv_xyz(&p, &|i| p.dataset[i].on).unwrap();
        let brs: Vec<Vec<&str>> = x.trim_end().split("\r\n").map(|l| l.split(',').collect()).collect();
        assert_eq!(brs[0][..7], ["HoleID", "From", "To", "X", "Y", "Z", "Status"]);
        assert_eq!(brs.len(), km.csv().unwrap().trim_end().split("\r\n").count());
        for b in &brs[1..] {
            let hole = p.dataset.iter().flat_map(|d| d.lubang.iter()).find(|q| q.id == b[0]).unwrap();
            let mid = (b[1].parse::<f64>().unwrap() + b[2].parse::<f64>().unwrap()) / 2.0;
            let (mut sisa, mut t) = (mid, *hole.p.last().unwrap());
            for w in hole.p.windows(2) {
                let l = ((w[1][0] - w[0][0]).powi(2) + (w[1][1] - w[0][1]).powi(2) + (w[1][2] - w[0][2]).powi(2)).sqrt();
                if sisa <= l {
                    t = [0, 1, 2].map(|j| w[0][j] + (w[1][j] - w[0][j]) * sisa / l);
                    break;
                }
                sisa -= l;
            }
            for j in 0..3 {
                assert!((b[3 + j].parse::<f64>().unwrap() - (t[j] + p.origin[j])).abs() < 6e-4, "{} {mid}: {} vs {}", b[0], b[3 + j], t[j] + p.origin[j]);
            }
        }
    }
    // simpan → buka
    assert_eq!(Komposit::dari(&km.json()), km);
    std::fs::remove_dir_all(&dir).ok();
}
