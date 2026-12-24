//! Paritas Layout peta a7 (`lyDraw` Pit Studio HTML 0.1.45): setiap perintah kanvas dibandingkan berurutan (jalur, warna, tebal,
//! putus-putus, teks, ukuran, perataan). Kunci `data/layout/layout.json.gz` (perekam `ekspor_layout.js`): bentuk awal tanpa pit,
//! pit final di A4 / A3 lanskap / potret dengan isian, skala bebas + geser, dan staging. Lebar huruf di kedua sisi = 0,5 / 0,55 × ukuran.
mod umum;
use ps_core::layout::*;
use ps_core::{catchment, catchment_poligon as cp, layout_lapis as lapis, pit_final, rainbow};
use serde_json::Value;
use std::sync::Arc;

fn f(v: &Value) -> f64 {
    v.as_f64().unwrap()
}
fn warna(t: &str) -> u32 {
    match t {
        "crest" => 0xc92a2a,
        "toe" => 0x1f6feb,
        "road" => 0xe8590c,
        "floor" => 0x2b8a3e,
        "ref" => 0x7048e8,
        _ => 0x868e96,
    }
}
fn css(c: Cat) -> String {
    let Cat(u, a) = c;
    if a == 1.0 { format!("#{u:06x}") } else { format!("rgba({}, {}, {}, {a})", u >> 16, u >> 8 & 255, u & 255) }
}
/// ringkasan jalur panjang seperti perekam
fn jalur_sama(j: &[Vec<[f64; 2]>], k: &Value) -> Result<(), String> {
    let n: usize = j.iter().map(Vec::len).sum();
    if n > 12 {
        let (mut a, mut b, mut c, mut i) = (0.0, 0.0, 0.0, 0);
        for p in j.iter().flatten() {
            let w = (i % 97 + 1) as f64;
            (a, b, c, i) = (a + p[0], b + p[1], c + (p[0] + p[1]) * w, i + 1);
        }
        let s = &k["s"];
        let ok = k["n"] == j.len() && k["p"] == n && (a - f(&s[0])).abs() < 0.01 && (b - f(&s[1])).abs() < 0.01 && (c - f(&s[2])).abs() < 0.2;
        return if ok { Ok(()) } else { Err(format!("{} jalur {n} titik {a:.3} {b:.3} {c:.3} ≠ {k}", j.len())) };
    }
    let ks = k.as_array().ok_or(format!("{n} titik ≠ {k}"))?;
    let ok = ks.len() == j.len() && ks.iter().zip(j).all(|(a, b)| a.as_array().unwrap().len() == b.len() && a.as_array().unwrap().iter().zip(b).all(|(p, q)| (f(&p[0]) - q[0]).abs() < 0.0011 && (f(&p[1]) - q[1]).abs() < 0.0011));
    if ok { Ok(()) } else { Err(format!("{j:?} ≠ {k}")) }
}
fn dekat(a: f64, k: &Value) -> bool {
    (a - f(k)).abs() < 0.0011
}
fn sama(o: &Op, k: &Value) -> Result<(), String> {
    let e = || Err(format!("{o:?} ≠ {k}").chars().take(600).collect());
    match (o, k[0].as_str().unwrap()) {
        (Op::Klip([x, y, w, h]), "c") => jalur_sama(&[vec![[*x, *y], [x + w, *y], [x + w, y + h], [*x, y + h], [*x, *y]]], &k[1]),
        (Op::Lepas, "r") => Ok(()),
        (Op::Isi { jalur, cat }, "f") if k[2] == css(*cat) || (k.get(3).is_some_and(|a| dekat(cat.1, a)) && k[2] == css(Cat(cat.0, 1.0))) => jalur_sama(jalur, &k[1]),
        (Op::Garis { jalur, cat, tebal, putus }, "s") => {
            let p = k[4].as_array().unwrap();
            if k[2] != css(*cat) || !dekat(*tebal, &k[3]) || p.len() != putus.len() || !putus.iter().zip(p).all(|(a, b)| dekat(*a, b)) {
                return e();
            }
            jalur_sama(jalur, &k[1])
        }
        (Op::Lingkar { c, r, cat, tebal }, "s") if k[1][0][0] == "arc" => {
            let a = &k[1][0];
            if dekat(c[0], &a[1]) && dekat(c[1], &a[2]) && dekat(*r, &a[3]) && k[2] == css(*cat) && dekat(*tebal, &k[3]) { Ok(()) } else { e() }
        }
        (Op::Cakram { c, r, cat }, "f") if k[1][0][0] == "arc" => {
            let a = &k[1][0];
            if dekat(c[0], &a[1]) && dekat(c[1], &a[2]) && dekat(*r, &a[3]) && k[2] == css(*cat) { Ok(()) } else { e() }
        }
        (Op::Raster { m, nx, ny, alfa, .. }, "i") => {
            if dekat(m[4], &k[1]) && dekat(m[5], &k[2]) && dekat(m[0] * *nx as f64, &k[3]) && dekat(m[3] * *ny as f64, &k[4]) && dekat(*alfa, &k[5]) && k[6] == *nx && k[7] == *ny && m[1] == 0.0 && m[2] == 0.0 { Ok(()) } else { e() }
        }
        (Op::Teks { s, p, sz, tebal, cat, rata, tegak, tengah, halo }, "t") => {
            let r = match rata {
                Rata::Kiri => ["left", "start"],
                Rata::Tengah => ["center"; 2],
                Rata::Kanan => ["right"; 2],
            };
            let hl = match (halo, k.get(10)) {
                (None, None) => true,
                (Some((c, w)), Some(h)) => h[0] == css(*c) && dekat(*w, &h[1]),
                _ => false,
            };
            let ok = hl && k[1] == s.as_str() && dekat(p[0], &k[2]) && dekat(p[1], &k[3]) && (k[4] == 1) == *tegak && dekat(*sz, &k[5]) && k[6] == *tebal && k[7] == css(*cat) && r.iter().any(|r| k[8] == *r) && (k[9] == "middle") == *tengah;
            if ok { Ok(()) } else { e() }
        }
        _ => e(),
    }
}

