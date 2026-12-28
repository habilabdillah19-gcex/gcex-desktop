//! Pembacaan .mdl besar: perkiraan ukuran dari header, alokasi sekali di awal, atribut kalkulasi & jendela XY / RL.
use ps_core::mdl::{baca_kepala, baca_mdl, perkiraan, OpsiMdl};
use std::io::Cursor;

/// .mdl sintetis: akar 96 m, semua blok level 3 (12 m), atribut au (real) + kalkulasi `kelas`, `dobel`.
fn berkas(n: u32) -> Vec<u8> {
    let mut h = b"### Block Model ###\nVersion 4.0\nuji.mdl\0\0".to_vec();
    h.extend([0u8; 12]);
    for v in [1000.0f64, 2000.0, 100.0, 96.0, 96.0, 96.0, 96.0, 96.0, 96.0] {
        h.extend(v.to_be_bytes());
    }
    h.extend(0i32.to_be_bytes());
    h.extend(3i32.to_be_bytes());
    h.extend(b"au\0");
    h.extend(0i32.to_be_bytes());
    h.extend([0u8; 4]);
    h.extend(2i32.to_be_bytes());
    h.extend(0f64.to_be_bytes());
    h.push(0);
    for (nama, ex) in [("kelas", "IIF(au>=1,\"HG\",\"LG\")"), ("dobel", "au*2")] {
        h.extend(nama.as_bytes());
        h.push(0);
        h.extend(1i32.to_be_bytes());
        h.extend([0u8; 4]);
        h.extend(ex.as_bytes());
        h.push(0);
    }
    h.extend([0u8; 4]);
    for i in 0..n {
        let d = |l: u32| (i >> (3 * (3 - l))) & 7;
        let hi = 3 | ((d(1) | d(2) << 3 | d(3) << 6) << 5);
        h.extend(hi.to_be_bytes());
        h.extend(0u32.to_be_bytes());
        h.extend(((i % 3) as f64).to_be_bytes());
    }
    h.extend([0xff, 0xff, 0xff, 0xe0, 0xff, 0xff, 0xff, 0xff]);
    h
}

#[test]
fn perkiraan_dari_header_tepat() {
    let b = berkas(300);
    let k = baca_kepala(&mut Cursor::new(&b), "uji.mdl").unwrap();
    let (n, mem) = perkiraan(&k, b.len() as u64);
    assert!((300..=301).contains(&n), "{n}");
    // x,y,z f64 + lv + sx,sy,sz f32 + au f32 + 2 kalkulasi
    assert_eq!(mem, n as u64 * (24 + 1 + 12 + 4 + 2 * 4));
}

#[test]
fn larik_dialokasikan_sekali() {
    let b = berkas(300);
    let m = baca_mdl(&mut Cursor::new(&b), "uji.mdl", &OpsiMdl::default(), &mut |_, _, _| {}).unwrap();
    assert_eq!(m.n, 300);
    assert!(m.x.capacity() <= 301 && m.num["au"].capacity() <= 301, "{} {}", m.x.capacity(), m.num["au"].capacity());
}

#[test]
fn kalkulasi_dan_jendela() {
    let b = berkas(300);
    let baca = |o: &OpsiMdl| baca_mdl(&mut Cursor::new(&b), "uji.mdl", o, &mut |_, _, _| {}).unwrap();
    let m = baca(&OpsiMdl::default());
    assert_eq!(m.num["dobel"][5], 4.0);
    let k = &m.kat["kelas"];
    assert_eq!(k.kamus, ["HG", "LG"]);
    assert_eq!((k.kode[0], k.kode[1], k.jumlah[0]), (1, 0, 200));
    let w = baca(&OpsiMdl { kotak: Some([1000.0, 1047.0, 2000.0, 2047.0]), z_min: Some(100.0), z_maks: Some(148.0) });
    let harap = (0..m.n).filter(|&j| m.x[j] < 1047.0 && m.y[j] < 2047.0 && m.z[j] < 148.0).count();
    assert!(harap > 0 && harap < m.n);
    assert_eq!(w.n, harap);
}
