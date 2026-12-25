//! Cara gali "Tarik jalur alat" (a31 schRun, schBnd, schRows, schCsv, schStr, schToTopo; a40 lantai blok tambang)
//! terhadap Pit Studio HTML 0.1.45 — kunci `data/jalur/jalur_k.json.gz` dari `data/jalur/ekspor_jalur.js`.
mod umum;
use ps_core::jalur::{self, Desain, Rentang, Setelan, Tugas};
use serde_json::{Value, json};

fn f(v: &Value) -> f64 {
    v.as_f64().unwrap_or(f64::NAN)
}
fn dekat(a: f64, b: f64) -> bool {
    a == b || (a - b).abs() <= 1e-9 * b.abs().max(1.0)
}
fn fnv(b: impl Iterator<Item = u8>) -> u64 {
    b.fold(0x811c9dc5u32, |h, x| (h ^ x as u32).wrapping_mul(0x01000193)) as u64
}
fn jum(a: impl Iterator<Item = f64>) -> f64 {
    a.filter(|v| !v.is_nan()).fold(0.0, |s, v| s + v)
}
fn i32s(a: impl Iterator<Item = Option<usize>>) -> u64 {
    fnv(a.flat_map(|v| v.map_or(-1i32, |v| v as i32).to_le_bytes()))
}

