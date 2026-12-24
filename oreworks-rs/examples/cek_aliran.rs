//! Cetak hasil `topo_stream` sebagai JSON (uji paritas dengan `topoStream` HTML).
//! Pemakaian: cek_aliran <berkas> <cap> [E0 E1 N0 N1]
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let kotak = (a.len() >= 6).then(|| [2, 3, 4, 5].map(|i| a[i].parse::<f64>().unwrap()));
    let r = oreworks::impor::topo_stream(std::path::Path::new(&a[0]), kotak, a[1].parse().unwrap()).unwrap();
    match r {
        None => println!("null"),
        Some(r) => println!("{}", serde_json::json!({"L": r.garis, "read": r.dibaca, "inbox": r.di_area, "kept": r.dipakai, "tol": r.tol, "dxf": r.dxf, "bin": r.biner})),
    }
}
