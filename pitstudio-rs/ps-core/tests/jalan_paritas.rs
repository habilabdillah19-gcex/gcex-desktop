//! Paritas jalan tambang (tahap 9) terhadap Pit Studio HTML 0.1.39.
//! Kunci: `data/jalan/jalan_k.json` dibuat `data/jalan/ekspor_jalan.js` (runNew dengan rOn=true pada demo K).
//! Tiap panggilan downRamp / benchStep yang direkam diulang dengan masukan HTML yang sama, keluaran dicocokkan persis
//! (koordinat bit-per-bit, path Clipper, keadaan objek jalan `rm`, peringatan). Lalu genUp utuh (dua putaran a92:
//! jalan bersudut lalu bulat RDTMP) dari project: jejak tiap langkah + bench akhir sesudah regrade & taji.
mod umum;
use ps_core::clipper::{IntPoint, Paths};
use ps_core::desain::jalan::{self, Bendera, KeluarBs, Ramp, Road};
use ps_core::desain::{Konteks, Sudut};
use serde_json::{Value, json};

fn f(v: &Value) -> f64 {
    match v {
        Value::Number(n) => n.as_f64().unwrap(),
        Value::String(s) => s.parse().unwrap_or(f64::NAN),
        _ => f64::NAN,
    }
}
fn p2(v: &Value) -> Option<[f64; 2]> {
    v.as_array().map(|a| [f(&a[0]), f(&a[1])])
}
fn paths(v: &Value) -> Paths {
    v.as_array().map(|a| a.iter().map(|r| r.as_array().unwrap().iter().map(|q| IntPoint { x: q[0].as_i64().unwrap(), y: q[1].as_i64().unwrap() }).collect()).collect()).unwrap_or_default()
}
fn pts3(v: &Value) -> Vec<[f64; 3]> {
    v.as_array().unwrap().iter().map(|q| [f(&q[0]), f(&q[1]), f(&q[2])]).collect()
}
fn roads(v: &Value) -> Vec<Road> {
    v.as_array().unwrap().iter().map(|r| Road { inn: pts3(&r["in"]), out: pts3(&r["out"]), tag: r["tag"].as_str().map(str::to_string), fin: b(&r["fin"]) , landing: b(&r["landing"])}).collect()
}
fn b(v: &Value) -> bool {
    v.as_bool().unwrap_or(false)
}
fn ramp(v: &Value) -> Ramp {
    let opt_paths = |x: &Value| if x.is_null() { None } else { Some(paths(x)) };
    Ramp {
        sbs: Vec::new(),
        ai: v["ai"].as_u64().unwrap_or(0) as usize,
        ex: v["ex"].as_u64().unwrap_or(0) as usize,
        z0: f(&v["z0"]),
        nm: v["nm"].as_str().unwrap().into(),
        pt: p2(&v["pt"]),
        strike: p2(&v["strike"]),
        dir: f(&v["dir"]),
        sb_end: b(&v["sbEnd"]),
        on: b(&v["on"]),
        auto_lip: b(&v["autoLip"]),
        z_e: f(&v["zE"]),
        act: b(&v["act"]),
        first: v["first"].as_bool(),
        free: b(&v["free"]),
        p0: p2(&v["p0"]),
        v: p2(&v["v"]),
        zs: f(&v["zs"]),
        done: b(&v["done"]),
        straight: b(&v["straight"]),
        spur: b(&v["spur"]),
        zmin_r: v["zminR"].as_f64().unwrap_or(f64::NAN),
        zmax_r: v["zmaxR"].as_f64().unwrap_or(f64::NAN),
        pref: None,
        run: f(&v["run"]),
        ref_: p2(&v["ref"]),
        band_all: opt_paths(&v["bandAll"]),
        miss: 0.0,
        adopt_fin: f64::NAN,
        dv: None,
        to_fin: false,
        band: opt_paths(&v["band"]),
        pt2: v["pt2"].as_array().map(|a| a.iter().map(f).collect()),
        sb_prev: b(&v["sbPrev"]),
        sb_o: p2(&v["sbO"]),
        sb_v: p2(&v["sbV"]),
        ended: b(&v["ended"]),
        exit: v["exit"].as_array().map(|a| [f(&a[0]), f(&a[1]), f(&a[2])]),
        z_top0: f(&v["zTop0"]),
        lip: v["lip"].as_array().map(|a| [f(&a[0]), f(&a[1]), f(&a[2])]),
        legs: v["_legs"].as_u64().map(|x| x as usize),
        sbp: v["_sbp"].as_array().map(|_| pts3(&v["_sbp"])),
        alt: v["_alt"].as_i64().map(|x| x as i32),
        joined: f(&v["joined"]),
    }
}
fn same(a: f64, b: f64) -> bool {
    a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan())
}
fn same_opt<const N: usize>(a: &Option<[f64; N]>, b: &Option<[f64; N]>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(x), Some(y)) => x.iter().zip(y).all(|(p, q)| same(*p, *q)),
        _ => false,
    }
}
fn same_pts(a: &[[f64; 3]], b: &[[f64; 3]]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(p, q)| p.iter().zip(q).all(|(x, y)| same(*x, *y)))
}
fn beda_roads(a: &[Road], h: &[Road]) -> Option<String> {
    if a.len() != h.len() {
        return Some(format!("jumlah jalan {} vs html {}", a.len(), h.len()));
    }
    for (i, (x, y)) in a.iter().zip(h).enumerate() {
        if x.tag != y.tag {
            return Some(format!("jalan#{i} tag"));
        }
        if !same_pts(&x.inn, &y.inn) || !same_pts(&x.out, &y.out) {
            return Some(format!("jalan#{i} titik beda (n {} vs {})", x.inn.len(), y.inn.len()));
        }
    }
    None
}
/// selisih keadaan objek jalan (kunci yang diport)
fn beda_ramp(a: &Ramp, h: &Ramp) -> Vec<&'static str> {
    let mut e = Vec::new();
    if !same_opt(&a.pt, &h.pt) {
        e.push("pt");
    }
    if a.pt2.as_ref().map(|v| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>()) != h.pt2.as_ref().map(|v| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>()) {
        e.push("pt2");
    }
    if !same(a.dir, h.dir) {
        e.push("dir");
    }
    if a.act != h.act || a.ended != h.ended || a.first != h.first || a.sb_prev != h.sb_prev {
        e.push("act/ended/first/sbPrev");
    }
    if !same(a.run, h.run) {
        e.push("run");
    }
    if !same_opt(&a.ref_, &h.ref_) {
        e.push("ref");
    }
    if a.band_all != h.band_all {
        e.push("bandAll");
    }
    if a.band != h.band {
        e.push("band");
    }
    if !same_opt(&a.sb_o, &h.sb_o) || !same_opt(&a.sb_v, &h.sb_v) {
        e.push("sbO/sbV");
    }
    if !same_opt(&a.exit, &h.exit) || !same_opt(&a.lip, &h.lip) || !same(a.z_top0, h.z_top0) {
        e.push("exit/lip/zTop0");
    }
    if a.legs != h.legs || a.sbp.as_deref().map(|v| same_pts(v, h.sbp.as_deref().unwrap_or(&[]))) == Some(false) {
        e.push("_legs/_sbp");
    }
    if !same_opt(&a.strike, &h.strike) || !same(a.z0, h.z0) || !same(a.z_e, h.z_e) {
e.push("strike/z0/zE");
    }
    if a.free != h.free || a.straight != h.straight || a.done != h.done || !same_opt(&a.p0, &h.p0) || !same_opt(&a.v, &h.v) || !same(a.zs, h.zs) {
        e.push("free/straight/done/p0/v/zs");
    }
    e
}
fn bendera(v: &Value) -> Bendera {
    Bendera { cor: if v["cor"].as_str() == Some("round") { Sudut::Round } else { Sudut::Miter }, rdtmp: b(&v["rdtmp"]), rdinw: b(&v["rdinw"]) }
}
fn warn(v: &Value) -> Vec<String> {
    v.as_array().unwrap().iter().map(|x| x.as_str().unwrap().to_string()).collect()
}

