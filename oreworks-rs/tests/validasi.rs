//! Paritas pemetaan kolom & validasi tabel bor (`vgGuess` / `vgErr` / `vgMapped` / `vgGcat` / `vgCheck`) dengan HTML.
//! `OW_UJI_TULIS=<dir>` menulis kasus sintetis `validasi_kasus.json`; acuan HTML = `tests/acuan_validasi.json`.

use oreworks::bor::Csv;
use oreworks::validasi::{vg_check, vg_err, vg_gcat, vg_guess, vg_mapped, TabelPeta, KS};
use serde_json::{json, Value as J};
use std::collections::{HashMap, HashSet};

struct Acak(u64);
impl Acak {
    fn n(&mut self, m: usize) -> usize {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.0 >> 33) % m as u64) as usize
    }
    fn p(&mut self, pct: usize) -> bool {
        self.n(100) < pct
    }
}

fn pilih<'a>(a: &mut Acak, v: &[&'a str]) -> &'a str {
    v[a.n(v.len())]
}

fn angka(a: &mut Acak, x: f64, sep: char) -> String {
    let s = format!("{x}");
    if sep != ',' && a.p(20) {
        s.replace('.', ",")
    } else {
        s
    }
}

fn rusak(a: &mut Acak, s: String) -> String {
    match a.n(40) {
        0 => String::new(),
        1 => "abc".into(),
        2 => format!("-{s}"),
        3 => " ".into(),
        _ => s,
    }
}

