//! Unsur aktif (HTML "Ore Works 0.2 · unsur aktif"): satu pilihan unsur untuk warna lubang bor, penampang, peta level,
//! long section / profil strike / pertemuan vein dan envelope. Au = kadar bawaan (`h.au`); unsur lain dari kolom assay.
use crate::model::{Iv, Lubang, Project};
use regex::Regex;
use std::collections::HashMap;
use std::sync::LazyLock;

static RE_AU: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^au([_\s(]|$)").unwrap());
static RE_BUKAN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)moist|recov|weight|berat|batch|lab_|_ref|stat|qt_pct|sample").unwrap());

/// (kata pertama judul kolom, nama unsur, satuan lazim) untuk kolom kadar utama yang bukan emas
const UTAMA: &[(&str, &str, &str)] = &[
    ("AG", "Ag", "g/t"), ("SILVER", "Ag", "g/t"), ("PERAK", "Ag", "g/t"), ("PT", "Pt", "g/t"), ("PD", "Pd", "g/t"),
    ("NI", "Ni", "%"), ("NICKEL", "Ni", "%"), ("NIKEL", "Ni", "%"), ("CO", "Co", "%"), ("FE", "Fe", "%"), ("CU", "Cu", "%"),
    ("PB", "Pb", "%"), ("ZN", "Zn", "%"), ("SN", "Sn", "%"), ("MN", "Mn", "%"), ("CR", "Cr", "%"), ("AL", "Al", "%"),
    ("MGO", "MgO", "%"), ("SIO2", "SiO2", "%"), ("AL2O3", "Al2O3", "%"), ("FE2O3", "Fe2O3", "%"), ("CAO", "CaO", "%"),
];

/// `elUtama`: nama unsur dan satuan dari judul kolom yang dipetakan sebagai kadar utama.
/// `None` = emas atau judul tanpa nama unsur → tampil sebagai Au (g/t) seperti semula.
/// Satuan di judul (`_PCT`, `%`, `_PPM`, `_PPB`, `_GPT`) menang atas satuan lazim unsurnya.
pub fn utama_dari_judul(judul: &str) -> Option<(String, String)> {
    let j = judul.to_uppercase();
    let kata: Vec<&str> = j.split(|c: char| !c.is_ascii_alphanumeric()).filter(|k| !k.is_empty()).collect();
    let (_, nama, lazim) = UTAMA.iter().find(|u| Some(&u.0) == kata.first())?;
    let ada = |n: &[&str]| kata.iter().any(|k| n.contains(k));
    let satuan = if j.contains('%') || ada(&["PCT", "PERCENT", "PERSEN"]) {
        "%"
    } else if ada(&["PPM"]) {
        "ppm"
    } else if ada(&["PPB"]) {
        "ppb"
    } else if ada(&["GPT", "GT"]) || j.contains("G/T") {
        "g/t"
    } else {
        lazim
    };
    Some((nama.to_string(), satuan.to_string()))
}

/// `UELS`: kolom assay dataset aktif yang bisa dipilih (selain Au)
pub fn pilihan(p: &Project, on: &dyn Fn(usize) -> bool) -> Vec<String> {
    let mut o: Vec<String> = Vec::new();
    for (i, d) in p.dataset.iter().enumerate() {
        if !on(i) {
            continue;
        }
        for c in &d.acols {
            if !o.contains(c) && !RE_AU.is_match(c) && !RE_BUKAN.is_match(c) {
                o.push(c.clone());
            }
        }
    }
    o
}

/// `parseFloat(String(v).replace(',', '.'))`
pub fn nilai_iv(v: Option<&serde_json::Value>) -> f64 {
    let s = match v {
        None => return f64::NAN,
        Some(serde_json::Value::String(s)) => s.clone(),
        Some(serde_json::Value::Number(n)) => n.to_string(),
        Some(_) => return f64::NAN,
    };
    crate::komposit::parse_float(&s.replacen(',', ".", 1)).filter(|x| x.is_finite()).unwrap_or(f64::NAN)
}

/// nilai unsur interval assay yang memuat kedalaman d (`ivPass` cabang `a:<kolom>`)
pub fn nilai_pada(iv: &[Iv], d: f64, el: &str) -> f64 {
    iv.iter().find(|q| q.f <= d && d < q.t).map(|q| nilai_iv(q.v.get(el))).unwrap_or(f64::NAN)
}

