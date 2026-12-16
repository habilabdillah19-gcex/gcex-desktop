//! Berkas project `.pit.json` (`proyek_pit`) terhadap Pit Studio HTML 0.1.39 (`data/proyek/`, dibuat ulang dengan
//! `data/proyek/ekspor_proyek.js`): pemeriksaan `pjCek` / `pjParse` sama persis, dan project yang dibuka lalu disimpan
//! native sama byte-per-byte dengan berkas Simpan HTML (tidak ada bagian yang hilang / berubah).
mod umum;
use ps_core::proyek_pit;
use serde_json::Value;

#[test]
fn pemeriksaan_sama_dengan_html() {
    let r = umum::json("proyek/cek.json");
    let mut beda = Vec::new();
    for v in r.as_array().unwrap() {
        let nm = v["nm"].as_str().unwrap();
        let txt = if nm == "k" { String::from_utf8(umum::byte("proyek/k.pit.json")).unwrap() } else { v["txt"].as_str().unwrap().to_string() };
        if let Some(e) = v["E"].as_array() {
            let pj: Value = serde_json::from_str(&txt).unwrap();
            let a = proyek_pit::cek(&pj);
            let e: Vec<&str> = e.iter().map(|x| x.as_str().unwrap()).collect();
            if a != e {
                beda.push(format!("{nm} cek: {a:?} ≠ {e:?}"));
            }
        }
        let a = proyek_pit::parse(&txt).err();
        let ok = match (v["err"].as_str(), &a) {
            (None, None) => true,
            // uraian galat sintaks berasal dari mesin JSON (V8 vs serde): yang dibandingkan awalannya
            (Some(e), Some(a)) if e.starts_with("berkas rusak") => a.starts_with(&e[..e.find('(').unwrap() + 1]),
            (Some(e), Some(a)) => a == e,
            _ => false,
        };
        if !ok {
            beda.push(format!("{nm} parse: {a:?} ≠ {:?}", v["err"]));
        }
    }
    assert!(beda.is_empty(), "{} selisih:\n{}", beda.len(), beda.join("\n"));
}

#[test]
fn buka_lalu_simpan_identik() {
    for nm in ["proyek/k.pit.json", "proyek/kosong.pit.json"] {
        let t = String::from_utf8(umum::byte(nm)).unwrap();
        let pj = proyek_pit::parse(&t).unwrap();
        let s = proyek_pit::teks(&pj);
        assert!(
            s == t,
            "{nm}: hasil simpan berbeda (panjang {} vs {}), mulai byte {}",
            s.len(),
            t.len(),
            s.bytes().zip(t.bytes()).position(|(a, b)| a != b).unwrap_or(s.len().min(t.len()))
        );
    }
}

#[test]
fn isi_project_demo_k() {
    let pj = proyek_pit::parse(&String::from_utf8(umum::byte("proyek/k.pit.json")).unwrap()).unwrap();
    let i = proyek_pit::isi(&pj);
    let topo = pj["topo"].as_array().unwrap();
    assert_eq!(i.topo.len(), topo.len());
    for (a, t) in i.topo.iter().zip(topo) {
        assert_eq!(a.nama, t["nm"].as_str().unwrap());
        let l = t["L"].as_array().unwrap();
        assert_eq!(a.l.len(), l.len());
        assert_eq!(a.l.iter().map(Vec::len).sum::<usize>(), l.iter().map(|s| s.as_array().unwrap().len()).sum::<usize>());
    }
    // demo K: desain berasal dari bentuk awal (`base`, generator pit tahap 8), bukan pit final string
    assert!(pj["fin"].is_null() && i.fin.is_none() && pj["base"].is_object());
    assert_eq!(i.o, [0, 1, 2].map(|k| pj["O"][k].as_f64().unwrap()));
    assert!(i.ada_jadwal);
    assert_eq!(i.prm.iter().find(|(k, _)| k == "pH").map(|(_, v)| v.as_str()), Some("5"));
    let k = proyek_pit::isi(&proyek_pit::parse(&String::from_utf8(umum::byte("proyek/kosong.pit.json")).unwrap()).unwrap());
    assert!(k.topo.is_empty() && k.fin.is_none() && k.edit.is_none() && !k.ada_jadwal);
    assert_eq!(k.nama, "Pit baru");
}

/// Simpan dari aplikasi native: project yang dibuka tanpa perubahan disimpan identik; lapisan baru ditambahkan seperti HTML.
#[test]
fn susun_project() {
    let t = String::from_utf8(umum::byte("proyek/k.pit.json")).unwrap();
    let pj = proyek_pit::parse(&t).unwrap();
    let i = proyek_pit::isi(&pj);
    let s: Vec<proyek_pit::Simpan> =
        i.topo.iter().enumerate().map(|(k, x)| proyek_pit::Simpan { nama: &x.nama, tampil: x.tampil, l: &x.l, asal: Some(k) }).collect();
    assert_eq!(proyek_pit::teks(&proyek_pit::susun(Some(&pj), &i.nama, &s, None)), t, "dibuka lalu disimpan harus identik");
    // project baru dari impor: struktur = project baru HTML, O = titik pertama dibulatkan, angka toFixed(3)
    let l = vec![vec![[500100.12345, 9100200.5, 250.0004], [500110.0, 9100210.0, 251.0]]];
    let d = vec![vec![[500105.0, 9100205.0, 240.0]]];
    let topo = [proyek_pit::Simpan { nama: "topo.str", tampil: true, l: &l, asal: None }];
    let fin = proyek_pit::Simpan { nama: "pit.str", tampil: true, l: &d, asal: None };
    let b = proyek_pit::susun(None, "Uji", &topo, Some(&fin));
    let k: Value = serde_json::from_slice(&umum::byte("proyek/kosong.pit.json")).unwrap();
    let kunci = |v: &Value| v.as_object().unwrap().keys().cloned().collect::<Vec<_>>();
    assert_eq!(kunci(&b), kunci(&k));
    // bilangan bulat tanpa ".0" seperti JSON.stringify
    assert!(proyek_pit::teks(&b).contains(r#""O":[500100,9100201,250]"#), "{}", &proyek_pit::teks(&b)[..120]);
    assert!(proyek_pit::teks(&b).contains(r#"[[[500100.123,9100200.5,250],[500110,9100210,251]]]"#));
    assert_eq!(b["fin"]["nm"], "pit.str");
    assert!(proyek_pit::cek(&b).is_empty());
    // project K belum punya pit final -> fin diisi lapisan desain; lapisan topo baru ditambahkan di belakang
    let mut s2 = s;
    s2.push(proyek_pit::Simpan { nama: "baru.str", tampil: false, l: &l, asal: None });
    let c = proyek_pit::susun(Some(&pj), "K2", &s2, Some(&fin));
    assert_eq!(c["topo"].as_array().unwrap().len(), i.topo.len() + 1);
    assert_eq!(c["topo"][i.topo.len()]["on"], false);
    assert_eq!(c["name"], "K2");
}
