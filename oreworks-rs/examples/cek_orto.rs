//! Cetak hasil `baca_geotiff` (uji manual GeoTIFF besar). Pemakaian: cek_orto <berkas.tif> [world.tfw]
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let aff = a.get(1).map(|w| oreworks::orto::world(&std::fs::read_to_string(w).unwrap()).unwrap());
    let t = std::time::Instant::now();
    let c = oreworks::orto::baca_geotiff(std::path::Path::new(&a[0]), aff).unwrap();
    let px = c.rgba.as_raw();
    let n = (px.len() / 4) as f64;
    let rata: Vec<f64> = (0..4).map(|l| px.iter().skip(l).step_by(4).map(|&v| v as f64).sum::<f64>() / n).collect();
    println!("{}", serde_json::json!({"w": c.w, "h": c.h, "aff": c.aff, "full": c.full, "note": c.note, "rata": rata, "ms": t.elapsed().as_millis()}));
}
