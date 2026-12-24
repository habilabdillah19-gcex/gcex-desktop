//! Layout peta: pengaturan (`ui.fl`) tersimpan ke .owproj dan terbaca lagi utuh; ekspor PNG / PDF sah.

use oreworks::format::baca_owproj;
use oreworks::layout_peta::{self as ly, Opsi};
use oreworks::model::Project;
use oreworks::simpan::{simpan_owproj, Tambal};
use std::path::Path;

#[test]
fn pengaturan_layout_simpan_buka() {
    let asal = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/acuan_raw_sql.owproj");
    let dir = std::env::temp_dir().join(format!("ow_ly_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let tuj = dir.join("ly.owproj");
    let mut o = Opsi::default();
    o.v.insert("flt".into(), "Peta Uji".into());
    o.v.insert("flpap".into(), "A3P".into());
    o.k.insert("bor".into(), true);
    o.det.push([100.0, 150.0, 200.0, 240.0]);
    o.pos.insert("det0".into(), [0.4, 0.3]);
    simpan_owproj(&asal, &tuj, &[Tambal::UiKunci { k: "fl", nilai: o.json() }]).unwrap();
    let p = Project::dari_mentah(baca_owproj(&tuj).unwrap()).unwrap();
    let fl = p.lap.ui.fl.as_ref().expect("ui.fl terbaca");
    let b = Opsi::dari(fl);
    assert_eq!(b.json(), o.json());
    assert_eq!(b.kertas(), "A3P");
    // kunci ui lain tetap ada
    let p0 = Project::dari_mentah(baca_owproj(&asal).unwrap()).unwrap();
    assert_eq!(p.lap.ui.lapis.len(), p0.lap.ui.lapis.len());
    // lembar dari data kosong tetap bisa diekspor (PNG & PDF A3 potret)
    let l = ly::render(&b, &ly::Data::default(), None, None);
    assert_eq!((l.w, l.h), (1754, 2480));
    let png = oreworks::kanvas::png(&l.rgba, l.w, l.h).unwrap();
    assert_eq!(&png[1..4], b"PNG");
    let (_, _, mw, mh) = ly::kertas("A3P");
    let pdf = oreworks::kanvas::pdf_jpeg(&oreworks::kanvas::jpeg(&l.rgba, l.w, l.h, 92).unwrap(), l.w, l.h, mw, mh);
    assert!(pdf.starts_with(b"%PDF-1.4") && pdf.ends_with(b"%%EOF\n"));
    let _ = std::fs::remove_dir_all(&dir);
}
