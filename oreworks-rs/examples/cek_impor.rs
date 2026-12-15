//! Cetak hasil pembaca permukaan sebagai JSON (untuk uji paritas dengan versi HTML).
//! cargo run --release --example cek_impor -- berkas...
fn main() {
    let mut out = serde_json::Map::new();
    for a in std::env::args().skip(1) {
        let p = std::path::Path::new(&a);
        let nm = p.file_name().unwrap().to_string_lossy().into_owned();
        let v = match oreworks::impor::str_read(&std::fs::read(p).unwrap(), &nm) {
            Ok(l) => serde_json::to_value(l).unwrap(),
            Err(e) => serde_json::json!({ "galat": e.to_string() }),
        };
        out.insert(nm, v);
    }
    println!("{}", serde_json::Value::Object(out));
}