fn ke<const N: usize>(v: &Value) -> [f64; N] {
    std::array::from_fn(|i| f(&v[i]))
}
/// hasil Rainbow secukupnya untuk raster + legenda (angka dari HTML)
fn rainbow_dari(q: &Value) -> Option<rainbow::Hasil> {
    let g = |k: &str| f(&q[k]);
    let kelas = q.get("C")?.as_array()?.iter().map(|c| rainbow::Kelas { k: c[0].as_i64().unwrap(), n: 0, lo: 0.0, hi: 0.0, area: 0.0, vol: 0.0, rgb: ke::<3>(&c[1]).map(|v| v as u8) }).collect();
    let br = if q["cus"] == true { q["br"].as_array().unwrap().iter().filter_map(Value::as_f64).collect() } else { Vec::new() };
    Some(rainbow::Hasil { x0: g("x0"), y0: g("y0"), x1: g("x1"), y1: g("y1"), cell: g("cell"), nx: g("nx") as usize, ny: g("ny") as usize, lo: 0.0, hi: 0.0, zt: 0.0, k0: g("k0") as i64, k1: g("k1") as i64, kelas, vp: g("vp"), vn: g("vn"), ap: 0.0, an: 0.0, bb: ke::<4>(&q["bb"]).map(|v| v as i64), d: Vec::new(), br })
}
fn catch_dari(q: &Value) -> Option<(catchment::Hasil, Option<cp::Poligon>)> {
    let g = |k: &str| f(&q[k]);
    let warna = |c: &Value| catchment::PAL.iter().position(|p| c["col"] == format!("#{p:06x}")).unwrap();
    let c = q.get("C")?.as_array()?.iter().map(|c| catchment::Catch { k: if c["k"] == "titik" { catchment::Jenis::Titik } else { catchment::Jenis::Keluar }, nm: c["nm"].as_str().unwrap().into(), q: 0, dep: 0.0, n: 0, zlo: 0.0, xy: ke(&c["xy"]), area: f(&c["area"]), vol: 0.0, warna: warna(c) }).collect();
    let lines = q["lines"].as_array()?.iter().map(|l| catchment::Alur { a: f(&l["a"]), p: l["p"].as_array().unwrap().iter().map(|p| [f(&p[0]), f(&p[1]), 0.0]).collect() }).collect();
    let pg = q["pg"].is_object().then(|| cp::Poligon {
        v: q["pg"]["V"].as_array().unwrap().iter().map(ke).collect(),
        a: q["pg"]["A"].as_array().unwrap().iter().map(|a| cp::Arc { v: a["v"].as_array().unwrap().iter().map(|v| v.as_u64().unwrap() as usize).collect(), l: a["L"].as_i64().unwrap() as i32, r: a["R"].as_i64().unwrap() as i32 }).collect(),
    });
    Some((catchment::Hasil { lb: Vec::new(), x0: g("x0"), y0: g("y0"), x1: g("x1"), y1: g("y1"), cell: g("cell"), nx: g("nx") as usize, ny: g("ny") as usize, nv: 0, thr: 0.0, fill: 0.0, c, lines, area: 0.0, un: 0.0, ndep: 0, nshal: 0, putaran: 0 }, pg))
}