/// project skenario (pengubah sama dengan ekspor_jalan.js)
fn konteks(nm: &str) -> Konteks {
    let mut pj = umum::json("proyek/k.pit.json");
    match nm {
        "k_jalan_bulat" => pj["cor"] = json!("round"),
        "k_jalan_balik" => pj["dir"] = json!("-1"),
        "k_jalan_lebar" => {
            pj["prm"]["rW"] = json!("16");
            pj["prm"]["rG"] = json!("8");
            pj["rR"] = json!("20");
            pj["rL"] = json!("0");
        }
        "k_jalan_poligon" => {
            pj["ovr"] = json!([]);
            let c = [500900.0f64, 9100600.0];
            let mut s = Vec::new();
            for i in 0..7 {
                let t = i as f64 / 7.0 * 2.0 * std::f64::consts::PI;
                s.push(json!([c[0] + 90.0 * ps_core::desain::js_cos(t) + if i % 2 == 1 { 15.0 } else { 0.0 }, c[1] + 60.0 * ps_core::desain::js_sin(t)]));
            }
            pj["base"] = json!({"kind":"poly","src":s,"z":250,"mode":"bot","extra":[]});
        }
        "k_jalan_tanpa_topo" => {
            pj["topo"] = json!([]);
            pj["pss"] = json!("0");
        }
        // set kedua (data/jalan/jalan2_k.json, SKEN2 di ekspor_jalan.js)
        "k_tarik" => {
            pj["base"]["rs"] = json!([500700, 9100430]);
            pj["base"]["rv"] = json!([30, -5]);
        }
        "k_rx" => pj["base"]["rx"] = json!([{"rs":[501040,9100690],"rv":[-20,-12]}]),
        "k_rx_flip" => pj["base"]["rx"] = json!([{"rs":[501040,9100690],"rv":[-20,-12],"flip":true}]),
        "k_rx2" => pj["base"]["rx"] = json!([{"rs":[501040,9100690],"rv":[-20,-12]},{"rs":[500850,9100640],"rv":[25,10]}]),
        "k_gabung" | "k_gabung_b" => {
            let src = pj["base"]["src"].clone();
            let (a, b) = ([src[0][0].as_f64().unwrap(), src[0][1].as_f64().unwrap()], [src[4][0].as_f64().unwrap(), src[4][1].as_f64().unwrap()]);
            let rv = if nm == "k_gabung" { [b[0] - a[0], b[1] - a[1]] } else { [a[0] - b[0], a[1] - b[1]] };
            pj["base"]["rx"] = json!([{"rs": a, "rv": rv}]);
        }
        // set ketiga (data/jalan/jalan3_k.json, SKEN3): pola lurus bebas
        "k_free_tarik" | "k_free_rx" => {
            pj["base"]["rs"] = json!([500700, 9100430]);
            pj["base"]["rv"] = json!([30, -5]);
            if nm == "k_free_rx" {
                pj["base"]["rx"] = json!([{"rs":[501040,9100690],"rv":[-20,-12]}]);
            }
        }
        _ => {}
    }
    let mut k = Konteks::dari_pit(&pj).expect("konteks");
    if nm == "k_spiral" {
        k.rpat = "spiral".into();
    }
    if nm.starts_with("k_free") {
        k.rpat = "free".into();
    }
    // cache topoMask / topoAbove HTML dihitung sekali per sesi (skenario pertama, sudut tajam)
    k.sudut_cache = Sudut::Miter;
    k
}
/// jalan_k (demo K & turunan) + jalan2_k (tahap 9e: tarikan rs/rv, rx, spiral, jalan bertemu)
fn kunci() -> Value {
    // debug: JALAN_DBG=<berkas.json> → hanya kunci itu (log per panggilan lengkap, tidak di-commit)
    if let Ok(p) = std::env::var("JALAN_DBG") {
        return serde_json::from_slice(&std::fs::read(p).unwrap()).unwrap();
    }
    let mut d = umum::json("jalan/jalan_k.json");
    for f in ["jalan/jalan2_k.json", "jalan/jalan3_k.json"] {
        for (k, v) in umum::json(f).as_object().unwrap() {
            d[k] = v.clone();
        }
    }
    d
}
fn skenario(d: &Value) -> Vec<String> {
    d.as_object().unwrap().keys().cloned().collect()
}

