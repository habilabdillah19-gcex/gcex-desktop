//! Cetak hasil channel / trench → Pemetaan (`dsChToFm` + `fmChDs`) sebagai JSON, untuk uji paritas
//! dengan versi HTML. Pemakaian: cek_kanal <c,s,a,g> [<c,s,a,g> ...] (impor berurutan ke project baru)
use oreworks::bor::{ds_build, rapikan, Berkas, FmKonteks, KpKonteks};
use oreworks::kanal::{fm_ch_ds, gabung_kanal};
use std::collections::{HashMap, HashSet};

fn main() {
    let mut pm = serde_json::Value::Null;
    let (mut o, mut r) = (None, None);
    for g in std::env::args().skip(1) {
        let files: Vec<Berkas> = ["collar", "survey", "assay", "geo"]
            .iter()
            .zip(g.split(','))
            .map(|(k, p)| Berkas { name: std::path::Path::new(p).file_name().unwrap().to_string_lossy().into(), txt: std::fs::read_to_string(p).unwrap(), kind: k.to_string(), au: None, tb: None })
            .collect();
        let (d, o2) = ds_build(&files, "uji", "upsert", "auto", o, &HashMap::new());
        o = Some(o2);
        let mut kp = KpKonteks { list: vec![], atur: vec![], n: 1, pil: None };
        let els = match pm["els"].as_array() {
            Some(e) => e.iter().map(|x| x.as_str().unwrap().to_string()).collect(),
            None => ["Au_ppm", "Ag_ppm", "Cu_ppm", "Pb_ppm", "Zn_ppm"].map(String::from).to_vec(),
        };
        let ada: HashSet<String> = pm["F"].as_array().into_iter().flatten().filter(|f| f["k"] == "ch").map(|f| f["nm"].as_str().unwrap().to_string()).collect();
        let rr = rapikan(d, &mut kp, &FmKonteks { els, ada, o: o2 });
        let ch = rr.kanal.as_ref().expect("tidak ada channel");
        gabung_kanal(&mut pm, &ch.fitur, &ch.els);
        r = Some(rr);
    }
    let (r, o) = (r.unwrap(), o.unwrap());
    let ds = fm_ch_ds(&pm, o);
    let holes: Vec<&serde_json::Value> = r.simpan["holes"].as_array().unwrap().iter().map(|h| &h["id"]).collect();
    println!("{}", serde_json::json!({"msg": r.pesan, "F": pm["F"], "els": pm["els"], "id": pm["id"], "ds": ds, "holes": holes, "o": o}));
}
