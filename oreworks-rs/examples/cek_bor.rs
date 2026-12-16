//! Cetak hasil `ds_build` sebagai JSON (untuk uji paritas dengan versi HTML).
//! Pemakaian: cek_bor <mode> <kind> <jenis=berkas>... (jenis: collar|survey|assay|geo|auto)
use oreworks::bor::{ds_build, Berkas};
use std::collections::HashMap;

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let files: Vec<Berkas> = a[2..]
        .iter()
        .map(|s| {
            let (k, p) = s.split_once('=').unwrap();
            Berkas {
                name: std::path::Path::new(p).file_name().unwrap().to_string_lossy().into(),
                txt: std::fs::read_to_string(p).unwrap(),
                kind: if k == "auto" { String::new() } else { k.into() },
                au: None,
                tb: None,
            }
        })
        .collect();
    let (d, o) = ds_build(&files, "uji", &a[0], &a[1], None, &HashMap::new());
    println!("{}", serde_json::json!({"d": d, "o": o}));
}