/// bandingkan keluaran benchStep dengan rekaman
fn cek_bs(x: &KeluarBs, r: &Value) -> Vec<String> {
    let mut e = Vec::new();
    if x.stop != r["stop"].as_str() {
        e.push(format!("stop {:?} vs {:?}", x.stop, r["stop"]));
    }
    if x.warn != warn(&r["warn"]) {
        e.push(format!("warn {:?} vs {:?}", x.warn, r["warn"]));
    }
    if !r["ramps"].is_null() {
        let hr: Vec<Ramp> = r["ramps"].as_array().unwrap().iter().map(ramp).collect();
        if hr.len() != x.ramps.len() {
            e.push("jumlah ramps".into());
        }
        for (a, h) in x.ramps.iter().zip(&hr) {
            let d = beda_ramp(a, h);
            if !d.is_empty() {
                e.push(format!("rm {d:?}"));
            }
        }
    }
    match (&x.bench, r["bench"].is_null()) {
        (None, true) => {}
        (Some((zt, zc, toe, crest, berm, aa, rd)), false) => {
            let h = &r["bench"];
            if !same(*zt, f(&h["zt"])) || !same(*zc, f(&h["zc"])) || Some(*berm) != h["berm"].as_bool() || !same(*aa, f(&h["A"])) {
                e.push("bench atribut".into());
            }
            if *toe != paths(&h["toe"]) {
                e.push("toe".into());
            }
            if *crest != paths(&h["crest"]) {
                e.push("crest".into());
            }
            if let Some(d) = beda_roads(rd, &roads(&h["roads"])) {
                e.push(format!("roads: {d}"));
            }
        }
        _ => e.push("ada/tidak bench".into()),
    }
    match (&x.next, r["next"].is_null()) {
        (None, true) => {}
        (Some((p, z, _k)), false) => {
            if *p != paths(&r["next"]["P"]) || !same(*z, f(&r["next"]["z"])) {
                e.push("next".into());
            }
        }
        _ => e.push("ada/tidak next".into()),
    }
    e
}

#[test]
fn down_ramp_per_panggilan() {
    let d = kunci();
    let mut e = Vec::new();
    let (mut n, mut nd) = (0, 0);
    for nm in skenario(&d) {
    let k = konteks(&nm);
    let lg = &d[&nm]["log"];
    for (i, x) in lg.as_array().unwrap().iter().enumerate() {
        if x["k"] != "dr" {
            continue;
        }
        n += 1;
        if !b(&x["up"]) {
            nd += 1;
        }
        let p = &x["p"];
        let prm = [f(&p["H"]), f(&p["A"]), f(&p["B"]), f(&p["N"]), f(&p["a"])];
        let oo = if x["oo"].is_null() { None } else { Some((f(&x["oo"]["zref"]), b(&x["oo"]["inward"]))) };
        let zig = x["mode"] == "zig";
        let r = jalan::uji_down_ramp(&k, bendera(&x["f"]), &paths(&x["P"]), &ramp(&x["rm"]), prm, zig, f(&x["z"]), f(&x["z0"]), b(&x["up"]), oo);
        let h = &x["r"];
        match r {
            Err(m) => e.push(format!("{nm} log#{i} RL {}: galat {m}", x["z"])),
            Ok((add, rd, w, rm)) => {
                let mut d: Vec<String> = Vec::new();
                if add != paths(&h["add"]) {
                    d.push(format!("add ({} vs {})", add.len(), h["add"].as_array().unwrap().len()));
                }
                if let Some(s) = beda_roads(&rd, &roads(&h["roads"])) {
                    d.push(s);
                }
                if w != warn(&h["warn"]) {
                    d.push(format!("warn {w:?} vs {:?}", h["warn"]));
                }
                let br = beda_ramp(&rm, &ramp(&h["rm"]));
                if !br.is_empty() {
                    d.push(format!("rm {br:?}"));
                }
                if !d.is_empty() {
                    e.push(format!("{nm} log#{i} RL {} rdtmp {}: {d:?}", x["z"], x["f"]["rdtmp"]));
                }
            }
        }
    }
    }
    assert!(n >= 50 && nd >= 100, "rekaman downRamp terlalu sedikit ({n}, turun {nd})");
    assert!(e.is_empty(), "{} dari {n} panggilan beda:\n{}", e.len(), e.iter().take(12).cloned().collect::<Vec<_>>().join("\n"));
}

#[test]
fn bench_step_per_panggilan() {
    let d = kunci();
    let mut e = Vec::new();
    let mut n = 0;
    for nm in skenario(&d) {
    let k = konteks(&nm);
    let lg = &d[&nm]["log"];
    for (i, x) in lg.as_array().unwrap().iter().enumerate() {
        if x["k"] != "bs" || !b(&x["st"]["up"]) {
            continue;
        }
        n += 1;
        let st = &x["st"];
        let rs: Vec<Ramp> = x["ramps"].as_array().unwrap().iter().map(ramp).collect();
        let kk = if st["K"].is_null() { None } else { Some(paths(&st["K"])) };
        match jalan::uji_bench_step(&k, bendera(&x["f"]), true, f(&st["z"]), &paths(&st["P"]), kk.as_ref(), &rs, f(&x["o"]["zref"])) {
            Err(m) => e.push(format!("{nm} log#{i}: galat {m}")),
            Ok(o) => {
                let d = cek_bs(&o, &x["r"]);
                if !d.is_empty() {
                    e.push(format!("{nm} log#{i} RL {} rdtmp {}: {d:?}", st["z"], x["f"]["rdtmp"]));
                }
            }
        }
    }
    }
    assert!(n >= 50, "rekaman benchStep naik terlalu sedikit ({n})");
    assert!(e.is_empty(), "{} dari {n} panggilan beda:\n{}", e.len(), e.iter().take(12).cloned().collect::<Vec<_>>().join("\n"));
}

