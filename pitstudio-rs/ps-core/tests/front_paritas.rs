//! Paritas a12 "Front galian bulanan" (planRun / planAccept) vs Pit Studio HTML 0.1.45: volume, ring, jalan, akses, syarat, string.
//! Kunci: data/front/front.json.gz (perekam data/front/ekspor_front.js); pit dasar = string hasil Staging demo K.
//! `ONLY=nama` menjalankan satu skenario.
mod umum;
use ps_core::desain::front::{Drop, Front, Isian, Rangkaian, Runcing};
use serde_json::Value;

fn f(v: &Value) -> f64 {
    v.as_f64().unwrap_or(f64::NAN)
}
fn p2(v: &Value) -> [f64; 2] {
    [f(&v[0]), f(&v[1])]
}
fn p3s(v: &Value) -> Vec<[f64; 3]> {
    v.as_array().unwrap().iter().map(|p| [f(&p[0]), f(&p[1]), f(&p[2])]).collect()
}
fn sama(a: f64, b: f64) -> bool {
    a == b || (a.is_nan() && b.is_nan())
}

fn skenario(nm: &str, c: &Value, pj: &Value, e: &mut Vec<String>) {
    let t0 = std::time::Instant::now();
    let l: Vec<Vec<[f64; 3]>> = c["L"].as_array().unwrap().iter().map(p3s).collect();
    let p0 = ps_core::pit_final::staging(pj).unwrap();
    if p0.hasil.s.iter().map(|s| &s.pts).ne(l.iter()) {
        e.push(format!("{nm}: string pit dasar (staging)"));
    }
    let g = p0.surf.g.clone();
    if (g.nx, g.ny) != (c["dasar"]["nx"].as_u64().unwrap() as usize, c["dasar"]["ny"].as_u64().unwrap() as usize) {
        e.push(format!("{nm}: ukuran grid pit dasar"));
    }
    let mut r = Rangkaian::baru(pj, &l, g).unwrap();
    if r.dasar_vol != f(&c["dasar"]["vol"]) {
        e.push(format!("{nm}: volume dasar {} vs {}", r.dasar_vol, c["dasar"]["vol"]));
    }
    let titik = |v: &Value| match v.as_str() {
        Some("atas") => Some(p2(&c["hi"])),
        Some(_) => Some(p2(&c["lo"])),
        None if v.is_array() => Some(p2(v)),
        None => None,
    };
    r.sambung = titik(&c["pref"]);
    if c["wm"].is_object() {
        let (u, w) = (ps_core::desain::front::ukur_dinding(&l), &c["wm"]);
        if !sama(u.curam, f(&w["steep"])) || !sama(u.landai, f(&w["flat"])) || w["ns"] != u.n_curam || w["nf"] != u.n_landai {
            e.push(format!("{nm}: ukur dinding {u:?} vs {w}"));
        }
    }
    let runcing = c["rc"].as_array().map(|q| Runcing { a: f(&q[0]), izin: (f(&q[1]), f(&q[2])), b: f(&q[3]), n: f(&q[4]), kotak: f(&q[5]) != 0.0 });
    for (i, (m, h)) in c["bulan"].as_array().unwrap().iter().zip(c["bulan2"].as_array().unwrap()).enumerate() {
        let nm = format!("{nm}/{}", i + 1);
        let is = Isian { jaga_final: c["fin"] != 0, runcing, target: m["t"].as_f64().unwrap_or(0.0), toleransi: m["tol"].as_f64().unwrap_or(10.0), otomatis: m["auto"] == 1, beda_maks: c["epd"].as_str().unwrap().parse().unwrap_or(f64::NAN) };
        let fr: Vec<Front> = m["f"]
            .as_array()
            .unwrap()
            .iter()
            .map(|q| Front {
                ring: q["ring"].as_array().map_or(Vec::new(), |r| r.iter().map(p2).collect()),
                zb: f(&q["zb"]),
                porsi: f(&q["w"]),
                drop: (q["drop"] == 1).then(|| Drop { s: titik(&q["s"]), v: q["v"].is_array().then(|| p2(&q["v"])), lf: f(&q["lf"]) }),
            })
            .collect();
        let b = match r.hitung(pj, &fr, f(&m["zb"]), &is, &|_, _| {}) {
            Ok(b) => b,
            Err(x) => {
                if !h["err"].as_str().is_some_and(|s| s.contains(&x)) {
                    e.push(format!("{nm}: galat {x} vs {}", h["err"]));
                }
                return;
            }
        };
        if !h["err"].is_null() {
            e.push(format!("{nm}: HTML galat {}, native {}", h["err"], b.jumlah));
            return;
        }
        let mut cek = |apa: &str, a: f64, k: &Value| {
            if !sama(a, f(k)) {
                e.push(format!("{nm}: {apa} {a} vs {k}"));
            }
        };
        cek("jumlah", b.jumlah, &h["sum"]);
        cek("volume", b.vol, &h["vol"]);
        cek("zmin", b.zmin, &h["zmin"]);
        for (k, (x, y)) in b.fr.iter().zip(h["fr"].as_array().unwrap()).enumerate() {
            cek(&format!("front {k} v"), x.v, &y["v"]);
            cek(&format!("front {k} d"), x.d, &y["d"]);
            cek(&format!("front {k} zf"), x.zf, &y["zf"]);
            cek(&format!("front {k} luas"), x.luas, &y["area"]);
        }
        if let Some(q) = &b.cek {
            cek("jalan len", q.0, &h["rq"]["len"]);
            cek("jalan potong", q.1 as f64, &h["rq"]["n"]);
            cek("jalan g", q.2, &h["rq"]["g"]);
        }
        for (k, a) in b.akses.iter().flatten().enumerate() {
            let y = &h["acc"][k];
            if a.ok {
                cek(&format!("akses {k} len"), a.len, &y["len"]);
                cek(&format!("akses {k} g"), a.kemiringan, &y["gmax"]);
                cek(&format!("akses {k} timbunan"), a.timbunan, &y["fill"]);
                cek(&format!("akses {k} z0"), a.z0, &y["z0"]);
                if let Some(x) = &a.ruas {
                    for (n, v) in [("lenOld", x.lama), ("lenNew", x.baru), ("gOld", x.g_lama), ("gNew", x.g_baru), ("wOld", x.w_lama)] {
                        cek(&format!("akses {k} {n}"), v, &y["ax"][n]);
                    }
                }
            } else {
                cek(&format!("akses {k} celah"), a.celah, &y["gap"]);
            }
        }
        if b.fr.len() != h["fr"].as_array().unwrap().len() || b.akses.as_ref().map_or(0, |a| a.len()) != h["acc"].as_array().map_or(0, |a| a.len()) || b.cek.is_some() != (h["rq"]["n"].as_u64().unwrap_or(0) > 0) {
            e.push(format!("{nm}: jumlah front / akses / jalan"));
        }
        for (k, (x, y)) in b.fr.iter().zip(h["fr"].as_array().unwrap()).enumerate() {
            let w: Vec<&str> = y["warn"].as_array().unwrap().iter().map(|w| w.as_str().unwrap()).collect();
            if x.warn != w {
                e.push(format!("{nm}: front {k} peringatan\n   native {:?}\n   HTML   {w:?}", x.warn));
            }
            if !x.drop && (x.varian != y["variant"].as_str().unwrap_or("") || x.pushback != y["pushback"].as_bool().unwrap() || x.mentok != y["capped"].as_bool().unwrap()) {
                e.push(format!("{nm}: front {k} {} {} {} vs {} {} {}", x.varian, x.pushback, x.mentok, y["variant"], y["pushback"], y["capped"]));
            }
            if x.ring != y["ring"].as_array().unwrap().iter().map(p2).collect::<Vec<_>>() {
                e.push(format!("{nm}: front {k} ring"));
            }
        }
        for (k, a) in b.akses.iter().flatten().enumerate() {
            let y = &h["acc"][k];
            let jalur_beda = a.ok && a.lintasan != p3s(&y["path"]);
            let ujung_beda = !a.ok && (a.di.map(|p| p.to_vec()) != y["at"].is_array().then(|| y["at"].as_array().unwrap().iter().map(f).collect()) || a.dalam_front != y["inFront"].as_bool().unwrap());
            if a.ok != y["ok"].as_bool().unwrap() || jalur_beda || ujung_beda {
                e.push(format!("{nm}: akses {k} ok {} vs {} jalur {jalur_beda} ujung {ujung_beda}", a.ok, y["ok"]));
            }
        }
        let sy: Vec<(bool, &str, &str)> = b.syarat.iter().map(|c| (c.gagal, c.pesan.as_str(), c.saran.as_str())).collect();
        let hs: Vec<(bool, &str, &str)> = h["chk"].as_array().unwrap().iter().map(|c| (c["lvl"] == "bad", c["msg"].as_str().unwrap(), c["rec"].as_str().unwrap())).collect();
        if sy != hs {
            e.push(format!("{nm}: syarat\n   native {sy:?}\n   HTML   {hs:?}"));
        }
        match (&b.final_, &h["fin"]) {
            (Some(c), y) if !y.is_null() => {
                if [c.n as f64, c.luar as f64, c.dalam as f64, c.maks] != [f(&y["n"]), f(&y["out"]), f(&y["deep"]), f(&y["mx"])] {
                    e.push(format!("{nm}: cek final {c:?} vs {y}"));
                }
            }
            (a, y) if a.is_some() != !y.is_null() => e.push(format!("{nm}: cek final ada / tidak")),
            _ => {}
        }
        if b.ujung != (!h["rend"].is_null()).then(|| p2(&h["rend"])) {
            e.push(format!("{nm}: ujung jalan {:?} vs {}", b.ujung, h["rend"]));
        }
        let (s, hs) = (b.string(), h["S"].as_array().unwrap());
        let beda = s.iter().zip(hs).filter(|(a, h)| a.t != h["t"].as_str().unwrap() || a.z != f(&h["z"]) || a.pts != p3s(&h["p"])).count();
        if s.len() != hs.len() || beda > 0 {
            e.push(format!("{nm}: string {} vs {}, {beda} beda", s.len(), hs.len()));
        }
        if b.foot != h["foot"].as_array().unwrap().iter().map(|r| r.as_array().unwrap().iter().map(p2).collect::<Vec<_>>()).collect::<Vec<_>>() {
            e.push(format!("{nm}: tapak"));
        }
        eprintln!("{nm}: {} m³ · {} ms (HTML {} ms)", b.jumlah.round(), t0.elapsed().as_millis(), h["ms"]);
        if let Some(hs) = h["str"].as_str() {
            // .str satu bulan (planExport); tanggal di baris pertama diambil dari kunci
            let tgl = hs.lines().next().unwrap().split(',').nth(1).unwrap();
            let (_, t) = p0.bulan_str(pj, &r.bulan, &b, tgl, true, true).unwrap();
            // native juga menulis garis potong topografi (dan pemisah sesudahnya); .str bulanan HTML tidak memuatnya
            let mut day = false;
            let t: Vec<&str> = t.lines().filter(|x| { let d = std::mem::replace(&mut day, x.contains(", potong_topo,")); !(d || day) }).collect();
            let t = t.join("\n");
            if let Some((k, (x, y))) = t.lines().zip(hs.lines()).enumerate().find(|(_, (x, y))| x != y) {
                e.push(format!("{nm}: .str baris {k}: {x} vs {y} ({} vs {} baris)", t.lines().count(), hs.lines().count()));
            }
        }
        r.bulan.push(b);
    }
}

#[test]
fn front_bulanan_sama_dengan_html() {
    umum::kunci_baru();
    let d = std::env::var("KUNCI").map_or_else(|_| umum::json("front/front.json"), |p| {
        use std::io::Read;
        let mut s = String::new();
        flate2::read::GzDecoder::new(std::fs::File::open(p).unwrap()).read_to_string(&mut s).unwrap();
        serde_json::from_str(&s).unwrap()
    });
    let pj = &umum::json("stage/stg.pit.json");
    let only = std::env::var("ONLY").ok();
    let mut e = Vec::new();
    std::thread::scope(|sc| {
        let h: Vec<_> = d
            .as_object()
            .unwrap()
            .iter()
            .filter(|(n, _)| only.as_ref().is_none_or(|o| o.split(',').any(|x| x == *n)))
            .map(|(n, c)| {
                sc.spawn(move || {
                    let mut e = Vec::new();
                    skenario(n, c, pj, &mut e);
                    e
                })
            })
            .collect();
        for t in h {
            e.extend(t.join().unwrap());
        }
    });
    assert!(e.is_empty(), "{}", e.join("\n"));
}