/// `UEV` untuk semua segmen satu lubang: nilai interval assay yang memuat titik tengah segmen
pub fn nilai_segmen(h: &Lubang, iv: Option<&Vec<Iv>>, el: &str) -> Vec<f64> {
    let cum = crate::ekspor::cum_p(&h.p);
    let iv: &[Iv] = iv.map(|v| v.as_slice()).unwrap_or(&[]);
    (0..cum.len().saturating_sub(1))
        .map(|k| {
            let md = (cum[k] + cum[k + 1]) / 2.0;
            iv.iter().find(|q| q.f <= md && md < q.t).map(|q| nilai_iv(q.v.get(el))).unwrap_or(f64::NAN)
        })
        .collect()
}

/// nilai unsur per segmen untuk semua lubang dataset aktif (kunci Hole_ID), `None` bila unsur = Au
pub fn peta(p: &Project, on: &dyn Fn(usize) -> bool, el: &str) -> Option<HashMap<String, Vec<f64>>> {
    if el == "Au" {
        return None;
    }
    let ia: HashMap<&str, &Vec<Iv>> = crate::ekspor::interval_aktif(p, on, |d| &d.ael).into_iter().collect();
    let mut o = HashMap::new();
    for (i, d) in p.dataset.iter().enumerate() {
        if !on(i) {
            continue;
        }
        for h in &d.lubang {
            o.entry(h.id.clone()).or_insert_with(|| nilai_segmen(h, ia.get(h.id.as_str()).copied(), el));
        }
    }
    Some(o)
}

/// `UCL`: (lo, hi, cut) skala warna
pub fn skala(el: &str, cls: &[f64; 4]) -> (f64, f64, f64) {
    if el == "Au" {
        return (0.1, 3.0, 0.5);
    }
    let lo = cls[0] / 4.0;
    let lo = if lo == 0.0 || lo.is_nan() { 1e-6 } else { lo };
    let hi = if cls[3] == 0.0 || cls[3].is_nan() { 1.0 } else { cls[3] };
    (lo, hi, cls[1])
}

/// `UEdef`: kelas bawaan dari kuantil 50/75/90/97,5 % nilai positif
pub fn kelas_bawaan(p: &Project, on: &dyn Fn(usize) -> bool, el: &str) -> String {
    if el == "Au" {
        return "0.4; 0.5; 1; 3".into();
    }
    let mut v: Vec<f64> = Vec::new();
    for (_, iv) in crate::ekspor::interval_aktif(p, on, |d| &d.ael) {
        for q in iv {
            let x = nilai_iv(q.v.get(el));
            if x.is_finite() && x > 0.0 {
                v.push(x);
            }
        }
    }
    kelas_dari(v)
}

pub fn kelas_dari(mut v: Vec<f64>) -> String {
    if v.len() < 4 {
        return "1; 2; 5; 10".into();
    }
    v.sort_by(|a, b| a.total_cmp(b));
    let q = |p: f64| v[((p * (v.len() - 1) as f64).floor() as usize).min(v.len() - 1)];
    let r = |x: f64| crate::geokimia::to_precision(x, 2).parse::<f64>().unwrap_or(x);
    let mut c = [q(0.5), q(0.75), q(0.9), q(0.975)].map(r);
    for i in 1..4 {
        if c[i] <= c[i - 1] {
            c[i] = r(c[i - 1] * 1.5);
        }
    }
    c.iter().map(|x| crate::bor::js_angka(*x)).collect::<Vec<_>>().join("; ")
}

/// `UFMT`: maksimal 3 angka penting, format id-ID
pub fn fmt(v: f64) -> String {
    let s = crate::geokimia::to_precision(v, 3).parse::<f64>().unwrap_or(v);
    crate::analisis::ogf(s, 6)
}

#[cfg(test)]
mod uji {
    use super::*;
    use serde_json::json;

    fn iv(f: f64, t: f64, v: serde_json::Value) -> Iv {
        Iv { f, t, v: v.as_object().unwrap().clone() }
    }