#[test]
fn gen_up_dua_putaran() {
    let d = kunci();
    let mut gagal = Vec::new();
    for nm in skenario(&d) {
        if b(&d[&nm]["ringkas"]) {
            continue; // kunci ringkas (set kedua): per langkah diuji dengan kunci lengkap lokal (JALAN_DBG)
        }
    let k = konteks(&nm);
    let a = d[&nm]["log"].as_array().unwrap();
    // putaran a92: r1 bersudut (rdtmp false) lalu r2 bulat (rdtmp true); rekaman bs dengan nramps 1 sebelum `gu` pertama
    let gu = a.iter().position(|x| x["k"] == "gu").unwrap();
    // a92 hanya aktif pada mode bersudut dan bila putaran pertama tidak bersih (ada rekaman rdtmp)
    let ada_r2 = a[..gu].iter().any(|x| x["k"] == "bs" && b(&x["f"]["rdtmp"]));
    let shfb = &a[gu]["shfb"];
    let pilih_r2 = ada_r2 && f(&shfb["s2"]) < f(&shfb["s1"]);
    for rdtmp in [false, true] {
        if rdtmp && !ada_r2 {
            continue;
        }
        let hs: Vec<&Value> = a[..gu].iter().filter(|x| x["k"] == "bs" && b(&x["f"]["rdtmp"]) == rdtmp).collect();
        let mut jj: Vec<KeluarBs> = Vec::new();
        let r = jalan::uji_gen_up(&k, Bendera { cor: k.corner, rdtmp, rdinw: false }, &mut |x| {
            jj.push(KeluarBs { stop: x.stop, warn: x.warn.clone(), ramps: x.ramps.clone(), bench: x.bench.clone(), next: x.next.clone() })
        })
        .expect("genUp");
        let mut e = Vec::new();
        if jj.len() != hs.len() {
            e.push(format!("jumlah langkah {} vs html {}", jj.len(), hs.len()));
        }
        for (i, (x, h)) in jj.iter().zip(&hs).enumerate() {
            let d = cek_bs(x, &h["r"]);
            if !d.is_empty() {
                e.push(format!("langkah #{i}: {d:?}"));
            }
        }
        if rdtmp == pilih_r2 {
            // hasil genUp (sesudah regrade, taji & pemoles a27) = putaran yang dipilih a92 (r2 hanya bila s2 < s1)
            let h = &a[gu];
            let hb = h["B"].as_array().unwrap();
            if hb.len() != r.0.len() {
                e.push(format!("jumlah B {} vs {}", r.0.len(), hb.len()));
            }
            for (i, (x, y)) in r.0.iter().zip(hb).enumerate() {
                if x.2 != paths(&y["toe"]) || x.3 != paths(&y["crest"]) {
                    e.push(format!("B#{i} toe/crest"));
                }
                if let Some(d) = beda_roads(&x.6, &roads(&y["roads"])) {
                    e.push(format!("B#{i} roads: {d}"));
                }
            }
            // array warn HTML direkam berupa referensi: runNew menambah pesan rampInward sesudahnya → bandingkan awalan
            let hw = warn(&h["warn"]);
            if hw.len() < r.1.len() || r.1[..] != hw[..r.1.len()] {
                e.push(format!("warn {:?} vs {:?}", r.1, h["warn"]));
            }
        }
        if !e.is_empty() {
            gagal.push(format!("{nm} genUp rdtmp={rdtmp}: {} beda:\n{}", e.len(), e.iter().take(6).cloned().collect::<Vec<_>>().join("\n")));
        }
    }
    }
    assert!(gagal.is_empty(), "{}", gagal.join("\n"));
}

// ---------------------------------------------------------------- 9b: benchStrings dengan jalan (bstr_k.json)

/// tingkat rantai benchStrings dari kunci yang dipadatkan (ekspor_bstr.js): dasar penuh, tingkat lain {beda:[[i,s]]}
fn tingkat(lv: &Value) -> Vec<(&'static str, Vec<Value>)> {
    let dasar = lv["dasar"].as_array().unwrap().clone();
    let mut o = vec![("dasar", dasar.clone())];
    let mut cur = dasar.clone();
    for k in ["sm", "dw", "dwf", "djf", "akhir"] {
        for e in lv[k]["beda"].as_array().unwrap() {
            let i = e[0].as_u64().unwrap() as usize;
            let mut s = e[1].clone();
            if s["pts0"].as_str() == Some("=") {
                s["pts0"] = dasar[i]["pts"].clone();
            }
            cur[i] = s;
        }
        o.push((k, cur.clone()));
    }
    o
}
fn beda_str(a: &[jalan::StrUji], h: &[Value]) -> Option<String> {
    if a.len() != h.len() {
        let ta: Vec<String> = a.iter().map(|s| format!("{}{}", s.t, s.z)).collect();
        let th: Vec<String> = h.iter().map(|s| format!("{}{}", s["t"].as_str().unwrap(), f(&s["z"]))).collect();
        return Some(format!("jumlah {} vs {}\n  rust {:?}\n  html {:?}", a.len(), h.len(), ta, th));
    }
    for (i, (x, y)) in a.iter().zip(h).enumerate() {
        let mut e = Vec::new();
        if x.t != y["t"].as_str().unwrap() || !same(x.z, f(&y["z"])) {
            e.push(format!("t/z {} {} vs {} {}", x.t, x.z, y["t"], y["z"]));
        }
        let hp = pts3(&y["pts"]);
        if !same_pts(&x.pts, &hp) {
            let j = x.pts.iter().zip(&hp).position(|(p, q)| p.iter().zip(q).any(|(u, v)| !same(*u, *v)));
            e.push(format!("pts n{} vs n{} pertama beda #{j:?}: {:?} vs {:?}", x.pts.len(), hp.len(), j.map(|j| x.pts[j]), j.map(|j| hp[j])));
        }
        let h0 = if y["pts0"].is_null() { None } else { Some(pts3(&y["pts0"])) };
        if x.pts0.as_ref().map(|p| h0.as_ref().is_some_and(|q| same_pts(p, q))).unwrap_or(h0.is_none()) == false {
            e.push("pts0".into());
        }
        if x.sm != !y["sm"].is_null() || x.cap != b(&y["cap"]) || x.fin != b(&y["fin"]) || x.bs != !y["bs"].is_null() {
            e.push(format!("bendera sm{} cap{} fin{} bs{} vs {} {} {} {}", x.sm, x.cap, x.fin, x.bs, y["sm"], y["cap"], y["fin"], y["bs"]));
        }
        if !e.is_empty() {
            return Some(format!("string #{i} ({} RL {}): {}", x.t, x.z, e.join("; ")));
        }
    }
    None
}