/// satu set tabel (collar / survey / assay / geo) dengan header & isi bervariasi
fn set_kasus(seed: u64) -> J {
    let mut a = Acak(seed);
    let sep = [',', ';', '\t'][a.n(3)];
    let nh = 4 + a.n(10);
    let ids: Vec<String> = (0..nh).map(|i| format!("{}_{:02}", pilih(&mut a, &["GC", "EX", "DH", "TR"]), i + 1)).collect();
    let mut t = serde_json::Map::new();
    // collar
    if a.p(85) {
        let mut cols: Vec<(&str, &str)> = vec![
            (pilih(&mut a, &["Hole_ID", "BHID", "HoleID", "Lubang", "id"]), "id"),
            (pilih(&mut a, &["East", "Easting", "X", "Timur", "x_m", "Coord_E"]), "x"),
            (pilih(&mut a, &["North", "Northing", "Y", "Utara", "y_m", "Coord_N"]), "y"),
            (pilih(&mut a, &["RL", "Elev", "Z", "Elevasi", "rl_m", "Tinggi"]), "z"),
        ];
        if a.p(80) {
            cols.push((pilih(&mut a, &["Depth", "Total_Depth", "EOH", "Kedalaman", "Panjang", "Max Depth"]), "dep"));
        }
        if a.p(70) {
            cols.push((pilih(&mut a, &["Dip", "Incl", "Kemiringan", "Inklinasi"]), "dip"));
            cols.push((pilih(&mut a, &["Azimuth", "Azi", "Arah", "Bearing", "Azimut"]), "az"));
        }
        if a.p(50) {
            cols.push((pilih(&mut a, &["Hole_Purpose", "Jenis", "Type", "Tujuan"]), "pu"));
        }
        if a.p(40) {
            cols.push((pilih(&mut a, &["Campaign", "Rig", "Tahun", "Geologist"]), "oth"));
        }
        if a.p(30) {
            let j = a.n(cols.len());
            let c = cols.remove(j);
            cols.push(c);
        }
        let hd: Vec<String> = cols.iter().map(|c| c.0.to_string()).collect();
        let mut rows = Vec::new();
        for (i, id) in ids.iter().enumerate() {
            if a.p(5) {
                continue;
            }
            let row: Vec<String> = cols
                .iter()
                .map(|(_, r)| {
                    let v = match *r {
                        "id" => {
                            if a.p(4) {
                                ids[a.n(ids.len())].clone()
                            } else if a.p(3) {
                                String::new()
                            } else {
                                id.clone()
                            }
                        }
                        "x" => { let j = if a.p(4) { 90000.0 } else { 0.0 }; angka(&mut a, 400000.0 + i as f64 * 25.5 + j, sep) }
                        "y" => angka(&mut a, 8000000.0 + (i * 7) as f64, sep),
                        "z" => angka(&mut a, 220.0 + (i % 5) as f64 * 1.25, sep),
                        "dep" => angka(&mut a, 20.0 + (i * 3) as f64, sep),
                        "dip" => { let v = if a.p(5) { -95.0 } else { -60.0 - (i % 3) as f64 * 10.0 }; angka(&mut a, v, sep) }
                        "az" => { let v = if a.p(5) { 400.0 } else { (i * 37 % 360) as f64 }; angka(&mut a, v, sep) }
                        "pu" => pilih(&mut a, &["Grade Control", "Exploration", "Trench", ""]).to_string(),
                        _ => pilih(&mut a, &["2025", "RC-1", "A", ""]).to_string(),
                    };
                    if *r != "id" && *r != "pu" && *r != "oth" {
                        rusak(&mut a, v)
                    } else {
                        v
                    }
                })
                .collect();
            rows.push(row);
        }
        t.insert("collar".into(), json!({"sep": sep.to_string(), "hd0": hd, "rows": rows}));
    }
    // survey
    if a.p(60) {
        let cols = [
            pilih(&mut a, &["Hole_ID", "BHID", "Lubang"]),
            pilih(&mut a, &["Depth", "At", "Jarak", "Kedalaman", "Survey Depth"]),
            pilih(&mut a, &["Dip", "Incl", "Kemiringan", "dip_deg"]),
            pilih(&mut a, &["Azimuth", "Azi", "Arah", "azi_deg"]),
        ];
        let mut rows = Vec::new();
        for id in &ids {
            for d in [0.0, 15.0, 30.0] {
                if a.p(10) {
                    continue;
                }
                let idv = if a.p(5) { id.to_lowercase() } else if a.p(3) { "XX_99".into() } else { id.clone() };
                let dd = if a.p(4) { 0.0 } else { d };
                let s1 = angka(&mut a, dd, sep);
                let s1 = rusak(&mut a, s1);
                let s2 = angka(&mut a, -60.0, sep);
                let s2 = rusak(&mut a, s2);
                let s3 = angka(&mut a, 45.5, sep);
                let s3 = rusak(&mut a, s3);
                let r = vec![idv, s1, s2, s3];
                rows.push(r);
            }
        }
        t.insert("survey".into(), json!({"sep": sep.to_string(), "hd0": cols, "rows": rows}));
    }
    // assay & geo
    for k in ["assay", "geo"] {
        if !a.p(75) {
            continue;
        }
        let nama_bebas = a.p(25);
        let mut hd: Vec<String> = vec![
            pilih(&mut a, &["Hole_ID", "BHID", "Lubang", "hole"]).into(),
            if nama_bebas { "A".into() } else { pilih(&mut a, &["From", "mFrom", "Dari", "from_m", "Depth From"]).into() },
            if nama_bebas { "B".into() } else { pilih(&mut a, &["To", "mTo", "Sampai", "to_m", "Depth To"]).into() },
        ];
        let extra: Vec<&str> = if k == "assay" {
            let mut v = vec![pilih(&mut a, &["Au_ppm", "Au", "Au (g/t)", "Gold", "emas_gt", "AU_FA"])];
            for c in ["Cu_pct", "Ag", "Sample_ID", "Lab", "As_ppm", "QC"] {
                if a.p(45) {
                    v.push(c);
                }
            }
            v
        } else {
            let mut v = Vec::new();
            for c in ["Lith", "Litologi", "Alteration", "Ox", "Weathering", "Mineral", "Vein", "Domain", "Struct", "Remarks", "Kode", "Warna"] {
                if a.p(35) {
                    v.push(c);
                }
            }
            v
        };
        hd.extend(extra.iter().map(|s| s.to_string()));
        if a.p(15) {
            hd.push(String::new());
        }
        let mut rows = Vec::new();
        for id in &ids {
            let mut f = 0.0;
            let n = 1 + a.n(5);
            for _ in 0..n {
                let len = [1.0, 1.5, 2.0, 2.5, 3.0][a.n(5)];
                let mut fr = f;
                if a.p(5) {
                    fr -= 0.5;
                }
                if a.p(5) {
                    fr += 0.75;
                }
                let to = if a.p(3) { fr } else { fr + len };
                f = to;
                let idv = if a.p(3) { String::new() } else { id.clone() };
                let s1 = angka(&mut a, fr, sep);
                let s1 = rusak(&mut a, s1);
                let s2 = angka(&mut a, to, sep);
                let s2 = rusak(&mut a, s2);
                let mut r = vec![idv, s1, s2];
                for c in &extra {
                    r.push(match *c {
                        "Sample_ID" => {
                            if a.p(5) {
                                "S1".into()
                            } else if a.p(4) {
                                String::new()
                            } else {
                                format!("S{}", a.n(100000))
                            }
                        }
                        "Lab" | "QC" => pilih(&mut a, &["ALS", "INT", "std", ""]).into(),
                        _ if k == "assay" => match a.n(12) {
                            0 => "<0.01".into(),
                            1 => "-".into(),
                            2 => "n/a".into(),
                            3 => "abc".into(),
                            4 => "650".into(),
                            5 => String::new(),
                            _ => { let v = (a.n(500) as f64) / 100.0; angka(&mut a, v, sep) }
                        },
                        _ => pilih(&mut a, &["AND", "TUF", "SAP", "QV", "", "OX", "FR"]).into(),
                    });
                }
                if hd.len() > r.len() {
                    r.push("x".into());
                }
                if a.p(3) {
                    r.pop();
                }
                rows.push(r);
            }
        }
        t.insert(k.into(), json!({"sep": sep.to_string(), "hd0": hd, "rows": rows}));
    }
    J::Object(t)
}