#[test]
fn layout_peta_sama_dengan_html() {
    let kunci = umum::json("layout/layout.json");
    let pk = umum::json("proyek/k.pit.json");
    let ps = umum::json("stage/stg.pit.json");
    let fin = Arc::new(pit_final::buat(&pk).unwrap());
    let stg = Arc::new(pit_final::staging(&ps).unwrap());
    let tr = |s: &'static str| s;
    let lebar = |s: &str, sz: f64, b: bool| s.encode_utf16().count() as f64 * sz * if b { 0.55 } else { 0.5 };
    let mut gagal = Vec::new();
    for r in kunci.as_array().unwrap() {
        let nm = r["nm"].as_str().unwrap();
        let (pj, pit, mode) = if r["pj"] == "k" { (&pk, &fin, Mode::Baru) } else { (&ps, &stg, Mode::Staging) };
        let b = Bahan::baru(pj, (nm != "bentuk_awal").then(|| pit.clone()), mode);
        let i = &r["isi"];
        let s = |k: &str| i[k].as_str().unwrap().to_string();
        let kertas = match i["lyp"].as_str().unwrap() {
            "A4L" => Kertas::A4L,
            "A4P" => Kertas::A4P,
            "A3L" => Kertas::A3L,
            _ => Kertas::A3P,
        };
        let u = Isian { kertas, judul: s("lyt"), subjudul: s("lys"), dibuat: s("lya"), diperiksa: s("lyc"), disetujui: s("lyd"), perusahaan: s("lyo"), nomor: s("lyn"), kontur: s("lyki").parse().unwrap(), label_rl: r["lbrl"] == true, tanggal: r["tgl"].as_str().unwrap().into() };
        let mut v = b.pas(kertas).unwrap();
        let geser = if nm == "k_A3L_skala" { [35.0, -20.0] } else { [0.0; 2] };
        assert!((v.cx + geser[0] - f(&r["cx"])).abs() < 0.0011 && (v.cy + geser[1] - f(&r["cy"])).abs() < 0.0011 && v.s == f(&r["S"]), "{nm}: pandangan {v:?}");
        (v.cx, v.cy) = (v.cx + geser[0], v.cy + geser[1]);
        if let Ok(q) = s("lyk").parse() {
            v.s = q;
        }
        // garis satu titik (moveTo tanpa lineTo) tidak terlihat di kanvas
        let mut ks: Vec<&Value> = r["ops"].as_array().unwrap().iter().filter(|k| !(k[0] == "s" && k[1].as_array().is_some_and(|j| j.len() == 1 && j[0].as_array().unwrap().len() == 1))).collect();
        let (rb, ct) = (rainbow_dari(&r["rb"]), catch_dari(&r["ct"]));
        let nama = ["nmA", "nmB"].map(|q| r["rb"][q].as_str().unwrap_or_default());
        let step = r["rb"]["step"].as_f64().unwrap_or(0.0);
        let leg = rb.as_ref().map(|r| lapis::LegRainbow { r, step, nama });
        let ct_r = ct.as_ref().map(|c| &c.0);
        let lg = |o: &mut Vec<Op>, a: &Alat, x: f64, y: f64, f: f64, w: f64| lapis::legenda(o, a, leg.as_ref(), ct_r, x, y, f, w);
        let alat = Alat { warna: &warna, lebar: &lebar, tr: &tr, latar: &[], legenda: Some(&lg) };
        let mut o = gambar(&b, &u, Some(v), &alat);
        let (p, fk) = (Peta::baru(kertas, v), kertas.ukuran()[0] / 1754.0);
        if let Some(h) = &rb {
            lapis::rainbow_peta(&mut o, &p, fk, h, Default::default(), f(&r["rb"]["op"]));
        }
        if let Some((h, pg)) = &ct {
            let n0 = o.len() + 1;
            lapis::catchment_peta(&mut o, &alat, &p, fk, h, Default::default(), f(&r["ct"]["op"]), pg.as_ref(), true);
            if pg.is_some() {
                // isian poligon: native vektor (satu per catchment + garis batas), HTML raster → luas tergambar = luas catchment
                for (c, q) in h.c.iter().zip(o.drain(n0..n0 + h.c.len() + 1)) {
                    let Op::Isi { jalur, .. } = q else { panic!("bukan isian") };
                    let a: f64 = jalur.iter().map(|r| r.windows(2).map(|w| w[1][0] * w[0][1] - w[0][0] * w[1][1]).sum::<f64>() / 2.0).sum();
                    assert!((a / p.k / p.k - c.area).abs() < 1.0, "{}: {} ≠ {}", c.nm, a / p.k / p.k, c.area);
                }
                ks.retain(|k| k[0] != "i");
                let j = ks.windows(2).rposition(|w| w[0][0] == "r" && w[1][0] == "c").unwrap(); // restore + save sebelum label
                ks.drain(j..j + 2);
            }
        }
        // Rainbow → Ekspor PNG; kartu legenda HTML bersudut bulat (jalurnya tidak direkam) dan garis judul bingkai lebar 1
        if let Some(l) = &leg {
            let (_, _, p) = lapis::rainbow_lembar(&alat, l, &[]);
            let kp: Vec<&Value> = r["png"].as_array().unwrap().iter().collect();
            let kartu = |k: &Value| k[1].as_array().is_some_and(Vec::is_empty);
            let beda: Vec<String> = p.iter().zip(&kp).filter(|(_, k)| !kartu(k)).filter_map(|(a, k)| sama(a, k).err()).collect();
            if !beda.is_empty() || p.len() != kp.len() {
                gagal.push(format!("{nm} PNG: {} / {} perintah, {} beda\n{}", p.len(), kp.len(), beda.len(), beda.into_iter().take(4).collect::<Vec<_>>().join("\n")));
            }
        }
        println!("{nm}: {} perintah (HTML {})", o.len(), ks.len());
        let salah: Vec<String> = o.iter().zip(&ks).enumerate().filter_map(|(i, (a, k))| sama(a, k).err().map(|e| format!("{nm} #{i}: {e}"))).collect();
        if !salah.is_empty() || o.len() != ks.len() {
            gagal.push(format!("{nm}: {} beda dari {}\n{}", salah.len(), ks.len(), salah.into_iter().take(4).collect::<Vec<_>>().join("\n")));
        }
    }
    assert!(gagal.is_empty(), "{}", gagal.join("\n"));
}