fn kunci_bstr() -> Value {
    umum::json("jalan/bstr_k.json")
}

/// genUp (r1 bersudut / r2 bulat, seperti skor a92) → benchStrings: tiap tingkat rantai pembungkus cocok persis
#[test]
fn bench_strings_jalan_per_tingkat() {
    let d = kunci_bstr();
    let mut gagal = Vec::new();
    let mut n = 0;
    for nm in skenario(&d) {
        let k = konteks(&nm);
        let log = d[&nm]["log"].as_array().unwrap();
        // bstr gu0 + tiga skor ketat sesudahnya (stCross, stBerm, stWave = sc() a92)
        let mut bs: Vec<(&Value, &Value, &Value, &Value)> = Vec::new();
        for (i, e) in log.iter().enumerate() {
            if e["k"] == "bstr" && e["gu"] == 0 {
                bs.push((e, &log[i + 1], &log[i + 2], &log[i + 3]));
            }
        }
        for (ri, (e, stc, stb, stw)) in bs.iter().enumerate() {
            assert_eq!((stc["k"].as_str(), stb["k"].as_str(), stw["k"].as_str()), (Some("stc"), Some("stb"), Some("stw")));
            let mut fl = bendera(&e["f"]);
            fl.rdtmp = ri == 1; // putaran kedua a92 = jalan bulat (RDTMP sudah dikembalikan saat sc())
            let lv = tingkat(&e["lv"]);
            let mut got: Vec<(String, Vec<jalan::StrUji>)> = Vec::new();
            let (xc, xb, xw) = jalan::uji_bench_strings(&k, fl, &mut |t, s| got.push((t.to_string(), s.to_vec()))).unwrap();
            let tem = |v: &Value| -> Vec<(f64, f64, f64, String)> {
                v.as_array().unwrap().iter().map(|h| (f(&h[0]), f(&h[1]), f(&h[2]), h[3].as_str().unwrap().to_string())).collect()
            };
            let rt = |v: &[ps_core::desain::ketat::Temuan]| -> Vec<(f64, f64, f64, String)> { v.iter().map(|h| (h.x, h.y, h.z, h.ket.clone())).collect() };
            n += 1;
            if rt(&xc) != tem(&stc["r"]) {
                gagal.push(format!("{nm} putaran {} stCross {:?} vs {:?}", ri + 1, rt(&xc), stc["r"]));
            }
            if rt(&xb) != tem(&stb["r"]) {
                gagal.push(format!("{nm} putaran {} stBerm {:?} vs {:?}", ri + 1, rt(&xb), stb["r"]));
            }
            let w = &stw["r"];
            let hx = w["x"].as_array().map(|a| [f(&a[0]), f(&a[1]), f(&a[2])]);
            if (xw.ns as u64, xw.ne as u64) != (w["ns"].as_u64().unwrap(), w["ne"].as_u64().unwrap()) || xw.x.map(|v| v.map(f64::to_bits)) != hx.map(|v| v.map(f64::to_bits)) {
                gagal.push(format!("{nm} putaran {} stWave {:?} vs {}", ri + 1, xw, w));
            }
            for ((tn, h), (gn, g)) in lv.iter().zip(&got) {
                assert_eq!(tn, gn);
                n += 1;
                if let Some(x) = beda_str(g, h) {
                    gagal.push(format!("{nm} putaran {} tingkat {tn}: {x}", ri + 1));
                    break;
                }
            }
        }
    }
    assert!(n >= 40, "tingkat diuji {n}");
    assert!(gagal.is_empty(), "{}", gagal.join("\n"));
}

/// pembungkus a92 utuh: skor (s1, s2) sama dengan skor ketat HTML, putaran yang dipilih & B akhirnya (sesudah roadStubs) sama
#[test]
fn gen_up_a92_pilihan() {
    let dj = kunci();
    let ds = kunci_bstr();
    let mut gagal = Vec::new();
    let mut n2 = 0;
    for nm in skenario(&dj) {
        if ds.get(&nm).is_none() {
            continue; // bstr_k hanya set pertama
        }
        let k = konteks(&nm);
        let log = ds[&nm]["log"].as_array().unwrap();
        let mut sk = Vec::new();
        for (i, e) in log.iter().enumerate() {
            if e["k"] == "bstr" && e["gu"] == 0 {
                sk.push((log[i + 1]["r"].as_array().unwrap().len() + log[i + 2]["r"].as_array().unwrap().len()) as f64 + f(&log[i + 3]["r"]["ns"]));
            }
        }
        let harap = if k.corner != Sudut::Miter { None } else if sk.len() == 2 { Some((sk[0], sk[1])) } else { None };
        if sk.len() == 2 {
            n2 += 1;
        }
        let (bb, w, shfb) = jalan::uji_gen_up_a92(&k, Bendera { cor: k.corner, rdtmp: false, rdinw: false }).expect("genUp");
        if shfb != harap {
            gagal.push(format!("{nm}: shfb {shfb:?} vs {harap:?}"));
        }
        let a = dj[&nm]["log"].as_array().unwrap();
        let h = &a[a.iter().position(|x| x["k"] == "gu").unwrap()];
        let hb = h["B"].as_array().unwrap();
        if hb.len() != bb.len() {
            gagal.push(format!("{nm}: jumlah B {} vs {}", bb.len(), hb.len()));
        }
        for (i, (x, y)) in bb.iter().zip(hb).enumerate() {
            if x.2 != paths(&y["toe"]) || x.3 != paths(&y["crest"]) {
                gagal.push(format!("{nm}: B#{i} toe/crest"));
            }
            if let Some(d) = beda_roads(&x.6, &roads(&y["roads"])) {
                gagal.push(format!("{nm}: B#{i} roads: {d}"));
            }
        }
        let hw = warn(&h["warn"]);
        if hw.len() < w.len() || w[..] != hw[..w.len()] {
            gagal.push(format!("{nm}: warn {w:?} vs {hw:?}"));
        }
    }
    assert!(n2 >= 3, "skenario dua putaran {n2}");
    assert!(gagal.is_empty(), "{}", gagal.join("\n"));
}