fn csv_dari(v: &J) -> Csv {
    let hd0: Vec<String> = v["hd0"].as_array().unwrap().iter().map(|x| x.as_str().unwrap().to_string()).collect();
    let rows = v["rows"].as_array().unwrap().iter().map(|r| r.as_array().unwrap().iter().map(|x| x.as_str().unwrap().to_string()).collect()).collect();
    Csv { sep: v["sep"].as_str().unwrap().chars().next().unwrap(), hd: hd0.iter().map(|h| h.to_lowercase()).collect(), hd0, rows }
}

/// hasil Rust per set dalam bentuk yang sama dengan skrip acuan HTML
fn hitung(set: &J) -> J {
    let mut tabel: Vec<(&str, Csv, Vec<String>)> = Vec::new();
    let mut out = serde_json::Map::new();
    for k in KS {
        let Some(v) = set.get(k) else { continue };
        let tb = csv_dari(v);
        let map = vg_guess(k, &tb, &HashMap::new());
        tabel.push((k, tb, map));
    }
    let tp: HashMap<&str, TabelPeta> = tabel.iter().map(|(k, tb, map)| (*k, TabelPeta { tb, map })).collect();
    let r = vg_check(&tp, &HashSet::new());
    for (k, tb, map) in &tabel {
        let m = vg_mapped(k, tb, map);
        let o = &r[k];
        out.insert(
            k.to_string(),
            json!({
                "map": map,
                "err": vg_err(k, map),
                "hd0": m.hd0,
                "gcat": if *k == "geo" { J::Array(vg_gcat(tb, map).into_iter().map(|(a, b)| json!([a, b])).collect()) } else { J::Null },
                "iss": o.iss.iter().map(|q| json!([q.r, q.c, q.lv.to_string(), q.rule, q.msg])).collect::<Vec<_>>(),
                "rule": o.rule.iter().map(|q| json!([q.0, q.1.to_string(), q.2])).collect::<Vec<_>>(),
                "rows": baris_urut(&o.rows),
            }),
        );
    }
    J::Object(out)
}

