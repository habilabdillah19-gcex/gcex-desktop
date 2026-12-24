//! Poligon filter (`F2.poly`): pembaca DXF / CSV / STR dan ekspor DXF + CSV dibandingkan dengan Ore Works HTML 0.40.2
//! (`f2pf` lalu `f2Save()`, tombol `f2px`). Berkas sintetis; `OW_UJI_TULIS=<dir>` menulisnya untuk skrip acuan HTML.
use oreworks::poligon::{baca_berkas, ekspor, in_poly, luas, FilterPos};

include!("acuan_poligon.in");

const DXF: &str = "0\r\nSECTION\r\n2\r\nENTITIES\r\n0\r\nLWPOLYLINE\r\n8\r\nBlok A\r\n90\r\n4\r\n70\r\n1\r\n10\r\n100.5\r\n20\r\n200\r\n10\r\n150\r\n20\r\n200\r\n10\r\n150\r\n20\r\n260.25\r\n10\r\n100.5\r\n20\r\n260.25\r\n\
0\r\nPOLYLINE\r\n8\r\nB-2\r\n66\r\n1\r\n70\r\n1\r\n0\r\nVERTEX\r\n8\r\nB-2\r\n10\r\n300\r\n20\r\n300\r\n30\r\n5\r\n0\r\nVERTEX\r\n8\r\nB-2\r\n10\r\n340\r\n20\r\n310\r\n0\r\nVERTEX\r\n8\r\nB-2\r\n10\r\n320\r\n20\r\n350\r\n0\r\nVERTEX\r\n8\r\nB-2\r\n10\r\n300\r\n20\r\n300\r\n0\r\nSEQEND\r\n\
0\r\nLWPOLYLINE\r\n8\r\n\r\n10\r\n0\r\n20\r\n0\r\n10\r\n1\r\n20\r\n1\r\n0\r\nENDSEC\r\n0\r\nEOF\r\n";
const CSV: &str = "Poligon;Easting;Northing\nP1;500,5;600\nP1;520;600\nP1;520;640,25\nP2;10;10\nP2;x;20\nP2;20;10\nP2;15;18\nP3;1;1\n";
const CSV2: &str = "X,Y\n0,0\n10,0\n10,10\n0,10\n0,0\n";
const STR: &str = "lokasi,15-Dec-26,,\n0, 0.000, 0.000, 0.000,\n1, 9100.0, 500.0, 0.0,\n1, 9100.0, 560.0, 0.0,\n1, 9150.0, 530.0, 0.0,\n0, 0.000, 0.000, 0.000,\n2, 9300, 700, 1\n2, 9310, 720, 1\n2, 9290, 715, 1\n0, 0.000, 0.000, 0.000,\n0, 0.000, 0.000, 0.000, END\n";

fn berkas() -> [(&'static str, &'static str); 4] {
    [("area.dxf", DXF), ("titik.csv", CSV), ("kotak.txt", CSV2), ("lokasi.str", STR)]
}

#[test]
fn poligon_sama_dengan_html() {
    if let Ok(d) = std::env::var("OW_UJI_TULIS") {
        for (n, t) in berkas() {
            std::fs::write(std::path::Path::new(&d).join(n), t).unwrap();
        }
    }
    let mut f = FilterPos::default();
    let mut n = 0;
    for (nm, t) in berkas() {
        for (p, pts) in baca_berkas(nm, t) {
            n += f.tambah(p, pts, &|_| 0.0) as usize;
        }
    }
    assert_eq!(n, ACUAN_N);
    let rs: Vec<(u64, String, String, Vec<[f64; 2]>)> = f.poly.iter().map(|p| (p.id, p.nm.clone(), p.col.clone(), p.pts.clone())).collect();
    let html: Vec<(u64, String, String, Vec<[f64; 2]>)> = ACUAN_POLI.iter().map(|(i, n, c, p)| (*i, n.to_string(), c.to_string(), p.to_vec())).collect();
    assert_eq!(rs, html);
    // ekspor: z disamakan dengan HTML (polyZ tanpa topografi bergantung kamera)
    for (p, z) in f.poly.iter_mut().zip(ACUAN_Z) {
        p.z = Some(*z);
    }
    let (dxf, csv) = ekspor(&f.poly).unwrap();
    assert_eq!(dxf, ACUAN_DXF);
    assert_eq!(csv, ACUAN_CSV);
}

#[test]
fn uji_titik_dan_luas() {
    let k = [[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]];
    assert!(in_poly(&k, 5.0, 5.0));
    assert!(!in_poly(&k, 15.0, 5.0));
    assert_eq!(luas(&k), 100.0);
    // simpan → pulih
    let mut f = FilterPos { gc: "Lith".into(), codes: Some(vec!["SAP".into(), "".into()]), pit: true, pon: false, ..Default::default() };
    f.tambah("A".into(), k.to_vec(), &|_| 12.5);
    assert_eq!(FilterPos::dari(&f.json()), f);
}
