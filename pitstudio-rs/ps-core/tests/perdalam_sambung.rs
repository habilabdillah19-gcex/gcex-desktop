//! Perdalam: jalan lama dan jalan baru harus bertemu di RL lantai lama (kedua tepinya), bukan berdampingan.
//! Dulu jalan bawah mulai di sisi dalam garis dinding, bergeser satu lebar jalan (+ berm) dari ujung jalan atas.
mod umum;
use ps_core::desain::edit;
use serde_json::{Value, json};
type P3 = [f64; 3];

fn pit_lama() -> (Value, Vec<Vec<P3>>) {
    let mut pj = umum::json("proyek/k.pit.json");
    pj["ovr"] = json!([]);
    for (k, v) in [("pH", "5"), ("pA", "60"), ("pB", "5"), ("pN", "2"), ("rW", "12"), ("rG", "10"), ("vw", "20"), ("pO", "55"), ("srl", "")] {
        pj["prm"][k] = json!(v);
    }
    let mut t = Vec::new();
    std::io::Read::read_to_end(&mut flate2::read::GzDecoder::new(&include_bytes!("../../data/pamer/pit_lama.str.gz")[..]), &mut t).unwrap();
    let l = ps_core::berkas::baca_garis(&t, "p.str").unwrap().0;
    let l = edit::dari_l(&pj, &l).unwrap().s.into_iter().map(|q| q.2).collect();
    (pj, l)
}

#[test]
fn jalan_baru_menyambung_jalan_lama() {
    umum::kunci_baru();
    let mut gagal = Vec::new();
    let mut cek = |nm: String, pj: &Value, l: &[Vec<P3>], z: f64, zt: f64| {
        let h = edit::perdalam(pj, l, zt).unwrap();
        let c = edit::celah_jalan(h.s.iter().map(|q| (q.0.as_str(), &q.2[..])), z);
        println!("{nm}: celah {c:?} · delta {:.1} · lantai {} · {:?} · jalan {:.0} m · {:?}", h.delta, h.zmin, h.mode, h.rl, h.warn);
        if c.is_none_or(|c| c > 1.0) || (h.zmin - zt).abs() > 0.01 {
            gagal.push(format!("{nm}: celah {c:?}, lantai {}", h.zmin));
        }
    };
    let (pj, l) = pit_lama();
    for zt in [265.0, 260.0, 255.0] {
        cek(format!("pit_lama_{zt}"), &pj, &l, 270.0, zt);
    }
    // rekaman paritas: dinding tetap, dinding didorong, jalan lurus bebas
    let pj = umum::json("proyek/k.pit.json");
    for q in umum::json("edit/perdalam_sambung.json").as_array().unwrap() {
        let l: Vec<Vec<P3>> = serde_json::from_value(q["L"].clone()).unwrap();
        let zt = q["zt"].as_f64().unwrap();
        cek(q["nm"].to_string(), &pj, &l, zt + 15.0, zt);
    }
    for (w, dz) in [(20, 10.0), (20, 25.0), (60, 10.0), (90, 20.0)] {
        let mut pj = umum::json("proyek/k.pit.json");
        pj["rOn"] = json!(true);
        pj["prm"]["vw"] = json!(w.to_string());
        let r = ps_core::pit_final::buat(&pj).unwrap();
        let l: Vec<Vec<P3>> = r.hasil.s.iter().map(|q| q.pts.clone()).collect();
        let z = l.iter().flatten().map(|p| p[2]).fold(f64::MAX, f64::min);
        cek(format!("demo_vw{w}_{dz}"), &pj, &l, z, z - dz);
    }
    assert!(gagal.is_empty(), "{}", gagal.join("\n"));
}
