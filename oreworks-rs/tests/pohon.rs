//! Folder Project Tree: bagian `pohon` (HTML `st.pohon`) dibuat bila belum ada, tersimpan dan terbaca lagi utuh.

use oreworks::format::baca_owproj;
use oreworks::model::Project;
use oreworks::pohon::Pohon;
use oreworks::simpan::{simpan_owproj, Tambal};
use std::path::Path;

#[test]
fn folder_pohon_simpan_buka() {
    let asal = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/acuan_raw_sql.owproj");
    let p0 = Project::dari_mentah(baca_owproj(&asal).unwrap()).unwrap();
    assert!(p0.lap.pohon.is_none(), "acuan tanpa folder");
    let dir = std::env::temp_dir().join(format!("ow_pf_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let tuj = dir.join("pf.owproj");
    let mut pf = Pohon::dari(None);
    let a = pf.baru("sf", "Desain pit", None);
    let b = pf.baru("sf", "Tahap 2", Some(&a));
    pf.pindah_objek("sf:p1.str", Some(&b));
    simpan_owproj(&asal, &tuj, &[Tambal::Ganti { bagian: "pohon", nilai: pf.json().unwrap() }]).unwrap();
    let p = Project::dari_mentah(baca_owproj(&tuj).unwrap()).unwrap();
    let q = Pohon::dari(p.lap.pohon.as_ref());
    assert_eq!((q.f, q.m, q.n), (pf.f.clone(), pf.m.clone(), pf.n));
    // bagian lain tidak tersentuh
    assert_eq!(p.permukaan.len(), p0.permukaan.len());
    let _ = std::fs::remove_dir_all(&dir);
}