fn baris_urut(r: &HashMap<usize, char>) -> J {
    let mut v: Vec<(usize, char)> = r.iter().map(|(a, b)| (*a, *b)).collect();
    v.sort();
    J::Array(v.into_iter().map(|(a, b)| json!([a, b.to_string()])).collect())
}

const N: u64 = 200;

#[test]
fn paritas_validasi() {
    let kasus: Vec<J> = (0..N).map(|i| set_kasus(1000 + i * 7919)).collect();
    if let Ok(d) = std::env::var("OW_UJI_TULIS") {
        std::fs::write(format!("{d}/validasi_kasus.json"), serde_json::to_string(&kasus).unwrap()).unwrap();
        return;
    }
    let acuan: Vec<J> = serde_json::from_str(include_str!("acuan_validasi.json")).unwrap();
    assert_eq!(acuan.len(), kasus.len());
    let mut beda = 0;
    for (i, (k, a)) in kasus.iter().zip(&acuan).enumerate() {
        let h = hitung(k);
        if &h != a {
            beda += 1;
            if beda <= 3 {
                eprintln!("kasus {i}:\nRust: {h}\nHTML: {a}\n");
            }
        }
    }
    assert_eq!(beda, 0, "{beda} kasus berbeda");
}

/// Header tidak baku (Timur / Utara / Elevasi / Dari / Sampai): jalur lama (`csvRead` → `dsBuild` langsung) tidak
/// mengenali kolomnya; jalur `vgFile` (tebak kategori → nama kanonik) mengimpor semua lubang seperti HTML 0.40.2.
#[test]
fn impor_header_tidak_baku() {
    use oreworks::bor::{csv_read, ds_build, Berkas};
    let collar = "Lubang;Timur;Utara;Elevasi;Kedalaman;Kemiringan;Arah;Jenis\nGC_01;400010,5;8000020;220,4;30;-90;0;Grade Control\nGC_02;400030;8000020;221;24;-60;90;Grade Control\nEX_01;400100;8000100;230;80,5;-60;45;Exploration\n";
    let assay = "Lubang,Dari,Sampai,Au_ppm,Lab\nGC_01,0,2,0.35,ALS\nGC_01,2,4,<0.01,ALS\nGC_01,4,6.5,1.25,ALS\nGC_02,0,3,0.8,ALS\nGC_02,3,6,6.2,ALS\nEX_01,30,42,2.2,INT\n";
    let geo = "Lubang,Dari,Sampai,Batuan,Ubahan\nGC_01,0,3,SAP,ARG\nGC_01,3,10,QV,SIL\nEX_01,0,40,AND,\n";
    let tabel = [("collar", collar), ("assay", assay), ("geo", geo)];
    // lama
    let lama: Vec<Berkas> = tabel.iter().map(|(k, t)| Berkas { name: format!("{k}.csv"), txt: t.to_string(), kind: k.to_string(), au: None, tb: None }).collect();
    let (d0, _) = ds_build(&lama, "uji", "upsert", "auto", None, &HashMap::new());
    assert_eq!(d0["holes"].as_array().map(|a| a.len()).unwrap_or(0), 0, "jalur lama memang tidak mengenali header");
    // baru
    let mut baru = Vec::new();
    let mut mentah = Vec::new();
    for (k, t) in tabel {
        let c = csv_read(t);
        let m = vg_guess(k, &c, &HashMap::new());
        assert_eq!(vg_err(k, &m), "", "{k}: {m:?}");
        mentah.push((k, c.clone(), m.clone()));
        let au = m.iter().position(|r| r == "au");
        baru.push(Berkas { name: format!("{k}.csv"), txt: String::new(), kind: k.into(), au, tb: Some(vg_mapped(k, &c, &m)) });
    }
    let (mut d, _) = ds_build(&baru, "uji", "upsert", "auto", None, &HashMap::new());
    let ids: Vec<&str> = d["holes"].as_array().unwrap().iter().map(|h| h["id"].as_str().unwrap()).collect();
    assert_eq!(ids, ["GC_01", "GC_02", "EX_01"]);
    let t: Vec<(&str, &str, &Csv, &[String])> = mentah.iter().map(|(k, c, m)| (*k, "x.csv", c, m.as_slice())).collect();
    oreworks::validasi::lampirkan(&mut d, &t, "auto");
    assert_eq!(d["gcat"], json!({"Batuan": "lith", "Ubahan": "alt"}));
    assert_eq!(d["raw"]["t"]["collar"]["map"], json!(["id", "x", "y", "z", "dep", "dip", "az", "pu"]));
}

