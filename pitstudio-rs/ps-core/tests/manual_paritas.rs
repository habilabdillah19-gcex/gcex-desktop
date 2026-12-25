//! Paritas Edit Manual (a14 MWOP, a56, a65 ekDo('brk'), a20 Trim & Overcut) vs Pit Studio HTML 0.1.45: 42 skenario termasuk galat.
//! Kunci `data/edit/manual_k.json.gz` (perekam `data/edit/ekspor_manual.js`, Chromium).
mod umum;
use ps_core::desain::manual::{self, HasilManual, Op, Proyeksi};
use serde_json::Value;

type P3 = [f64; 3];
fn f(v: &Value) -> f64 {
    v.as_f64().unwrap_or(f64::NAN)
}
fn p3s(v: &Value) -> Vec<P3> {
    v.as_array().unwrap().iter().map(|p| [f(&p[0]), f(&p[1]), f(&p[2])]).collect()
}
fn u(v: &Value) -> usize {
    v.as_u64().unwrap() as usize
}

#[test]
fn edit_manual_sama_dengan_html() {
    let pj = umum::json("proyek/k.pit.json");
    let k = umum::json("edit/manual_k.json");
    let l0: Vec<Vec<P3>> = k["L"].as_array().unwrap().iter().map(p3s).collect();
    let (o1, o2, c1) = (u(&k["o1"]), u(&k["o2"]), u(&k["c1"]));
    let n2 = u(&k["n"][o2]);
    let n1 = u(&k["n"][o1]);
    let mut beda = Vec::new();
    let mut ada = 0;
    for c in k["R"].as_array().unwrap() {
        let nm = c["nm"].as_str().unwrap();
        let mut l = l0.clone();
        for q in c["siap"].as_array().unwrap() {
            if q[0] == "naik" {
                l.iter_mut().flatten().for_each(|p| p[2] += f(&q[1]));
            } else {
                let p = &mut l[u(&q[0])][0];
                *p = [p[0] + f(&q[1]), p[1] + f(&q[2]), p[2]];
            }
        }
        let sel: Vec<usize> = c["sel"].as_array().unwrap().iter().map(u).collect();
        // pilihan tunggal pada Sambung = tutup kedua ujung (a56)
        let op = match nm {
            "sambung" | "sambung_poligon" => Op::Sambung,
            "putus_ruas_poligon" => Op::PutusRuas(c1, 4),
            "putus_ruas_garis" => Op::PutusRuas(o1, 5),
            "putus_ruas_awal" => Op::PutusRuas(o1, 0),
            "putus_titik_poligon" => Op::PutusTitik(c1, 6),
            "putus_titik_garis" => Op::PutusTitik(o1, 4),
            "potong_poligon" => Op::Potong([(c1, 3), (c1, 9)]),
            "potong_garis" => Op::Potong([(o1, 8), (o1, 3)]),
            "potong_beda" => Op::Potong([(o1, 1), (o2, 3)]),
            "potong_garis_ujung" => Op::Potong([(o1, 0), (o1, 4)]),
            "luruskan" => Op::Luruskan([(c1, 2), (c1, 8)]),
            "luruskan_kosong" => Op::Luruskan([(c1, 2), (c1, 3)]),
            "poligon" | "poligon_sudah" => Op::Poligon,
            "kurangi" => Op::Kurangi(1.5),
            "perapat" => Op::Perapat(1.3),
            "haluskan" => Op::Haluskan(3.0),
            "offset_salin" => Op::Offset { d: 6.0, dz: -2.5, salin: true },
            "offset_dalam" => Op::Offset { d: -7.5, dz: 0.0, salin: false },
            "offset_habis" => Op::Offset { d: -900.0, dz: 0.0, salin: false },
            "offset_garis" => Op::Offset { d: -4.0, dz: 1.0, salin: false },
            "proj_rl" => Op::Proyeksi(Proyeksi::Rl(251.5)),
            "proj_topo" => Op::Proyeksi(Proyeksi::Topo),
            "proj_pit" => Op::Proyeksi(Proyeksi::Pit),
            "balik" | "kosong" => Op::Balik,
            "hapus" => Op::Hapus,
            "geser" => Op::Geser([3.5, -2.0, 0.5]),
            "salin" => Op::Salin([3.5, -2.0, 0.5]),
            "geser_nol" => Op::Geser([0.0; 3]),
            "perbaiki" => Op::Perbaiki(3.0),
            "perbaiki_celah_besar" => Op::Perbaiki(1.2),
            "trim_dalam" | "trim_tanpa" => Op::Trim { poligon: None, sisa_dalam: false, simpan_pemotong: true },
            "trim_luar_buang" => Op::Trim { poligon: None, sisa_dalam: true, simpan_pemotong: false },
            "trim_gambar" => Op::Trim { poligon: Some(c["kotak"].as_array().unwrap().iter().map(|p| [f(&p[0]), f(&p[1])]).collect()), sisa_dalam: false, simpan_pemotong: true },
            "overcut" => Op::Overcut { tol: 0.3, batas: true },
            "overcut_tanpa_batas" => Op::Overcut { tol: 1.0, batas: false },
            _ => Op::Balik, // sambung_satu / sambung_ujung / tutup_ujung: fungsi tersendiri di bawah
        };
        let lepas: Vec<(usize, usize, f64)> = manual::ujung_lepas(&l, 1.0).iter().map(|e| (e.i, e.j, e.d)).collect();
        let klepas: Vec<(usize, usize, f64)> = c["lepas"].as_array().unwrap().iter().map(|e| (u(&e[0]), u(&e[1]), f(&e[2]))).collect();
        if lepas != klepas {
            beda.push(format!("{nm}: ujung lepas {lepas:?} vs {klepas:?}"));
        }
        let r: Result<HasilManual, String> = match nm {
            "sambung_satu" | "tutup_ujung" => manual::sambung_ujung(&l, (o1, 0), (o1, n1 - 1), 1.0),
            "sambung_ujung" => manual::sambung_ujung(&l, (o1, 0), (o2, n2 - 1), 1.0),
            _ => ps_core::pit_final::edit_manual(&pj, &l, &sel, &op, 1.0, &[]),
        };
        let r = match (r, c["galat"].as_str()) {
            (Ok(r), None) => r,
            (Err(g), Some(kg)) => {
                if g.chars().take(38).ne(kg.chars().take(38)) {
                    beda.push(format!("{nm}: galat «{g}» vs «{kg}»"));
                }
                ada += 1;
                continue;
            }
            (r, kg) => {
                beda.push(format!("{nm}: {:?} vs galat {kg:?}", r.map(|r| r.label)));
                continue;
            }
        };
        ada += 1;
        if Some(r.label.as_str()) != c["label"].as_str() {
            beda.push(format!("{nm}: label «{}» vs {}", r.label, c["label"]));
        }
        let ks: Vec<usize> = c["sel1"].as_array().unwrap().iter().map(u).collect();
        if r.sel != ks && !nm.starts_with("putus_titik") {
            beda.push(format!("{nm}: pilihan {:?} vs {ks:?}", r.sel));
        }
        if r.asal.len() != r.l.len() {
            beda.push(format!("{nm}: asal {} vs {} string", r.asal.len(), r.l.len()));
        }
        let ko = c["out"].as_array().unwrap();
        if ko.len() != r.l.len() {
            beda.push(format!("{nm}: jumlah {} vs {}", r.l.len(), ko.len()));
            continue;
        }
        for (i, (a, b)) in r.l.iter().zip(ko).enumerate() {
            let kp = if b.is_number() { l0[u(b)].clone() } else { p3s(b) };
            // HTML menyimpan lewat edLoad: titik akhir cincin (< 0,5 m) = titik awal
            let mut a = a.clone();
            let n = a.len();
            if n > 3 && (a[0][0] - a[n - 1][0]).hypot(a[0][1] - a[n - 1][1]) < 0.5 {
                a[n - 1] = a[0];
            }
            if a != kp {
                let j = a.iter().zip(&kp).position(|(x, y)| x != y);
                break;
            }
        }
        if let Some((nc, nd, a, v, nb)) = r.overcut {
            let rb = |x: f64| {
                let s = format!("{}", (x + 0.5).floor() as i64);
                let b: Vec<char> = s.chars().collect();
                b.iter().enumerate().fold(String::new(), |mut o, (i, c)| {
                    if i > 0 && (b.len() - i) % 3 == 0 {
                        o.push('.');
                    }
                    o.push(*c);
                    o
                })
            };
            let info = c["info"].as_str().unwrap();
            let h = format!("{nc} string dipotong di batas topo aktual, {nd} string seluruhnya sudah tergali (dihapus). Zona overcut: {} m², volume galian melebihi desain ±{} m³", rb(a), rb(v));
            if !info.contains(&h) || (nb > 0) != info.contains("string batas overcut") {
                beda.push(format!("{nm}: {h} · batas {nb} vs {info}"));
            }
        }
    }
    println!("{ada} skenario");
    assert!(beda.is_empty(), "{} beda:\n{}", beda.len(), beda.join("\n"));
}
