//! Format project lama `.gcv.json`: buka (→ .owproj) dan simpan (← .owproj), dibandingkan dengan berkas
//! yang disimpan Ore Works HTML dari project sintetis yang sama (`acuan_raw_sql.owproj` → `acuan_proj.gcv.json`).
use oreworks::format::{baca_owproj, V};
use oreworks::gcv::{adalah_gcv, gcv_dari_owproj, nama_berkas, owproj_dari_gcv, rapikan_state};
use oreworks::model::Project;
use serde_json::{json, Value as J};
use std::path::{Path, PathBuf};

fn acuan(n: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests").join(n)
}

fn tmp(n: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("ow_gcv_{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    d.join(n)
}

fn norm(j: &J) -> J {
    V::dari_json(j).ke_json()
}

#[test]
fn kenali_berkas() {
    assert!(adalah_gcv(&acuan("acuan_proj.gcv.json")));
    assert!(!adalah_gcv(&acuan("acuan_raw_sql.owproj")));
    assert_eq!(nama_berkas("Pit A/1", (2026, 3, 4, 5, 6)), "Project_Pit_A_1_20260304_0506.gcv.json");
}

#[test]
fn buka_gcv_dari_html() {
    let f = tmp("buka.owproj");
    owproj_dari_gcv(&std::fs::read_to_string(acuan("acuan_proj.gcv.json")).unwrap(), &f, "uji").unwrap();
    let a = baca_owproj(&f).unwrap();
    let b = baca_owproj(&acuan("acuan_raw_sql.owproj")).unwrap();
    // semua bagian project HTML (selain waktu `dibuat`) sama dengan .owproj sumbernya
    for (k, v) in &b.bagian {
        if k == "dibuat" {
            continue;
        }
        assert_eq!(a.bagian.get(k).map(|x| norm(&x.ke_json())), Some(norm(&v.ke_json())), "bagian {k}");
    }
    let p = Project::buka(&f).unwrap();
    let q = Project::buka(&acuan("acuan_raw_sql.owproj")).unwrap();
    assert_eq!(p.origin, q.origin);
    assert_eq!(p.dataset.len(), 1);
    assert!(p.dataset[0].ada_raw);
    let ids = |p: &Project| p.dataset[0].lubang.iter().map(|h| (h.id.clone(), h.p.len())).collect::<Vec<_>>();
    assert_eq!(ids(&p), ids(&q));
    std::fs::remove_file(&f).ok();
}

#[test]
fn simpan_gcv_seperti_html() {
    let st = gcv_dari_owproj(&acuan("acuan_raw_sql.owproj")).unwrap();
    let h: J = serde_json::from_str(&std::fs::read_to_string(acuan("acuan_proj.gcv.json")).unwrap()).unwrap();
    let kr: Vec<&String> = st.as_object().unwrap().keys().collect();
    let kh: Vec<&String> = h.as_object().unwrap().keys().collect();
    assert_eq!(kr, kh, "urutan kunci state");
    for (k, v) in h.as_object().unwrap() {
        if k == "dibuat" {
            continue;
        }
        assert_eq!(norm(&st[k]), norm(v), "kunci {k}");
        // urutan kunci (mis. urutan Hole_ID di geo / ael / hi) harus sama persis
        assert_eq!(serde_json::to_string(&st[k]).unwrap(), serde_json::to_string(v).unwrap(), "urutan kunci {k}");
    }
    // bolak-balik
    let f = tmp("balik.owproj");
    owproj_dari_gcv(&serde_json::to_string(&st).unwrap(), &f, "uji").unwrap();
    assert_eq!(norm(&gcv_dari_owproj(&f).unwrap()), norm(&st));
    std::fs::remove_file(&f).ok();
}

#[test]
fn rapikan_state_seperti_prj_open() {
    let mut st = json!({"app": "GC-Ex viewer 3D", "dataset": [
        {"nm": "ch", "fm": true, "holes": [{"id": "C1", "src": "GC"}], "ael": {"C1": [{"f": 0, "t": 1}]}, "geo": {}},
        {"nm": "b", "holes": [{"id": "B1", "src": "GC"}], "ael": {"B1": [{"f": 0, "t": 1, "v": {"Au": 1}}]}, "geo": {"B1": [{"f": 0, "t": 2, "v": null}]}}
    ]});
    rapikan_state(&mut st).unwrap();
    assert_eq!(st["dataset"][0]["holes"][0]["src"], "CH");
    assert_eq!(st["dataset"][0]["ael"]["C1"][0]["v"], json!({}));
    assert_eq!(st["dataset"][1]["holes"][0]["src"], "GC");
    assert_eq!(st["dataset"][1]["ael"]["B1"][0]["v"], json!({"Au": 1}));
    assert_eq!(st["dataset"][1]["geo"]["B1"][0]["v"], json!({}));
    assert_eq!(rapikan_state(&mut json!({"app": "lain"})).unwrap_err().to_string(), "bukan file project viewer 3D GC-Ex");
    assert!(rapikan_state(&mut json!({"app": "GC-Ex viewer 3D", "bawaan": {"x": 1}})).is_err());
}
