//! Paritas bit-demi-bit `ps_core::clipper` terhadap clipper.js (lib Pit Studio HTML):
//! `data/clipper/kasus.json.gz` dibuat `node data/clipper/ekspor_clipper.js` (PRNG berseed).
//! Setiap keluaran (urutan path, titik awal, koordinat, galat) harus sama persis.
mod umum;
use ps_core::clipper::{self as cl, ClipType, EndType, IntPoint, JoinType, Path, Paths, PolyFillType};
use serde_json::Value;
use std::collections::BTreeMap;

fn path(v: &Value) -> Path {
    let a = v.as_array().unwrap();
    a.chunks(2).map(|c| IntPoint::new(c[0].as_i64().unwrap(), c[1].as_i64().unwrap())).collect()
}
fn paths(v: &Value) -> Paths {
    v.as_array().unwrap().iter().map(path).collect()
}
/// Keluaran JS: Paths atau "E" (eksepsi).
fn harap(v: &Value) -> Result<Paths, ()> {
    if v.as_str() == Some("E") { Err(()) } else { Ok(paths(v)) }
}
fn pft(i: u64) -> PolyFillType {
    [PolyFillType::EvenOdd, PolyFillType::NonZero, PolyFillType::Positive, PolyFillType::Negative][i as usize]
}

#[derive(Default)]
struct Hitung {
    n: BTreeMap<&'static str, usize>,
    gagal: BTreeMap<&'static str, usize>,
    contoh: Vec<String>,
}
impl Hitung {
    fn cek(&mut self, op: &'static str, ok: bool, ket: impl FnOnce() -> String) {
        *self.n.entry(op).or_default() += 1;
        if !ok {
            *self.gagal.entry(op).or_default() += 1;
            if self.contoh.len() < 12 {
                self.contoh.push(ket());
            }
        }
    }
}

fn sama(r: &Result<Paths, cl::ClipperError>, h: &Result<Paths, ()>) -> bool {
    match (r, h) {
        (Ok(a), Ok(b)) => a == b,
        (Err(_), Err(_)) => true,
        _ => false,
    }
}
fn ringkas(r: &Result<Paths, cl::ClipperError>) -> String {
    match r {
        Ok(p) => format!("{} path, titik {:?}, awal {:?}", p.len(), p.iter().map(|q| q.len()).collect::<Vec<_>>(), p.first().and_then(|q| q.first())),
        Err(e) => format!("galat {e}"),
    }
}

