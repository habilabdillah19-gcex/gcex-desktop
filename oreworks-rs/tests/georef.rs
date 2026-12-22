//! Georeferensi gambar geofisika = HTML (`__geo.fit`), olah gambar, penampang tegak.
use oreworks::georef::*;
use serde_json::Value as J;

#[test]
fn fit_seperti_html() {
    let r: J = serde_json::from_str(&std::fs::read_to_string("tests/georef_acuan.json").unwrap()).unwrap();
    for (k, h) in r["kasus"].as_array().unwrap().iter().zip(r["fit"].as_array().unwrap()) {
        let p: Vec<(f64, f64, f64, f64)> = k.as_array().unwrap().iter().map(|q| (q["c"].as_f64().unwrap(), q["r"].as_f64().unwrap(), q["X"].as_f64().unwrap(), q["Y"].as_f64().unwrap())).collect();
        match fit(&p).unwrap() {
            Err(e) => assert_eq!(h["err"].as_str().unwrap(), e),
            Ok(f) => {
                for (a, b) in f.aff.iter().zip(h["aff"].as_array().unwrap()) {
                    let b = b.as_f64().unwrap();
                    assert!((a - b).abs() <= 1e-9 * b.abs().max(1.0), "aff {a} {b}");
                }
                for (a, b) in f.res.iter().zip(h["res"].as_array().unwrap()) {
                    assert!((a - b.as_f64().unwrap()).abs() < 1e-6);
                }
                assert!((f.rms - h["rms"].as_f64().unwrap()).abs() < 1e-6);
                assert_eq!(f.n as u64, h["n"].as_u64().unwrap());
            }
        }
    }
    assert!(fit(&[(1.0, 1.0, 0.0, 0.0)]).is_none());
}

#[test]
fn num_dan_world_file() {
    assert_eq!(num(" 500 100,5 "), 500100.5);
    // seperti HTML: koma terakhir dianggap desimal
    assert_eq!(num("9,100,000"), 9100.0);
    assert_eq!(num("9100000,25"), 9100000.25);
    assert!(num("").is_nan());
    assert_eq!(world_file(&[1.0, 0.0, 0.0, -1.0, 10.5, 20.0]), "1.0000000000\r\n0.0000000000\r\n0.0000000000\r\n-1.0000000000\r\n10.5000000000\r\n20.0000000000\r\n");
    assert_eq!(ext_world("JPG"), "jgw");
    assert_eq!(ext_world("png"), "pgw");
    assert_eq!(ext_world("webp"), "wld");
}

#[test]
fn olah_potong_putih_dan_afin() {
    let mut im = image::RgbaImage::from_pixel(100, 50, image::Rgba([255, 255, 255, 255]));
    im.put_pixel(30, 20, image::Rgba([10, 20, 30, 255]));
    let aff = [2.0, 0.0, 0.0, -2.0, 1000.0, 5000.0];
    let (o, a) = olah(&im, Some([20.0, 10.0, 60.0, 40.0]), Some(242), &aff, 4096);
    assert_eq!(o.dimensions(), (40, 30));
    assert_eq!(o.get_pixel(10, 10)[3], 255);
    assert_eq!(o.get_pixel(0, 0)[3], 0);
    // piksel (0,0) hasil = piksel (20,10) asal
    assert_eq!(a, [2.0, 0.0, 0.0, -2.0, 1040.0, 4980.0]);
    // perkecil: 4096 → 20 px
    let (o2, a2) = olah(&im, None, None, &aff, 20);
    assert_eq!(o2.dimensions(), (20, 10));
    assert_eq!(a2[0], 10.0);
    assert_eq!(a2[4], 1000.0 + 2.0 * 2.0);
}

#[test]
fn penampang_tegak() {
    let v = GeoV { nm: "IP".into(), src: "data:image/png;base64,".into(), w: 101, h: 51, aff: [1.0, 0.0, 0.0, -1.0, 0.5, 100.5], line: [1000.0, 2000.0, 1000.0, 2100.0], op: 0.85, on: true };
    let s = v.sudut();
    assert_eq!(s[0], [1000.0, 2000.0, 101.0]);
    assert_eq!(s[2], [1000.0, 2101.0, 50.0]);
    let j = v.json();
    assert_eq!(j.to_string(), r#"{"nm":"IP","src":"data:image/png;base64,","w":101,"h":51,"aff":[1,0,0,-1,0.5,100.5],"line":[1000,2000,1000,2100],"op":0.85,"on":true}"#);
    let b = GeoV::dari(&j).unwrap();
    assert_eq!(b.line, v.line);
    assert_eq!(garis_info(&v.line), "panjang 100.0 m · azimut 0.0°");
}
