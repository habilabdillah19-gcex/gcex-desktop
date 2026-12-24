//! Project sintetis bersama (fiktif) untuk uji ekspor & komposit: 5 lubang (GC, eksplorasi, trench), assay + geologi.
#![allow(dead_code)]
use oreworks::bor::{ds_build, rapikan, Berkas, FmKonteks, KpKonteks};
use oreworks::simpan::{buat_owproj, simpan_owproj, Tambal};
use std::collections::HashMap;

pub const COLLAR: &str = "Hole_ID,East,North,RL,Depth,Dip,Azimuth,Hole_Purpose\n\
GC_01,400010.5,8000020.25,220.4,30,-90,0,Grade Control\n\
GC_02,400030,8000020,221,24,-60,90,Grade Control\n\
EX_01,400100,8000100,230,80.5,-60,45,Exploration\n\
EX_02,400150,8000080,228,60,-75,300,Exploration\n\
TR_01,400200,8000200,240,15,-5,90,Trench\n";
pub const SURVEY: &str = "Hole_ID,Depth,Dip,Azimuth\nEX_01,0,-60,45\nEX_01,40.5,-58.5,47\nEX_01,80,-57,50\nTR_01,0,-3,90\nTR_01,10,-4,92\n";
pub const ASSAY: &str = "Hole_ID,From,To,Au_ppm,Cu_pct,Sample_ID\n\
GC_01,0,2,0.35,0.1,S1\nGC_01,2,4,<0.01,0.2,S2\nGC_01,4,6.5,1.25,0.05,\"S,3\"\nGC_01,8,10,3.4,0.3,S4\n\
GC_02,0,3,0.8,0.1,S5\nGC_02,3,6,6.2,0.4,S6\nGC_02,6,9,0.02,0.1,S7\n\
EX_01,0,1.5,0.2,0.4,P1\nEX_01,1.5,3,0.7,0.5,P2\nEX_01,30,42,2.2,0.1,P3\nEX_01,50,70,0.9,0.1,P4\n\
EX_02,10,20,1.1,0.2,Q1\nEX_02,20,30,4.5,0.3,Q2\n\
TR_01,0,5,0.9,0.1,T1\nTR_01,5,10,0.15,0.1,T2\n";
pub const GEO: &str = "Hole_ID,From,To,Lith,Ox\nGC_01,0,3,SAP,OX\nGC_01,3,10,\"Q\"\"V\",\nEX_01,0,10,AND,FR\nEX_01,10,40,TUF,FR\nEX_02,0,60,AND;TUF,\nTR_01,0,15,SAP,OX\n";

fn b(name: &str, txt: &str, kind: &str) -> Berkas {
    Berkas { name: name.into(), txt: txt.into(), kind: kind.into(), au: None, tb: None }
}

pub fn project(dir: &std::path::Path) -> std::path::PathBuf {
    let f = [b("c.csv", COLLAR, "collar"), b("s.csv", SURVEY, "survey"), b("a.csv", ASSAY, "assay"), b("g.csv", GEO, "geo")];
    let (d, o) = ds_build(&f, "uji", "upsert", "auto", None, &HashMap::new());
    let mut kp = KpKonteks {
        list: vec![("gc".into(), "GC".into(), "GC".into(), false), ("eks".into(), "Eksplorasi".into(), "EKS".into(), false)],
        atur: vec![],
        n: 1,
        pil: None,
    };
    let fm = FmKonteks { els: ["Au_ppm", "Ag_ppm", "Cu_ppm", "Pb_ppm", "Zn_ppm"].map(String::from).to_vec(), ada: Default::default(), o };
    let r = rapikan(d, &mut kp, &fm);
    let berkas = dir.join("ekspor.owproj");
    std::fs::remove_file(&berkas).ok();
    buat_owproj(&berkas, "ekspor", [0.0; 3], "2026-12-15T00:00:00.000Z", "Ore Works (uji)").unwrap();
    let oj = serde_json::json!(o.map(|x| x as i64));
    let t = [Tambal::Ganti { bagian: "origin", nilai: oj.clone() }, Tambal::Info { k: "origin", v: oj.to_string() }, Tambal::Tambah { bagian: "dataset", nilai: r.simpan.clone() }];
    simpan_owproj(&berkas, &berkas, &t).unwrap();
    berkas
}

