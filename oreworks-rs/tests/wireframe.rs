//! Uji regresi tahap 5b — impor wireframe: `.msh` Leapfrog (LE / BE, indeks 1- / 0-based), `.dtm` Surpac teks
//! (penomoran dengan / tanpa pemisah string) dan biner + `.str` pasangannya, `.obj`, DXF 3DFACE / polyface, galat.
//! Berkas **sintetis** dibuat oleh uji ini; ACUAN_WF dihitung oleh `readMsh` / `readDtm` / `readObj` / `readDxfMesh`
//! `app-ow/index.html` 0.40.2 atas berkas yang sama (setel `OW_UJI_TULIS=<folder>` untuk menulisnya).
use oreworks::wireframe::baca;
use std::path::PathBuf;

fn folder() -> PathBuf {
    let d = match std::env::var("OW_UJI_TULIS") {
        Ok(d) => PathBuf::from(d),
        Err(_) => std::env::temp_dir().join(format!("ow_uji_wf_{}", std::process::id())),
    };
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// Dua cincin (atas RL 100, bawah RL 90) — cangkang pit kecil.
fn cincin() -> Vec<Vec<[f64; 3]>> {
    (0..2)
        .map(|k| {
            (0..8)
                .map(|i| {
                    let a = i as f64 * std::f64::consts::PI / 4.0;
                    let r = if k == 0 { 40.0 } else { 20.0 };
                    [500000.0 + r * a.cos() + 0.123, 9100000.0 + r * a.sin() - 0.456, if k == 0 { 100.0 } else { 90.25 }]
                })
                .collect()
        })
        .collect()
}

fn str_teks(seg: &[Vec<[f64; 3]>]) -> String {
    let mut s = String::from("pit,15-Dec-26,,\n0, 0.000, 0.000, 0.000,\n");
    for g in seg {
        for q in g {
            s += &format!("1, {:.3}, {:.3}, {:.3},\n", q[1], q[0], q[2]);
        }
        s += "0, 0.000, 0.000, 0.000,\n";
    }
    s += "0, 0.000, 0.000, 0.000, END\n";
    s
}

/// Segitiga antara dua cincin, indeks 0-based pada daftar titik tanpa pemisah.
fn segitiga() -> Vec<[u32; 3]> {
    let mut t = Vec::new();
    for i in 0..8u32 {
        let j = (i + 1) % 8;
        t.push([i, j, 8 + i]);
        t.push([j, 8 + j, 8 + i]);
    }
    t.push([8, 10, 12]);
    t.push([8, 12, 14]);
    t
}

fn msh(le: bool, satu: bool) -> Vec<u8> {
    let c = cincin();
    let p: Vec<[f64; 3]> = c.iter().flatten().copied().collect();
    let t = segitiga();
    let mut b = format!("%ARANZ-1.0\n[index]\nLocation Double 3 {};\nTri Integer 3 {};\n[binary]", p.len(), t.len()).into_bytes();
    b.extend(if le { [0xf0u8, 0, 0, 0] } else { [0x00u8, 0xf0, 0, 0] });
    let d = |x: f64| if le { x.to_le_bytes() } else { x.to_be_bytes() };
    let i = |x: i32| if le { x.to_le_bytes() } else { x.to_be_bytes() };
    b.extend(d(1.23456789));
    for q in &p {
        for x in q {
            b.extend(d(*x));
        }
    }
    for s in &t {
        for k in s {
            b.extend(i(*k as i32 + satu as i32));
        }
    }
    b
}

fn dtm_teks(rf: &str, pemisah: bool) -> String {
    let mut s = format!("{rf},15-Dec-26,,\n0, 0.000, 0.000, 0.000, END\n");
    for (n, q) in segitiga().iter().enumerate() {
        let f = |k: u32| if pemisah && k >= 8 { k + 2 } else { k + 1 };
        s += &format!("{}, {}, {}, {}, 0, 0, 0,\n", n + 1, f(q[0]), f(q[1]), f(q[2]));
    }
    s
}

fn dtm_biner(rf: &str) -> Vec<u8> {
    let mut b = format!("{rf},15-Dec-26,,\n0, 0.000, 0.000, 0.000, END").into_bytes();
    b.extend([0, 0, 0]);
    b.push(2);
    b.extend([0, 0, 0, 1]);
    b.extend(b"trisolation 1 neighbours=no");
    b.push(0);
    for (n, q) in segitiga().iter().enumerate() {
        b.push(3);
        b.extend((n as i32 + 1).to_be_bytes());
        for k in q {
            b.extend((*k as i32 + 1).to_be_bytes());
        }
        b.extend([0, 0, 0, 0]);
    }
    b.push(255);
    b
}

fn obj() -> String {
    let mut s = String::from("# OBJ sintetis\no pit\n");
    for q in cincin().iter().flatten() {
        s += &format!("v {} {} {}\n", q[0], q[1], q[2]);
    }
    for i in 0..8 {
        let j = (i + 1) % 8;
        s += &format!("f {}/1/1 {}//2 {} {}\n", i + 1, j + 1, 9 + j, 9 + i); // segi empat
    }
    s += "f -8 -6 -4\n"; // indeks negatif
    s
}

fn dxf() -> String {
    let c = cincin();
    let mut s = String::from("0\nSECTION\n2\nENTITIES\n");
    for i in 0..8 {
        let j = (i + 1) % 8;
        let (a, b, d) = (c[0][i], c[0][j], c[1][j]);
        s += &format!("0\n3DFACE\n8\nPIT\n10\n{}\n20\n{}\n30\n{}\n11\n{}\n21\n{}\n31\n{}\n12\n{}\n22\n{}\n32\n{}\n13\n{}\n23\n{}\n33\n{}\n", a[0], a[1], a[2], b[0], b[1], b[2], d[0], d[1], d[2], c[1][i][0], c[1][i][1], c[1][i][2]);
    }
    // polyface mesh: alas bawah (4 verteks, 2 muka)
    s += "0\nPOLYLINE\n8\nPIT\n66\n1\n70\n64\n71\n4\n72\n2\n";
    for k in [0, 2, 4, 6] {
        let q = c[1][k];
        s += &format!("0\nVERTEX\n8\nPIT\n10\n{}\n20\n{}\n30\n{}\n70\n192\n", q[0], q[1], q[2]);
    }
    s += "0\nVERTEX\n8\nPIT\n10\n0\n20\n0\n30\n0\n70\n128\n71\n1\n72\n2\n73\n3\n74\n0\n";
    s += "0\nVERTEX\n8\nPIT\n10\n0\n20\n0\n30\n0\n70\n128\n71\n1\n72\n-3\n73\n4\n";
    s += "0\nSEQEND\n0\nENDSEC\n0\nEOF\n";
    s
}

/// (nama berkas wireframe, isi, .str yang dipilih bersama)
fn kasus() -> Vec<(String, Vec<u8>, Vec<(String, Vec<u8>)>)> {
    let st = str_teks(&cincin()).into_bytes();
    let k = |n: &str, b: Vec<u8>, s: Vec<(&str, Vec<u8>)>| (n.to_string(), b, s.into_iter().map(|(a, b)| (a.to_string(), b)).collect());
    vec![
        k("a_le.msh", msh(true, true), vec![]),
        k("b_be.msh", msh(false, false), vec![]),
        k("c_pisah.dtm", dtm_teks("pit_c.str", true).into_bytes(), vec![("proj_pit_c.str", st.clone())]),
        k("d_polos.dtm", dtm_teks("pit_d.str", false).into_bytes(), vec![("pit_d.str", st.clone()), ("lain.str", st.clone())]),
        k("e_bin.dtm", dtm_biner("pit_e.str"), vec![("pit_e.str", st.clone())]),
        k("f.obj", obj().into_bytes(), vec![]),
        k("g.dxf", dxf().into_bytes(), vec![]),
        k("h_tanpa.dtm", dtm_teks("hilang.str", false).into_bytes(), vec![("lain.str", st.clone())]),
        k("i_bukan.msh", b"bukan leapfrog".to_vec(), vec![]),
    ]
}

fn sidik(v: impl IntoIterator<Item = u64>) -> u64 {
    v.into_iter().fold(0, |h, x| (h * 31 + x) % 1_000_000_007)
}

include!("acuan_wireframe.in");

#[test]
fn wireframe_sama_dengan_html() {
    let d = folder();
    let ks = kasus();
    for (nm, isi, strs) in &ks {
        std::fs::write(d.join(nm), isi).unwrap();
        for (n, b) in strs {
            std::fs::write(d.join(n), b).unwrap();
        }
    }
    assert_eq!(ks.len(), ACUAN_WF.len());
    for ((nm, isi, strs), a) in ks.iter().zip(ACUAN_WF.iter()) {
        assert_eq!(nm, a.0);
        match baca(nm, isi, strs) {
            Err(e) => assert_eq!(e.to_string(), a.5, "{nm}"),
            Ok(m) => {
                assert_eq!("", a.5, "{nm}: HTML galat");
                assert_eq!((m.v.len() / 3, m.t.len() / 3), (a.1, a.2), "{nm} jumlah");
                let sv: f64 = m.v.iter().sum();
                assert!((sv - a.3).abs() <= 1e-6, "{nm} Σv rust {sv} html {}", a.3);
                assert_eq!(sidik(m.t.iter().map(|&x| x as u64)), a.4, "{nm} urutan segitiga");
            }
        }
    }
}

#[test]
fn simpan_wireframe_lalu_buka() {
    use oreworks::model::{Project, Wireframe};
    use oreworks::simpan::{buat_owproj, simpan_owproj, Tambal};
    use oreworks::wireframe::json_wireframe;
    let berkas = folder().join("wf.owproj");
    let _ = std::fs::remove_file(&berkas);
    buat_owproj(&berkas, "wf", [0.0; 3], "2026-12-15T00:00:00.000Z", "Ore Works (uji)").unwrap();
    let (nm, isi, _) = &kasus()[0];
    let m = baca(nm, isi, &[]).unwrap();
    let w = Wireframe { nm: nm.clone(), on: true, warna: [0x1e, 0x88, 0xe5], opasitas: 0.55, v: m.v.clone(), t: m.t.clone(), dom: None, use_dom: None, dihapus: false, ganti: 0, ms: None, im: None };
    let j = json_wireframe(&w);
    let k: Vec<&str> = j.as_object().unwrap().keys().map(|s| s.as_str()).collect();
    assert_eq!(k, ["nm", "on", "col", "op", "v", "t"]);
    assert_eq!(j["op"], serde_json::json!(0.55));
    simpan_owproj(&berkas, &berkas, &[Tambal::Tambah { bagian: "wireframe", nilai: j.clone() }, Tambal::Tambah { bagian: "wireframe", nilai: j }]).unwrap();
    simpan_owproj(
        &berkas,
        &berkas,
        &[Tambal::Setel { bagian: "wireframe", jalur: &[], i: 1, kunci: "dom", nilai: serde_json::json!("Vein A") }, Tambal::Hapus { bagian: "wireframe", jalur: &[], i: 0 }],
    )
    .unwrap();
    let p = Project::buka(&berkas).unwrap();
    assert_eq!(p.wireframe.len(), 1);
    assert_eq!(p.wireframe[0].dom.as_deref(), Some("Vein A"));
    assert_eq!(p.wireframe[0].t, m.t);
    assert!(p.wireframe[0].v.iter().zip(&m.v).all(|(a, b)| (a - b).abs() <= 5e-4));
}
