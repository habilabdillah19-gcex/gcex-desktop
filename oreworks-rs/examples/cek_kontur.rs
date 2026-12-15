//! Cetak hasil aturan bawaan `sfBuild` + `sfKontur` untuk berkas topografi (uji paritas HTML).
//! Pemakaian: cek_kontur <berkas.str|dxf>...  (origin = berkas pertama, seperti `OSETF`)
use oreworks::impor::{baca_permukaan, origin_dari};
use oreworks::model::{JenisPermukaan, Permukaan};

fn main() {
    let mut out = Vec::new();
    let mut origin = None;
    for a in std::env::args().skip(1) {
        let im = baca_permukaan(std::path::Path::new(&a)).unwrap();
        let o = *origin.get_or_insert(origin_dari(im.pusat));
        let mut s = Permukaan { nm: im.nm, jenis: JenisPermukaan::Topo, on: true, warna: [0; 3], opasitas: 0.7, warna_elev: false, max_e: 0.0, max_em: None, kt: None, tri: None, garis: im.garis, baru: None };
        oreworks::kontur::terapkan_bawaan(&mut s, o);
        let t = oreworks::tin::tin(&s, o).unwrap();
        let k = oreworks::kontur::kontur_permukaan(&s, &t);
        out.push(serde_json::json!({"maxE": s.max_e, "maxEm": s.max_em, "kt": s.kt, "nT": t.t.len(),
            "K": k.as_ref().map(|k| k.k.iter().map(|c| serde_json::json!({"z": c.z, "pts": c.pts, "tutup": c.tutup, "b": c.b})).collect::<Vec<_>>()),
            "d": k.as_ref().map(|k| k.d), "kmaxE": k.as_ref().map(|k| k.max_e)}));
    }
    println!("{}", serde_json::Value::Array(out));
}