#[test]
fn jalur_gali_sama_dengan_html() {
    let kunci = umum::json("jalur/jalur_k.json");
    let mut pj = umum::json("proyek/k.pit.json");
    pj["rOn"] = false.into();
    let p = ps_core::pit_final::buat(&pj).unwrap();
    let topo_l = &ps_core::proyek_pit::isi(&pj).topo[0].l;
    let tz = |x: f64, y: f64| p.topo_z(x, y);
    let mut e = Vec::new();
    let mut lihat = [0; 2];
    for (nm, k) in kunci.as_object().unwrap() {
        let s = &k["set"];
        let g = |n: &str| s[n].as_f64().unwrap_or(0.0);
        let a = Setelan {
            bx: g("schbx"),
            by: g("schby"),
            h: g("schh2"),
            az: g("schaz"),
            tepi: g("schmg"),
            sg: g("schsg"),
            shift: g("schsd"),
            lereng: g("schlr"),
            off: k["off"].as_u64().unwrap_or(0) as usize,
            mulai: s["schdt"].as_str().and_then(|d| {
                let q: Vec<i64> = d.split('-').filter_map(|x| x.parse().ok()).collect();
                (q.len() == 3).then(|| ps_core::bentuk_blok::hari_dari(q[0], q[1], q[2]))
            }),
        };
        let t: Vec<Tugas> = serde_json::from_value(k["tugas"].clone()).unwrap();
        let bnd: Option<Vec<[f64; 2]>> = k["bnd"].as_array().map(|b| b.iter().map(|q| [f(&q[0]), f(&q[1])]).collect());
        let d = [Desain::dari_pit(&p)];
        let r = jalur::jalankan(&t, bnd.as_deref(), &a, &tz, &d).unwrap();
        let mut c = |n: &str, ok: bool, t: String| {
            if !ok {
                e.push(format!("{nm} {n}: {}", t.chars().take(300).collect::<String>()));
            }
        };
        c("grid", [r.g.nx as f64, r.g.ny as f64, r.g.s0, r.g.t0].iter().zip(k["grid"].as_array().unwrap()).all(|(a, b)| dekat(*a, f(b))), format!("{} {} vs {}", r.g.nx, r.g.ny, k["grid"]));
        c("np", r.np as u64 == k["np"].as_u64().unwrap(), format!("{} vs {}", r.np, k["np"]));
        c("vtot", dekat(r.vtot, f(&k["vtot"])), format!("{} vs {}", r.vtot, k["vtot"]));
        let kt = k["ts"].as_array().unwrap();
        c("n armada", kt.len() == r.ts.len(), format!("{}", r.ts.len()));
        for (s, b) in r.ts.iter().zip(kt) {
            let u = |v: Option<usize>| v.map_or(-1.0, |v| v as f64);
            let fb = |v: &Value| v.as_f64().unwrap_or(-1.0);
            let ok = b[0] == s.nm.as_str() && dekat(s.vol, f(&b[1])) && s.cells as f64 == f(&b[2]) && u(s.done) == fb(&b[3]) && dekat(s.cap, f(&b[4]));
            c("armada", ok, format!("{} {} {} {:?} {} vs {b}", s.nm, s.vol, s.cells, s.done, s.cap));
            if let Some(l) = b[5].as_array() {
                let ok = l.len() == s.rinci.len() && l.iter().zip(&s.rinci).all(|(b, a)| dekat(a.0, f(&b[0])) && u(a.1) == fb(&b[1]) && a.2 as f64 == f(&b[2]).max(0.0));
                c("rinci", ok, format!("{:?} vs {}", s.rinci, b[5]));
            }
        }
        c("first", i32s(r.first.iter().copied()) == k["first"].as_u64().unwrap(), String::new());
        for q in k["srf"].as_array().unwrap() {
            let z = r.permukaan(Some(f(&q[0]) as usize));
            let h = fnv(z.iter().flat_map(|v| v.to_le_bytes()));
            c("permukaan", h == q[1].as_u64().unwrap(), format!("jam {} jumlah {} vs {}", q[0], jum(z.iter().map(|v| *v as f64)), q[2]));
        }
        let vv = k["vv"].as_array().unwrap();
        c("vv", vv.len() == r.vv.len() && r.vv.iter().zip(vv).all(|(a, b)| dekat(a.iter().sum(), f(b))), String::new());
        c("lokasi", i32s(r.ps.iter().flatten().copied()) == k["ps"].as_u64().unwrap(), String::new());
        let hd: Vec<_> = r.hd.iter().filter(|r| r.iter().any(|h| h.is_some())).take(300).collect();
        let kh = k["hd"].as_array().unwrap();
        let ok = hd.len() == kh.len()
            && hd.iter().zip(kh).all(|(a, b)| {
                a.iter().zip(b.as_array().unwrap()).all(|(a, b)| match a {
                    None => b.is_null(),
                    Some(a) => !b.is_null() && [a.d, a.ct, a.need, a.f].iter().enumerate().all(|(i, x)| dekat(*x, f(&b[i]))),
                })
            });
        c("angkut", ok, format!("{} {:?} vs {}", hd.len(), hd.first(), k["hd"]));
        let rt = |u: &str| r.rentang(u, s["schhb"].as_f64().unwrap_or(10.0));
        for (u, q) in k["un"].as_object().unwrap() {
            let l: Vec<Rentang> = rt(u);
            let n = l.len();
            let mut j: Vec<Value> = l.iter().take(60).map(|r| json!([r.a, r.b, r.lab])).collect();
            if n > 60 {
                j.push(json!(n));
            }
            c(&format!("rentang {u}"), json!(j) == *q, format!("{} vs {q}", json!(j)));
        }
        let csv = r.csv(&rt("s"), &t);
        let kc = k["csv"].as_str().unwrap().trim_start_matches('\u{feff}');
        let beda = csv.lines().zip(kc.lines()).find(|(a, b)| a != b);
        c("csv", csv == kc, format!("{beda:?} {} vs {}", csv.len(), kc.len()));
        let sid = |s: &str, n: usize| {
            let b = s.split_once("\r\n").unwrap().1;
            format!("{}:{}", if n == 0 { b.len() } else { s.split("\r\n").count() }, fnv(b.bytes()))
        };
        let s1 = r.str(k["pk"].as_u64().unwrap() as usize, None, "");
        c("str 1", k["s1"] == sid(&s1, 0), format!("{} vs {} {:?}", sid(&s1, 0), k["s1"], s1.lines().nth(2)));
        let s2 = r.str(0, Some(&rt("d")), "");
        c("str semua", k["s2"] == sid(&s2, 1), format!("{} vs {} {:?}", sid(&s2, 1), k["s2"], s2.lines().nth(2)));
        let l = r.topografi(k["pt"].as_u64().unwrap() as usize, topo_l);
        // excavator, DT, dan DT di jalur angkut
        let ang = |v: &Value| v.as_array().unwrap().iter().map(f).collect::<Vec<f64>>();
        let sama = |a: &[f64], b: &Value| ang(b).len() == a.len() && a.iter().zip(ang(b)).all(|(a, b)| (a - b).abs() < 1e-5);
        for q in k["alat"].as_array().unwrap() {
            let jam = f(&q[0]) as usize;
            let l = r.letak(jam, &r.permukaan(Some(jam)), &t);
            for (i, b) in q[1].as_array().unwrap().iter().enumerate() {
                let a = l.iter().find(|a| a.armada == i);
                let ok = match a {
                    None => b.is_null(),
                    Some(a) => {
                        let s = |a: &[[f64; 4]], b: &Value| b.as_array().is_some_and(|b| a.len() == b.len() && a.iter().zip(b).all(|(a, b)| sama(a, b)));
                        dekat(a.l, f(&b["L"])) && s(&a.ex, &b["ex"]) && s(&a.dt, &b["tr"])
                    }
                };
                c("letak alat", ok, format!("jam {jam} {a:?} vs {b}"));
            }
            for d in q[2].as_array().unwrap() {
                let v = r.dt_angkut(jam, &l, &t, f(&d[0]), &tz);
                let b = d[1].as_array().unwrap();
                let ok = v.len() == b.len() && v.iter().zip(b).all(|(a, b)| sama(&[a.p[0], a.p[1], a.p[2], a.sudut, f64::from(u8::from(a.isi)), a.jungkit, a.l], b));
                c("DT jalur angkut", ok, format!("jam {jam} dtk {} {v:?} vs {}", d[0], d[1]));
            }
        }
        // a31 schPaint: alat hilang satu shift sesudah armadanya selesai, bukan pada jam selesainya
        for (ti, a) in r.ts.iter().enumerate() {
            let Some(d) = a.done.map(|d| d as usize) else { continue };
            for (jam, ada) in [(d, true), (d + r.jam as usize, true), (d + r.jam as usize + 1, false)] {
                if jam < r.np && (0..=jam).any(|q| r.ps[q][ti].is_some()) {
                    lihat[usize::from(ada)] += 1;
                    let l = r.letak(jam, &r.permukaan(Some(jam)), &t);
                    c("alat sesudah selesai", l.iter().any(|x| x.armada == ti) == ada, format!("armada {ti} selesai {d} jam {jam}"));
                }
            }
        }
        // kontur teras: tiap ruas & urutannya (posisi f32 three.js), label RL
        let o: Vec<f64> = k["O"].as_array().unwrap().iter().map(f).collect();
        for q in k["kontur"].as_array().unwrap() {
            let jam = f(&q[0]) as usize;
            let w = r.kontur(&r.permukaan(Some(jam)), s["schhb"].as_f64().unwrap_or(10.0));
            let sidik = |l: &[[[f64; 3]; 2]]| {
                let b = l.iter().flatten().flat_map(|p| [p[0] - o[0], p[2] + 0.35 - o[2], -(p[1] - o[1])]).flat_map(|v| (v as f32).to_le_bytes());
                [l.len() as u64 * 6, fnv(b)]
            };
            let g: Vec<[u64; 2]> = [&w.flitch, &w.bench].into_iter().filter(|l| !l.is_empty()).map(|l| sidik(l)).collect();
            let h: Vec<[u64; 2]> = q[1].as_array().unwrap().iter().map(|v| [v[1].as_u64().unwrap(), v[2].as_u64().unwrap()]).collect();
            c("kontur teras", g == h, format!("jam {jam} {g:?} vs {h:?}"));
            let lb = q[2].as_array().unwrap();
            let ok = lb.len() == w.label.len() && lb.iter().zip(&w.label).all(|(b, a)| b[0] == format!("RL {:.1}", a[2]).as_str() && (a[0] - f(&b[1])).abs() < 1e-6 && (a[1] - f(&b[2])).abs() < 1e-6);
            c("label RL kontur", ok, format!("jam {jam} {:?} vs {lb:?}", w.label));
        }
        let ki = &k["topo"];
        let n = l.iter().map(|g| g.len()).sum::<usize>();
        let (z, x) = (jum(l.iter().flatten().map(|q| q[2])), jum(l.iter().flatten().map(|q| q[0])));
        c("topografi baru", l.len() as f64 == f(&ki[0]) && n as f64 == f(&ki[1]) && dekat(z, f(&ki[2])) && dekat(x, f(&ki[3])), format!("{} {n} {z} {x} vs {ki}", l.len()));
    }
    assert!(lihat[0] > 0 && lihat[1] > 0, "skenario alat selesai tidak tersentuh {lihat:?}");
    assert!(e.is_empty(), "\n{}", e.join("\n"));
}