/// bench cangkang rampInward = hasil genUp tanpa jalan sesudah 'ri0' (diurutkan menurut zt seperti `sh.B.slice().sort`)
fn cangkang(lg: &[Value]) -> Option<Vec<(f64, f64, Paths, Paths)>> {
    let i = lg.iter().position(|x| x["k"] == "ri0")?;
    let g = lg[i..].iter().find(|x| x["k"] == "gu")?;
    let mut v: Vec<(f64, f64, Paths, Paths)> = g["B"].as_array().unwrap().iter().map(|q| (f(&q["zt"]), f(&q["zc"]), paths(&q["toe"]), paths(&q["crest"]))).collect();
    v.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    Some(v)
}

/// benchStep turun (genDown jalan ke dalam, dijepit ke cangkang) per panggilan
#[test]
fn bench_step_turun_per_panggilan() {
    let d = kunci();
    let mut e = Vec::new();
    let mut n = 0;
    for nm in skenario(&d) {
        let k = konteks(&nm);
        let lg = d[&nm]["log"].as_array().unwrap();
        let cg = cangkang(lg);
        for (i, x) in lg.iter().enumerate() {
            if x["k"] != "bs" || b(&x["st"]["up"]) {
                continue;
            }
            n += 1;
            let st = &x["st"];
            let o = &x["o"];
            let rs: Vec<Ramp> = x["ramps"].as_array().unwrap().iter().map(ramp).collect();
            let kk = if st["K"].is_null() { None } else { Some(paths(&st["K"])) };
            let jp = if b(&o["clamp"]) { cg.as_deref() } else { None };
            match jalan::uji_bench_step_o(&k, bendera(&x["f"]), false, f(&st["z"]), &paths(&st["P"]), kk.as_ref(), &rs, f(&o["zref"]), f(&o["zmax"]), f(&o["zmin"]), b(&o["inward"]), b(&o["noK"]), jp) {
                Err(m) => e.push(format!("{nm} log#{i}: galat {m}")),
                Ok(r) => {
                    let dd = cek_bs(&r, &x["r"]);
                    if !dd.is_empty() {
                        e.push(format!("{nm} log#{i} RL {} rdtmp {}: {dd:?}", st["z"], x["f"]["rdtmp"]));
                    }
                }
            }
        }
    }
    assert!(n >= 100, "rekaman benchStep turun terlalu sedikit ({n})");
    assert!(e.is_empty(), "{} dari {n} panggilan beda:\n{}", e.len(), e.iter().take(12).cloned().collect::<Vec<_>>().join("\n"));
}

/// rampInward utuh: jejak benchStep (cangkang tanpa jalan, genDown ke dalam bersudut lalu bulat) dan hasil / galatnya
#[test]
fn ramp_inward_utuh() {
    let d = kunci();
    let mut gagal = Vec::new();
    let (mut n_ok, mut n_err) = (0, 0);
    for nm in skenario(&d) {
        if b(&d[&nm]["ringkas"]) {
            continue; // kunci ringkas (set kedua): per langkah diuji dengan kunci lengkap lokal (JALAN_DBG)
        }
        let k = konteks(&nm);
        let lg = d[&nm]["log"].as_array().unwrap();
        let i0 = lg.iter().position(|x| x["k"] == "ri0").unwrap();
        let hs: Vec<&Value> = lg[i0..].iter().filter(|x| x["k"] == "bs").collect();
        let ri = lg[i0..].iter().find(|x| x["k"] == "ri").unwrap();
        let mut jj: Vec<(KeluarBs, bool, bool)> = Vec::new();
        let r = jalan::uji_ramp_inward(&k, Bendera { cor: k.corner, rdtmp: false, rdinw: false }, &mut |x, rt, ri| {
            jj.push((KeluarBs { stop: x.stop, warn: x.warn.clone(), ramps: x.ramps.clone(), bench: x.bench.clone(), next: x.next.clone() }, rt, ri))
        })
        .expect("genUp");
        let mut e = Vec::new();
        if jj.len() != hs.len() {
            e.push(format!("jumlah langkah {} vs html {}", jj.len(), hs.len()));
        }
        for (i, ((x, rt, rw), h)) in jj.iter().zip(&hs).enumerate() {
            if *rt != b(&h["f"]["rdtmp"]) || *rw != b(&h["f"]["rdinw"]) {
                e.push(format!("langkah #{i}: penanda rdtmp {rt} rdinw {rw} vs {}", h["f"]));
            }
            let dd = cek_bs(x, &h["r"]);
            if !dd.is_empty() {
                e.push(format!("langkah #{i} RL {}: {dd:?}", h["st"]["z"]));
                break;
            }
        }
        match (&r, ri["err"].as_str()) {
            (Err(m), Some(h)) => {
                n_err += 1;
                if m != h {
                    e.push(format!("galat {m:?} vs {h:?}"));
                }
            }
            (Ok(Some((bb, w))), None) => {
                n_ok += 1;
                let hb = ri["B"].as_array().unwrap();
                if hb.len() != bb.len() {
                    e.push(format!("jumlah B {} vs {}", bb.len(), hb.len()));
                }
                for (i, (x, y)) in bb.iter().zip(hb).enumerate() {
                    if x.2 != paths(&y["toe"]) || x.3 != paths(&y["crest"]) {
                        e.push(format!("B#{i} toe/crest"));
                    }
                    if let Some(dd) = beda_roads(&x.6, &roads(&y["roads"])) {
                        e.push(format!("B#{i} roads: {dd}"));
                    }
                }
                if *w != warn(&ri["warn"]) {
                    e.push(format!("warn {w:?} vs {:?}", ri["warn"]));
                }
            }
            (x, h) => e.push(format!("hasil {:?} vs html err {h:?}", x.as_ref().map(|o| o.is_some()))),
        }
        if !e.is_empty() {
            gagal.push(format!("{nm}: {}", e.iter().take(6).cloned().collect::<Vec<_>>().join("\n  ")));
        }
    }
    assert!(gagal.is_empty(), "{}", gagal.join("\n"));
    assert!(n_ok >= 1 && n_err >= 3, "ok {n_ok} galat {n_err}");
}