    #[test]
    fn filter_kadar_unsur_selain_au_di_ekspor() {
        // lubang tegak 0–10 m; Au segmen tinggi semua, Cu hanya tinggi di 3–6 m
        let h = Lubang { id: "X1".into(), src: "EKS".into(), p: vec![[0.0, 0.0, 0.0], [0.0, 0.0, -10.0]], au: vec![5.0], kp: None, collar_rl: 100.0, cx: vec![] };
        let a = vec![iv(0.0, 3.0, json!({"Cu": "12"})), iv(3.0, 6.0, json!({"Cu": 250})), iv(6.0, 10.0, json!({"Cu": "<5"}))];
        let mut fl = crate::saring::FilterBor { kadar: true, g0: "100".into(), ..Default::default() };
        let lolos = |fl: &crate::saring::FilterBor, f, t| crate::ekspor::iv_lolos(fl, None, None, Some(&a), &h, f, t);
        // Au (bawaan): 5 g/t ≥ 100 tidak lolos di mana pun
        assert!(!lolos(&fl, 3.0, 6.0));
        fl.el = "Cu".into();
        assert_eq!(fl.el_kadar(), Some("Cu"));
        assert!(!lolos(&fl, 0.0, 3.0));
        assert!(lolos(&fl, 3.0, 6.0));
        assert!(!lolos(&fl, 6.0, 10.0), "nilai bukan angka tidak lolos");
        assert_eq!(nilai_pada(&a, 4.5, "Cu"), 250.0);
    }

    #[test]
    fn nilai_segmen_titik_tengah_seperti_uev() {
        // lubang tegak 0–10 m, segmen 0–2, 2–5, 5–10
        let h = Lubang { id: "X1".into(), src: "EKS".into(), p: vec![[0.0, 0.0, 0.0], [0.0, 0.0, -2.0], [0.0, 0.0, -5.0], [0.0, 0.0, -10.0]], au: vec![0.1, 0.2, 0.3], kp: None, collar_rl: 100.0, cx: vec![] };
        let a = vec![iv(0.0, 3.0, json!({"Cu": "1,5"})), iv(3.0, 6.0, json!({"Cu": 250})), iv(6.0, 10.0, json!({"Cu": "<5"}))];
        let v = nilai_segmen(&h, Some(&a), "Cu");
        assert_eq!(v[0], 1.5);
        assert_eq!(v[1], 250.0);
        assert!(v[2].is_nan());
        assert!(nilai_segmen(&h, None, "Cu").iter().all(|x| x.is_nan()));
    }

    #[test]
    fn kelas_dan_skala_seperti_html() {
        assert_eq!(kelas_dari(vec![1.0, 2.0, 3.0]), "1; 2; 5; 10");
        let v: Vec<f64> = (1..=100).map(|i| i as f64).collect();
        // Q(.5)=v[49]=50, Q(.75)=v[74]=75, Q(.9)=v[89]=90, Q(.975)=v[96]=97 → 2 angka penting
        assert_eq!(kelas_dari(v), "50; 75; 90; 97");
        assert_eq!(kelas_dari(vec![5.0; 10]), "5; 7.5; 11; 17");
        assert_eq!(skala("Au", &[1.0, 2.0, 3.0, 4.0]), (0.1, 3.0, 0.5));
        let u = |j| utama_dari_judul(j).map(|(n, s)| format!("{n} {s}"));
        assert_eq!(u("Ni").as_deref(), Some("Ni %"));
        assert_eq!(u("NI_PCT").as_deref(), Some("Ni %"));
        assert_eq!(u("Co ppm").as_deref(), Some("Co ppm"));
        assert_eq!(u("Ag_gpt").as_deref(), Some("Ag g/t"));
        assert_eq!(u("Cu (%)").as_deref(), Some("Cu %"));
        // emas dan judul tanpa nama unsur tetap Au (g/t); kata yang hanya berawalan lambang unsur bukan unsur
        assert_eq!((u("Au"), u("gold"), u("Au_ppm"), u("GRADE"), u("Code"), u("Alteration")), (None, None, None, None, None, None));
        assert_eq!(skala("Cu", &[40.0, 75.0, 90.0, 400.0]), (10.0, 400.0, 75.0));
    }
}