/// tampilan: topografi yang dipotong + kotak tergali = luas topografi semula; tinggi tidak berubah
#[test]
fn topografi_terpotong_tepat_di_kotak() {
    let t = Tugas { pts: vec![[20.0, 50.0, 0.0], [80.0, 58.0, 0.0]], fm: "depth".into(), fv: 6.0, nb: 3.0, ..Default::default() };
    let z = |x: f64, y: f64| 100.0 + 0.1 * x - 0.05 * y;
    for az in [90.0, 33.0] {
        let a = Setelan { bx: 4.0, by: 4.0, h: 2.0, az, tepi: 10.0, sg: 2.5, shift: 2.0, lereng: 0.0, off: 0, mulai: None };
        let r = jalur::jalankan(std::slice::from_ref(&t), None, &a, &z, &[]).unwrap();
        let q = |x: f64, y: f64| [x, y, z(x, y)];
        // segitiga besar menutupi seluruh grid, plus satu yang jauh di luar
        let tri = [[q(-100.0, -100.0), q(200.0, -100.0), q(200.0, 200.0)], [q(-100.0, -100.0), q(200.0, 200.0), q(-100.0, 200.0)], [q(900.0, 0.0), q(910.0, 0.0), q(910.0, 5.0)]];
        let gali: Vec<bool> = r.first.iter().map(|f| f.is_some()).collect();
        let n = gali.iter().filter(|g| **g).count() as f64;
        assert!(n > 20.0);
        let p = r.topo_terpotong(&gali, tri.into_iter());
        let luas = |p: &[[f64; 3]]| (0..p.len()).map(|i| p[i][0] * p[(i + 1) % p.len()][1] - p[(i + 1) % p.len()][0] * p[i][1]).sum::<f64>().abs() / 2.0;
        let tot: f64 = p.iter().map(|p| luas(p)).sum();
        assert!((tot - (90000.0 + 25.0 - n * 16.0)).abs() < 1e-6, "az {az}: {tot} vs {}", 90025.0 - n * 16.0);
        assert!(p.iter().flatten().all(|v| (v[2] - z(v[0], v[1])).abs() < 1e-9));
        // tidak ada potongan yang titik tengahnya di kotak tergali
        for p in &p {
            let c = p.iter().fold([0.0; 2], |a, v| [a[0] + v[0] / p.len() as f64, a[1] + v[1] / p.len() as f64]);
            assert!(!r.g.kotak(c[0], c[1]).is_some_and(|c| gali[c]), "potongan di kotak tergali");
        }
        assert_eq!(r.topo_terpotong(&vec![false; gali.len()], tri.into_iter()).len(), 3);
    }
}

#[test]
fn salinan_sejajar_bolak_balik() {
    let t = Tugas { nm: "Jalur 1".into(), pts: vec![[0.0, 0.0, 5.0], [100.0, 0.0, 6.0]], nb: 4.0, ..Default::default() };
    let s = jalur::sejajar(&t, 2, 1.0, 5.0);
    assert_eq!(s.iter().map(|t| (t.nm.as_str(), t.pts.clone())).collect::<Vec<_>>(), vec![("Jalur 1 +1", vec![[100.0, -20.0, 6.0], [0.0, -20.0, 5.0]]), ("Jalur 1 +2", vec![[0.0, -40.0, 5.0], [100.0, -40.0, 6.0]])]);
}