#[test]
fn clipper_sama_dengan_js() {
    let d = umum::json("clipper/kasus.json");
    let mut h = Hitung::default();
    for k in d["kasus"].as_array().unwrap() {
        let id = k["id"].as_u64().unwrap();
        let kat = k["kat"].as_str().unwrap().to_string();
        let s = paths(&k["s"]);
        let c = paths(&k["c"]);
        let r = &k["r"];
        // boolean
        for b in r["b"].as_array().unwrap() {
            let (fs, fc) = (pft(b[0].as_u64().unwrap()), pft(b[1].as_u64().unwrap()));
            for (i, ct) in [ClipType::Intersection, ClipType::Union, ClipType::Difference, ClipType::Xor].into_iter().enumerate() {
                let got = cl::execute(ct, &s, &c, fs, fc);
                let exp = harap(&b[2][i]);
                h.cek("execute", sama(&got, &exp), || {
                    format!("#{id} {kat} {ct:?} {fs:?}/{fc:?}: rust {} ≠ js {:?}", ringkas(&got), exp.as_ref().map(|p| p.len()))
                });
            }
        }
        // simplify
        for (i, f) in [PolyFillType::NonZero, PolyFillType::EvenOdd].into_iter().enumerate() {
            let got = cl::simplify_polygons(&s, f);
            h.cek("simplify_polygons", sama(&got, &harap(&r["sp"][i])), || format!("#{id} {kat} simplify {f:?}: {}", ringkas(&got)));
        }
        let got = cl::simplify_polygon(&s[0], PolyFillType::NonZero);
        h.cek("simplify_polygon", sama(&got, &harap(&r["s1"])), || format!("#{id} {kat} simplify1: {}", ringkas(&got)));
        // clean
        for x in r["cl"].as_array().unwrap() {
            let dist = x[0].as_f64().unwrap();
            let got = cl::clean_polygons(&s, dist);
            h.cek("clean_polygons", got == paths(&x[1]), || format!("#{id} {kat} clean {dist}"));
        }
        // offset
        for x in r["of"].as_array().unwrap() {
            let jt = match x[0].as_str().unwrap() {
                "m" => JoinType::Miter,
                "r" => JoinType::Round,
                _ => JoinType::Square,
            };
            let et = match x[1].as_str().unwrap() {
                "cp" => EndType::ClosedPolygon,
                "cl" => EndType::ClosedLine,
                "ob" => EndType::OpenButt,
                "os" => EndType::OpenSquare,
                _ => EndType::OpenRound,
            };
            let (miter, arc, delta) = (x[2].as_f64().unwrap(), x[3].as_f64().unwrap(), x[4].as_f64().unwrap());
            let mut co = cl::ClipperOffset::new(miter, arc);
            co.add_paths(&s, jt, et);
            let got = co.execute(delta);
            h.cek("offset", sama(&got, &harap(&x[5])), || format!("#{id} {kat} offset {jt:?} {et:?} m{miter} a{arc} d{delta}: {}", ringkas(&got)));
        }
        // area / orientation / PIP
        for (i, p) in s.iter().enumerate() {
            let a = cl::area(p);
            let ea = r["a"][i].as_f64().unwrap();
            h.cek("area", a == ea, || format!("#{id} area {a} ≠ {ea}"));
            h.cek("orientation", cl::orientation(p) == (r["o"][i].as_u64() == Some(1)), || format!("#{id} orientation"));
        }
        for q in r["pip"].as_array().unwrap() {
            let pt = IntPoint::new(q[0].as_i64().unwrap(), q[1].as_i64().unwrap());
            let v = cl::point_in_polygon(pt, &s[0]);
            h.cek("point_in_polygon", v as i64 == q[2].as_i64().unwrap(), || format!("#{id} pip {pt:?} {v}"));
        }
        // Lighten
        for x in r["lt"].as_array().unwrap() {
            let t = x[0].as_f64().unwrap();
            h.cek("js_lighten", cl::js_lighten(&s[0], t) == path(&x[1]), || format!("#{id} {kat} lighten {t}"));
            h.cek("js_lighten_paths", cl::js_lighten_paths(&s, t) == paths(&x[2]), || format!("#{id} {kat} lighten paths {t}"));
        }
    }
    println!("jumlah kasus: {}", d["kasus"].as_array().unwrap().len());
    for (op, n) in &h.n {
        println!("  {op:<18} {n:>6} pemeriksaan, gagal {}", h.gagal.get(op).copied().unwrap_or(0));
    }
    assert!(h.gagal.is_empty(), "ketidaksamaan: {:?}\n{}", h.gagal, h.contoh.join("\n"));
}

/// Kinerja: offset poligon 5000 titik (round + miter) harus < 50 ms di build release.
#[test]
fn offset_5000_titik_cepat() {
    let n = 5000;
    let poly: Path = (0..n)
        .map(|i| {
            let t = i as f64 / n as f64 * std::f64::consts::TAU;
            let r = 100_000.0 + 8_000.0 * (7.0 * t).sin() + 3_000.0 * (23.0 * t).cos();
            IntPoint::new(50_000_000 + (r * t.cos()).round() as i64, 980_000_000 + (r * t.sin()).round() as i64)
        })
        .collect();
    for (jt, d) in [(JoinType::Round, 500.0), (JoinType::Miter, -750.0), (JoinType::Round, 2000.0)] {
        let t0 = std::time::Instant::now();
        let mut co = cl::ClipperOffset::new(2.5, 8.0);
        co.add_path(&poly, jt, EndType::ClosedPolygon);
        let r = co.execute(d).unwrap();
        let ms = t0.elapsed().as_secs_f64() * 1000.0;
        println!("offset 5000 titik {jt:?} d={d}: {ms:.1} ms, {} path / {} titik", r.len(), r.iter().map(|p| p.len()).sum::<usize>());
        assert!(!r.is_empty());
        if !cfg!(debug_assertions) {
            assert!(ms < 50.0, "terlalu lambat: {ms:.1} ms");
        }
    }
}
