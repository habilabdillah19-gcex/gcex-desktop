//! Paritas titik struktur dengan versi HTML (`stpCsv`, `stpAdd`, ekspor / template CSV, `stpFmt`, `stpCol`).
//! Acuan `tests/acuan_stp.json` dibuat dari HTML (skrip Playwright) dengan CSV sintetis `acuan_stp_{a,b}.csv`.
use oreworks::struktur::{self, Stp};
use serde_json::Value as J;

fn acuan() -> J {
    serde_json::from_str(include_str!("acuan_stp.json")).unwrap()
}

fn sama(a: &[Stp], b: &J) {
    let b = struktur::daftar_dari(b);
    assert_eq!(a.len(), b.len());
    for (x, y) in a.iter().zip(&b) {
        assert_eq!(x, y, "titik {}", x.nm);
    }
}

fn hasil(r: &struktur::HasilCsv, j: &J) {
    assert_eq!(r.ok as u64, j["ok"].as_u64().unwrap());
    assert_eq!(r.topo as u64, j["topo"].as_u64().unwrap());
    assert_eq!(r.skip.iter().map(|&x| x as u64).collect::<Vec<_>>(), j["skip"].as_array().unwrap().iter().map(|x| x.as_u64().unwrap()).collect::<Vec<_>>());
}

#[test]
fn impor_ekspor_seperti_html() {
    let a = acuan();
    let tanpa_topo = |_: f64, _: f64| f64::NAN;
    let (mut l, mut id) = (Vec::new(), 1u64);
    let r = struktur::baca_csv(include_str!("acuan_stp_a.csv"), false, "auto", &tanpa_topo, &mut l, &mut id).unwrap();
    hasil(&r, &a["ra"]);
    sama(&l, &a["stpA"]);
    let r = struktur::baca_csv(include_str!("acuan_stp_b.csv"), false, "vein", &tanpa_topo, &mut l, &mut id).unwrap();
    hasil(&r, &a["rb"]);
    sama(&l, &a["stpB"]);
    let fmt: Vec<String> = l.iter().map(Stp::fmt).collect();
    let col: Vec<String> = l.iter().map(Stp::warna).collect();
    assert_eq!(serde_json::to_value(&fmt).unwrap(), a["fmt"]);
    assert_eq!(serde_json::to_value(&col).unwrap(), a["col"]);
    let e = struktur::ekspor_csv(&l);
    assert_eq!(e.strip_prefix('\u{feff}').unwrap(), a["ekspor"].as_str().unwrap());
    let o: Vec<f64> = a["O"].as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect();
    assert_eq!(struktur::template_csv([o[0], o[1], o[2]]).strip_prefix('\u{feff}').unwrap(), a["tpl"].as_str().unwrap());
    let r = struktur::baca_csv(include_str!("acuan_stp_b.csv"), true, "auto", &tanpa_topo, &mut l, &mut id).unwrap();
    hasil(&r, &a["rr"]);
    sama(&l, &a["stpR"]);
    let mut l2 = Vec::new();
    assert_eq!(struktur::baca_csv("a,b\n1,2", false, "auto", &tanpa_topo, &mut l2, &mut id).unwrap_err(), a["err"].as_str().unwrap());
    assert_eq!(struktur::baca_csv("x\n", false, "auto", &tanpa_topo, &mut l2, &mut id).unwrap_err(), a["err2"].as_str().unwrap());
}

#[test]
fn json_bolak_balik() {
    let a = acuan();
    let l = struktur::daftar_dari(&a["stpB"]);
    let j = struktur::daftar_json(&l);
    assert_eq!(struktur::daftar_dari(&j), l);
    assert_eq!(struktur::id_berikut(&l), 9);
}

#[test]
fn topografi_untuk_rl_kosong() {
    let (mut l, mut id) = (Vec::new(), 1u64);
    let r = struktur::baca_csv("E,N,Dip,DD\n10,20,30,40\n", false, "auto", &|e, n| e + n + 0.123, &mut l, &mut id).unwrap();
    assert_eq!((r.ok, r.topo), (1, 1));
    assert_eq!(l[0].z, 30.12);
    assert_eq!(l[0].nm, "S-001");
}
