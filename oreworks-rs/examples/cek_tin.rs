//! Cetak indeks segitiga TIN (maxE 0) untuk satu berkas (uji urutan dengan `sfTin` HTML).
use oreworks::impor::{baca_permukaan, origin_dari};
use oreworks::model::{JenisPermukaan, Permukaan};
fn main() {
    let a = std::env::args().nth(1).unwrap();
    let im = baca_permukaan(std::path::Path::new(&a)).unwrap();
    let o = origin_dari(im.pusat);
    let s = Permukaan { nm: im.nm, jenis: JenisPermukaan::Topo, on: true, warna: [0; 3], opasitas: 0.7, warna_elev: false, max_e: 0.0, max_em: None, kt: None, tri: None, garis: im.garis, baru: None };
    println!("{}", serde_json::json!(oreworks::tin::tin(&s, o).unwrap().t));
}