/// runNew utuh dengan jalan (buat_pit): string showResult (sebelum smVerify) = benchStrings terakhir HTML, peringatan
/// akhir & bench sama (jalan ke dalam gagal → jalan ke luar dengan peringatan; poligon: jalan ke dalam berhasil)
#[test]
fn run_new_jalan_string_akhir() {
    let dj = kunci();
    let ds = kunci_bstr();
    let mut gagal = Vec::new();
    for nm in skenario(&dj) {
        let k = konteks(&nm);
        let h = ps_core::desain::buat_pit(&k, &ps_core::desain::Opsi::default()).expect("buat_pit");
        // string akhir (sesudah smVerify) = curR().S HTML
        {
            let got: Vec<jalan::StrUji> =
                h.s.iter().map(|q| jalan::StrUji { t: q.t.clone(), z: q.z, pts: q.pts.clone(), pts0: None, sm: false, fin: false, cap: false, bs: false }).collect();
            let hs: Vec<Value> = dj[&nm]["S"].as_array().unwrap().iter().map(|s| json!({"t": s["t"], "z": s["z"], "pts": s["pts"]})).collect();
            if let Some(x) = beda_str(&got, &hs) {
                gagal.push(format!("{nm}: string akhir {x}"));
            }
        }
        let hw = warn(&dj[&nm]["warn"]);
        if h.warn != hw {
            gagal.push(format!("{nm}: warn\n  rust {:?}\n  html {:?}", h.warn, hw));
        }
        if h.bench.len() != dj[&nm]["B"].as_array().unwrap().len() {
            gagal.push(format!("{nm}: jumlah bench {} vs {}", h.bench.len(), dj[&nm]["B"].as_array().unwrap().len()));
        }
        if ds.get(&nm).is_none() {
            continue;
        }
        let log = ds[&nm]["log"].as_array().unwrap();
        let e = log.iter().rev().find(|e| e["k"] == "bstr").unwrap();
        assert!(!b(&e["f"]["rdinw"]));
        let lv = tingkat(&e["lv"]);
        let ak = &lv.last().unwrap().1;
        let got: Vec<jalan::StrUji> =
            h.s.iter().map(|q| jalan::StrUji { t: q.t.clone(), z: q.z, pts: q.pts.clone(), pts0: None, sm: false, fin: false, cap: false, bs: false }).collect();
        // Str native tidak membawa bendera kerja (sm/fin/cap/bs/pts0): bandingkan t, z, titik saja
        // string akhir dibandingkan sesudah smVerify (uji sm_verify_conn); di sini hanya yang tidak diubah smVerify
        let ak2: Vec<Value> = ak.iter().map(|s| json!({"t": s["t"], "z": s["z"], "pts": if s["sm"].is_null() { s["pts"].clone() } else { Value::Null }})).collect();
        if got.len() != ak2.len() {
            gagal.push(format!("{nm}: jumlah string {} vs {}", got.len(), ak2.len()));
        } else {
            for (i, (x, y)) in got.iter().zip(&ak2).enumerate() {
                if x.t != y["t"].as_str().unwrap() || !same(x.z, f(&y["z"])) || (!y["pts"].is_null() && !same_pts(&x.pts, &pts3(&y["pts"]))) {
                    gagal.push(format!("{nm}: string #{i} {} RL {}", x.t, x.z));
                }
            }
        }
    }
    assert!(gagal.is_empty(), "{}", gagal.join("\n"));
}

fn kunci_smv() -> Value {
    umum::json("jalan/smv_k.json")
}

/// `Conn` native → bentuk JSON rekaman `__PS3.conn()` (angka dibandingkan persis)
fn conn_json(c: &ps_core::desain::sahkan::Conn) -> Value {
    let o = |v: Option<f64>| v.map(|x| json!(x)).unwrap_or(Value::Null);
    json!({
        "ends": c.ends, "lip": c.lip, "sbe": c.sbe, "pair": c.pair, "twin": c.twin, "twinEdge": c.twin_edge, "dang": c.dang,
        "cross": c.cross, "crossTrue": c.cross_true, "crossDz": c.cross_dz, "self": c.self_, "noReason": c.no_reason, "seg": c.seg,
        "XZ": c.xz.iter().map(|q| json!([q.0, q.1, q.2, q.3, o(q.4)])).collect::<Vec<_>>(),
        "NR": c.nr.iter().map(|q| json!([q.0, q.1, q.2, q.3, q.4, q.5])).collect::<Vec<_>>(),
        "list": c.list.iter().map(|q| json!([q.0, q.1, q.2, q.3, o(q.4), o(q.5), q.6])).collect::<Vec<_>>(),
        "xStrict": c.x_strict,
    })
}
fn sama_json(a: &Value, h: &Value) -> bool {
    match (a, h) {
        (Value::Number(_), Value::Number(_)) => same(f(a), f(h)),
        (Value::Array(x), Value::Array(y)) => {
            // unsur XZ tambahan ketat a27 berpanjang 4 di JS (tanpa dz topo) → unsur ke-5 native null
            let n = x.len().max(y.len());
            (0..n).all(|i| sama_json(x.get(i).unwrap_or(&Value::Null), y.get(i).unwrap_or(&Value::Null)))
        }
        (Value::Object(x), Value::Object(y)) => y.iter().all(|(k, v)| sama_json(x.get(k).unwrap_or(&Value::Null), v)),
        _ => a == h,
    }
}