/// Kadar negatif ditandai: di atas kadar positif terkecil kolomnya (atau ≤ −90) = tanpa assay, selain itu = batas deteksi.
#[test]
fn kadar_negatif_ditandai() {
    let hd0: Vec<String> = ["Hole_ID", "From", "To", "Au"].iter().map(|s| s.to_string()).collect();
    let rows: Vec<Vec<String>> = [["K1", "0", "2", "0.01"], ["K1", "2", "4", "-1"], ["K1", "4", "6", "-0.005"], ["K1", "6", "8", "-99"], ["K1", "8", "10", "1.5"]]
        .iter()
        .map(|r| r.iter().map(|s| s.to_string()).collect())
        .collect();
    let tb = Csv { sep: '.', hd: hd0.iter().map(|h| h.to_lowercase()).collect(), hd0, rows };
    let map = vg_guess("assay", &tb, &HashMap::new());
    let tp: HashMap<&str, TabelPeta> = [("assay", TabelPeta { tb: &tb, map: &map })].into_iter().collect();
    let r = vg_check(&tp, &HashSet::new());
    let iss: Vec<(usize, usize, &str)> = r["assay"].iss.iter().filter(|q| q.c == 3).map(|q| (q.r, q.c, q.rule)).collect();
    assert_eq!(iss, [(1, 3, "Nilai negatif: dibaca tanpa assay"), (2, 3, "Nilai negatif: dibaca batas deteksi"), (3, 3, "Nilai negatif: dibaca tanpa assay")]);
}

/// Kadar utama mengikuti data: tanpa kolom emas, kolom unsur pertama (Ni) menjadi kadar utama dan dataset
/// mengenali nama serta satuannya dari judul kolom di tabel mentah; data emas tetap tanpa penanda.
#[test]
fn kadar_utama_mengikuti_data() {
    let tabel = |hd: &[&str]| Csv { sep: '.', hd: hd.iter().map(|h| h.to_lowercase()).collect(), hd0: hd.iter().map(|s| s.to_string()).collect(), rows: vec![vec!["L1", "0", "2", "LIM", "0.8", "45"].iter().map(|s| s.to_string()).collect()] };
    let peta = |hd: &[&str]| vg_guess("assay", &tabel(hd), &HashMap::new());
    assert_eq!(peta(&["Hole_ID", "From", "To", "Code", "Ni_pct", "Fe"])[3..], ["oth", "au", "el"]);
    // emas tetap menang walau ada unsur lain di depannya
    assert_eq!(peta(&["Hole_ID", "From", "To", "Code", "Ni", "Au"])[3..], ["oth", "el", "au"]);
    let ds = |hd: &[&str]| {
        let j = json!({"nm": "A", "raw": {"kind": "auto", "t": {"assay": {"name": "a.csv", "tb": {"hd0": hd, "rows": [], "sep": "."}, "map": peta(hd)}}}});
        oreworks::model::dataset_dari(&oreworks::format::V::dari_json(&j), [0.0; 3]).utama
    };
    assert_eq!(ds(&["Hole_ID", "From", "To", "Code", "Ni_pct", "Fe"]), Some(("Ni".to_string(), "%".to_string())));
    assert_eq!(ds(&["Hole_ID", "From", "To", "Code", "Ni", "Au"]), None);
    assert_eq!(oreworks::model::dataset_dari(&oreworks::format::V::dari_json(&json!({"nm": "A"})), [0.0; 3]).utama, None);
}
