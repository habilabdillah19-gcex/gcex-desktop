//! Cetak hasil `gabung` (port `sfGabung`) untuk beberapa berkas topografi (lama → baru).
//! Pemakaian: cek_gabung <buf> <berkas>...
use oreworks::impor::{baca_permukaan, origin_dari};
use oreworks::model::{JenisPermukaan, Permukaan};
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let buf: f64 = a[0].parse().unwrap();
    let mut origin = None;
    let mut list = Vec::new();
    for f in &a[1..] {
        let im = baca_permukaan(std::path::Path::new(f)).unwrap();
        let o = *origin.get_or_insert(origin_dari(im.pusat));
        let mut s = Permukaan { nm: im.nm, jenis: JenisPermukaan::Topo, on: true, warna: [0; 3], opasitas: 0.7, warna_elev: false, max_e: 0.0, max_em: None, kt: None, tri: None, garis: im.garis, baru: None };
        oreworks::kontur::terapkan_bawaan(&mut s, o);
        list.push(s);
    }
    let r: Vec<&Permukaan> = list.iter().collect();
    let g = oreworks::gabung::gabung(&r, buf, origin.unwrap()).unwrap();
    let st: Vec<_> = g.st.iter().map(|s| serde_json::json!({"nm": s.nm, "dipakai": s.dipakai, "dibuang": s.dibuang})).collect();
    println!("{}", serde_json::json!({"L": g.garis, "tri": g.tri, "st": st}));
}