/// smVerify (a16): tiap panggilan conn() (a11 + ketat a27) selama jaring pengaman cocok persis; string akhir (sesudah
/// pengembalian string halus) sama dengan curR().S HTML
#[test]
fn sm_verify_conn() {
    let d = kunci_smv();
    let mut gagal = Vec::new();
    let mut ncek = 0;
    for nm in skenario(&d) {
        let k = konteks(&nm);
        let h = ps_core::desain::buat_pit(&k, &ps_core::desain::Opsi::default()).expect("buat_pit");
        let log = d[&nm]["log"].as_array().unwrap();
        // panggilan pertama & terakhir berasal dari pembungkus showResult lain (sebelum / sesudah smVerify)
        let inti = &log[1..log.len() - 1];
        if inti.len() != h.smv.len() {
            gagal.push(format!("{nm}: jumlah conn {} vs {}", h.smv.len(), inti.len()));
        }
        for (i, (c, e)) in h.smv.iter().zip(inti).enumerate() {
            let cj = conn_json(c);
            ncek += 1;
            if !sama_json(&cj, e) {
                gagal.push(format!("{nm}: conn #{i}\n  rust {cj}\n  html {e}"));
            }
        }
        if let Some(c) = h.smv.last() {
            if !sama_json(&conn_json(c), log.last().unwrap()) {
                gagal.push(format!("{nm}: conn akhir beda dari panggilan sesudah smVerify"));
            }
        }
        let got: Vec<jalan::StrUji> =
            h.s.iter().map(|q| jalan::StrUji { t: q.t.clone(), z: q.z, pts: q.pts.clone(), pts0: None, sm: false, fin: false, cap: false, bs: false }).collect();
        let hs: Vec<Value> = d[&nm]["S"].as_array().unwrap().iter().map(|s| json!({"t": s["t"], "z": s["z"], "pts": s["pts"]})).collect();
        if let Some(x) = beda_str(&got, &hs) {
            gagal.push(format!("{nm}: string akhir {x}"));
        }
    }
    assert!(ncek >= 10, "conn yang dicek {ncek}");
    assert!(gagal.is_empty(), "{}", gagal.join("\n"));
}

/// variasi string & tapak, sama persis dengan `VAR` di data/jalan/ekspor_conn.js
fn variasi(v: &str, s: &mut [ps_core::desain::sahkan::StrConn], foot: &mut [Vec<[f64; 2]>]) {
    let jalan = |q: &ps_core::desain::sahkan::StrConn| q.0 == "road" && !q.2;
    let mut n = 0;
    match v {
        "asli" => {}
        "potong_ujung" => {
            for q in s.iter_mut().filter(|q| jalan(q) && q.3.len() > 4) {
                q.3 = if n % 2 == 0 { q.3[2..].to_vec() } else { q.3[..q.3.len() - 2].to_vec() };
                n += 1;
            }
        }
        "potong_jauh" => {
            for q in s.iter_mut().filter(|q| jalan(q) && q.3.len() > 12) {
                if n % 3 == 0 {
                    q.3 = q.3[6..].to_vec();
                }
                n += 1;
            }
        }
        "geser_crest" => {
            for q in s.iter_mut().filter(|q| q.0 == "crest") {
                if n % 2 == 0 {
                    q.3.iter_mut().for_each(|p| *p = [p[0] + 1.7, p[1] - 0.9, p[2]]);
                }
                n += 1;
            }
        }
        "naik_jalan" => {
            for q in s.iter_mut().filter(|q| jalan(q)) {
                if n % 3 == 1 {
                    q.3.iter_mut().for_each(|p| p[2] += 0.35);
                }
                n += 1;
            }
        }
        "jarang_crest" | "tapak_kecil" => {
            for q in s.iter_mut().filter(|q| q.0 == "crest") {
                q.3 = q.3.iter().step_by(2).copied().collect();
            }
            if v == "tapak_kecil" {
                for r in foot.iter_mut() {
                    let (mut cx, mut cy) = (0.0, 0.0);
                    for p in r.iter() {
                        cx += p[0];
                        cy += p[1];
                    }
                    cx /= r.len() as f64;
                    cy /= r.len() as f64;
                    for p in r.iter_mut() {
                        *p = [cx + (p[0] - cx) * 0.45, cy + (p[1] - cy) * 0.45];
                    }
                }
            }
        }
        "geser_toe" => {
            for q in s.iter_mut().filter(|q| q.0 == "toe") {
                if n % 2 == 1 {
                    q.3.iter_mut().for_each(|p| *p = [p[0] - 2.3, p[1] + 1.1, p[2]]);
                }
                n += 1;
            }
        }
        x => panic!("variasi {x}"),
    }
}

/// conn() (a11 + ketat a27) atas string akhir HTML yang diubah sengaja (ujung jalan dipotong, crest/toe digeser, RL jalan
/// dinaikkan, crest dijarangkan, tapak dikecilkan): cabang sbe / LIP / tanpa-alasan di luar tapak ikut teruji
#[test]
fn conn_variasi() {
    let d = umum::json("jalan/conn_k.json");
    let mut gagal = Vec::new();
    let mut ncek = 0;
    for nm in skenario(&d) {
        let k = konteks(&nm);
        let s0: Vec<ps_core::desain::sahkan::StrConn> =
            d[&nm]["S"].as_array().unwrap().iter().map(|q| (q["t"].as_str().unwrap().to_string(), f(&q["z"]), b(&q["cap"]), pts3(&q["pts"]))).collect();
        let f0: Vec<Vec<[f64; 2]>> = d[&nm]["foot"].as_array().unwrap().iter().map(|r| r.as_array().unwrap().iter().map(|q| p2(q).unwrap()).collect()).collect();
        for e in d[&nm]["var"].as_array().unwrap() {
            let v = e["v"].as_str().unwrap();
            let (mut s, mut ft) = (s0.clone(), f0.clone());
            variasi(v, &mut s, &mut ft);
            let c = ps_core::desain::sahkan::uji_conn(&k, &s0, &f0, &s, &ft);
            let cj = conn_json(&c);
            ncek += 1;
            if !sama_json(&cj, &e["c"]) {
                gagal.push(format!("{nm} {v}\n  rust {cj}\n  html {}", e["c"]));
            }
        }
    }
    assert!(ncek >= 20, "{ncek}");
    assert!(gagal.is_empty(), "{}", gagal.join("\n"));
}
