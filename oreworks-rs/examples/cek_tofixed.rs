//! Bandingkan `simpan::tetap3` dengan `+x.toFixed(3)` JavaScript: arg = JSON [[x, hasil_js], ...]
fn main() {
    let a = std::env::args().nth(1).unwrap();
    let v: Vec<(f64, f64)> = serde_json::from_str(&std::fs::read_to_string(a).unwrap()).unwrap();
    let beda: Vec<_> = v.iter().filter(|(x, j)| oreworks::simpan::tetap3(*x) != *j).take(5).collect();
    println!("{} nilai, {} beda {:?}", v.len(), v.iter().filter(|(x, j)| oreworks::simpan::tetap3(*x) != *j).count(), beda);
}
