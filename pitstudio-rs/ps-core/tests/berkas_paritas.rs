//! Paritas pembaca berkas native terhadap Pit Studio HTML 0.1.39 (`data/berkas/harap_html.json.gz`, dibuat oleh skrip
//! ekspor Playwright dari fikstur rekaan di folder yang sama): strRead, strReadRinci, readFileL, MDLSA.readMDL.
mod umum;
use ps_core::{berkas, mdl};
use serde_json::{Value, json};
use std::path::PathBuf;

fn dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data/berkas")
}

/// angka JSON dari JS: NaN / ±Infinity tertulis null
fn f(v: f64) -> Value {
    if v.is_finite() { json!(v) } else { Value::Null }
}
fn w(j: usize) -> f64 {
    (j % 97 + 1) as f64
}
fn ringkas(l: &[Vec<[f64; 3]>]) -> Value {
    Value::Array(
        l.iter()
            .map(|l| {
                let (mut a, mut b, mut c, mut wa) = (0.0, 0.0, 0.0, 0.0);
                for (j, p) in l.iter().enumerate() {
                    a += p[0];
                    b += p[1];
                    c += p[2];
                    wa += (p[0] + p[1] + p[2]) * w(j);
                }
                let pt = |p: Option<&[f64; 3]>| p.map_or(Value::Null, |p| json!([f(p[0]), f(p[1]), f(p[2])]));
                json!({"n": l.len(), "s": [f(a), f(b), f(c), f(wa)], "p0": pt(l.first()), "p1": pt(l.last())})
            })
            .collect(),
    )
}
fn jumlah(a: impl Iterator<Item = f64>) -> [f64; 2] {
    let (mut s, mut ws) = (0.0, 0.0);
    for (j, v) in a.enumerate() {
        s += v;
        ws += v * w(j);
    }
    [s, ws]
}

/// sama persis; angka dibandingkan sebagai f64 (JSON.stringify menulis 5 untuk 5.0)
fn sama(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => x.as_f64() == y.as_f64(),
        (Value::Array(x), Value::Array(y)) => x.len() == y.len() && x.iter().zip(y).all(|(p, q)| sama(p, q)),
        (Value::Object(x), Value::Object(y)) => x.len() == y.len() && x.iter().all(|(k, v)| y.get(k).is_some_and(|w| sama(v, w))),
        _ => a == b,
    }
}

#[test]
fn paritas_html_0_1_39() {
    let harap: Value = umum::json("berkas/harap_html.json"); // ter-gzip (56 MB -> 4 MB)
    let mut gagal = Vec::new();
    for (nm, h) in harap.as_object().unwrap() {
        // latihan_* = data latihan Pit Studio di docs/tutorial-ps/data/PS_* (tidak disalin ke sini)
        let buf = match nm.strip_prefix("latihan_") {
            Some(a) => std::fs::read(dir().join("../../../docs/tutorial-ps/data").join(format!("PS_{a}"))).unwrap(),
            None => std::fs::read(dir().join(nm)).unwrap(),
        };
        let mut cek = |apa: &str, a: Value| {
            if !sama(&a, &h[apa]) {
                gagal.push(format!(
                    "{nm} {apa}:\n  native {}\n  html   {}",
                    &a.to_string()[..a.to_string().len().min(400)],
                    &h[apa].to_string()[..h[apa].to_string().len().min(400)]
                ));
            }
        };
        if !nm.ends_with(".mdl") {
            cek("str", berkas::baca_str(&buf, nm).map_or_else(|e| json!({"err": e}), |l| ringkas(&l)));
            cek(
                "rinci",
                berkas::baca_str_rinci(&buf, nm).map_or_else(
                    |e| json!({"err": e}),
                    |r| Value::Array(r.iter().map(|s| json!({"sn": s.sn, "d": s.d, "g": ringkas(std::slice::from_ref(&s.p))[0]})).collect()),
                ),
            );
            cek("garis", berkas::baca_garis(&buf, nm).map_or_else(|e| json!({"err": e}), |(l, _)| ringkas(&l)));
            continue;
        }
        let m = match mdl::baca_mdl(&mut std::io::Cursor::new(&buf), nm, &mdl::OpsiMdl::default(), &mut |_, _, _| {}) {
            Ok(m) => m,
            Err(e) => {
                cek("err", json!(e));
                continue;
            }
        };
        let k = &m.kepala;
        cek("n", json!(m.n));
        cek("nRead", json!(m.n_baca));
        cek("maxL", json!(m.level_maks));
        cek("rot", json!(k.rot));
        cek("notes", json!(m.catatan));
        cek("attrs", json!(k.atribut.iter().map(|a| format!("{}{}", a.nama, if a.kalkulasi { " (kalkulasi)" } else { "" })).collect::<Vec<_>>()));
        cek("st", json!(k.atribut.iter().filter(|a| !a.kalkulasi).map(|a| json!([a.nama, a.tipe])).collect::<Vec<_>>()));
        let s32 = |v: &Vec<f32>| jumlah(v.iter().map(|&x| x as f64));
        let s64 = |v: &Vec<f64>| jumlah(v.iter().copied());
        cek("xyz", json!([s64(&m.x), s64(&m.y), s64(&m.z), s32(&m.sx), s32(&m.sy), s32(&m.sz)]));
        cek("b20", json!((0..m.n.min(20)).map(|j| json!([m.x[j], m.y[j], m.z[j], m.sx[j] as f64])).collect::<Vec<_>>()));
        let mut num = serde_json::Map::new();
        for (a, v) in &m.num {
            let s = s32(v);
            let mut r = vec![f(s[0]), f(s[1])];
            r.extend(v.iter().take(5).map(|&x| f(x as f64)));
            num.insert(a.clone(), Value::Array(r));
        }
        cek("num", Value::Object(num));
        let mut cat = serde_json::Map::new();
        for (a, c) in &m.kat {
            let cs: f64 = c.kode.iter().enumerate().map(|(j, &k)| (k as f64 + 1.0) * w(j)).fold(0.0, |a, b| a + b);
            cat.insert(a.clone(), json!({"dict": c.kamus, "cnt": c.jumlah, "cs": cs}));
        }
        cek("cat", Value::Object(cat));
    }
    assert!(gagal.is_empty(), "{} selisih:\n{}", gagal.len(), gagal.join("\n"));
}

/// a52: 3DFACE → cincin tertutup, urut sesudah garis (kunci `wajah_html.json` = `topoParse` HTML 0.1.45)
#[test]
fn dxf_permukaan() {
    let l = berkas::baca_str(&std::fs::read(dir().join("wajah.dxf")).unwrap(), "wajah.dxf").unwrap();
    let k: Value = serde_json::from_slice(&std::fs::read(dir().join("wajah_html.json")).unwrap()).unwrap();
    assert!(sama(&json!(l), &k), "{l:?}\nvs {k}");
}
