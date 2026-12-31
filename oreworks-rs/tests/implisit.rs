//! Studio Implisit: paritas mesin `imBuild` / `dalamMesh` dengan HTML Ore Works (acuan dari fungsi JS asli, data sintetis).
use oreworks::implisit_mesin::*;
use serde_json::Value as J;

fn acuan() -> Vec<J> {
    serde_json::from_str::<J>(&std::fs::read_to_string("tests/implisit_acuan_mesin.json").unwrap()).unwrap().as_array().unwrap().clone()
}

fn p4(v: &J) -> Vec<P4> {
    v.as_array().unwrap().iter().map(|q| [0, 1, 2, 3].map(|i| q[i].as_f64().unwrap())).collect()
}
fn xyz(v: &J) -> [f64; 3] {
    [v["x"].as_f64().unwrap(), v["y"].as_f64().unwrap(), v["z"].as_f64().unwrap()]
}
fn a3(v: &J) -> [f64; 3] {
    [0, 1, 2].map(|i| v[i].as_f64().unwrap())
}

fn param(j: &J) -> Param {
    let mut p = Param::default();
    let f = |k: &str| j.get(k).and_then(|v| v.as_f64());
    if let Some(v) = f("res") { p.res = v; }
    if let Some(v) = f("smo") { p.smo = v; }
    if let Some(v) = f("adpK") { p.adp_k = v; }
    if let Some(v) = f("aS") { p.a_s = v; }
    if let Some(v) = f("aD") { p.a_d = v; }
    if let Some(v) = f("pitch") { p.pitch = v; }
    if let Some(v) = f("aoi") { p.aoi = Some(v); }
    if let Some(v) = f("pinD") { p.pin_d = v; }
    if let Some(v) = f("dip") { p.dip = v; }
    if let Some(v) = f("ddir") { p.ddir = v; }
    if let Some(v) = f("tCap") { p.t_cap = Some(v); }
    if let Some(v) = f("minT") { p.min_t = v; }
    if let Some(v) = j.get("adp").and_then(|v| v.as_bool()) { p.adp = v; }
    if let Some(v) = j.get("rob").and_then(|v| v.as_bool()) { p.rob = v; }
    if let Some(v) = j.get("ori").and_then(|v| v.as_str()) { p.ori = v.into(); }
    p
}

fn dekat(a: f64, b: f64, tol: f64, apa: &str) {
    assert!((a - b).abs() <= tol * (1.0 + b.abs()), "{apa}: rust {a} ≠ html {b}");
}

#[test]
fn mesin_seperti_html() {
    for k in acuan() {
        let nm = k["nm"].as_str().unwrap();
        let x = Titik {
            h: p4(&k["X"]["H"]),
            w: p4(&k["X"]["W"]),
            nc: k["X"]["nc"].as_u64().unwrap() as usize,
            ns: k["X"]["ns"].as_u64().unwrap() as usize,
            k: k["X"]["K"].as_array().unwrap().iter().map(|c| Kontak { id: c["id"].as_str().unwrap().into(), f: c["f"].as_f64().unwrap(), t: c["t"].as_f64().unwrap(), hw: xyz(&c["hw"]), fw: xyz(&c["fw"]) }).collect(),
            st: k["X"]["ST"].as_array().unwrap().iter().map(|s| Struk { c: a3(&s["c"]), n: a3(&s["n"]) }).collect(),
            ..Default::default()
        };
        let tz = |x: f64, _y: f64| Some(290.0 - 0.02 * (x - 1000.0));
        let topo: Topo = if k["topo"].as_bool().unwrap() { Some(&tz) } else { None };
        let r = bangun(&param(&k["P"]), &x, topo).unwrap();
        assert_eq!(r.v.len() / 3, k["nv"].as_u64().unwrap() as usize, "{nm} nv");
        assert_eq!(r.t.len() / 3, k["nt"].as_u64().unwrap() as usize, "{nm} nt");
        let t0: Vec<u32> = k["t"].as_array().unwrap().iter().map(|v| v.as_u64().unwrap() as u32).collect();
        assert_eq!(&r.t[..30], &t0[..], "{nm} t");
        for (i, v) in k["v"].as_array().unwrap().iter().enumerate() {
            dekat(r.v[i], v.as_f64().unwrap(), 1e-7, &format!("{nm} v[{i}]"));
        }
        dekat(r.v.iter().sum(), k["vsum"].as_f64().unwrap(), 1e-9, &format!("{nm} vsum"));
        let st = &k["st"];
        let g = |n: &str| st[n].as_f64().unwrap();
        for (n, a) in [("vol", r.st.vol), ("area", r.st.area), ("tav", r.st.tav), ("tmin", r.st.tmin), ("tmax", r.st.tmax), ("rms", r.st.rms), ("emax", r.st.emax),
            ("far15", r.st.far15), ("far30", r.st.far30), ("dip", r.st.dip), ("ddir", r.st.ddir), ("sExt", r.st.s_ext), ("aoi", r.st.aoi), ("res", r.st.res), ("tCap", r.st.t_cap), ("tObs", r.st.t_obs), ("lin", r.st.lin), ("lfl", r.st.lfl)] {
            dekat(a, g(n), 1e-7, &format!("{nm} {n}"));
        }
        for (n, a) in [("nin", r.st.nin), ("nfl", r.st.nfl), ("nHt", r.st.n_ht), ("nWt", r.st.n_wt), ("nst", r.st.nst), ("nstx", r.st.nstx), ("nnc", r.st.nnc), ("ngr", r.st.ngr), ("nu", r.st.nu), ("nvv", r.st.nvv), ("clamp", r.st.clamp), ("nab", r.st.nab)] {
            assert_eq!(a as f64, g(n), "{nm} {n}");
        }
        for (i, c) in k["kol0"].as_array().unwrap().iter().enumerate() {
            for j in 0..3 {
                dekat(r.kol[0][i][j], c[j].as_f64().unwrap(), 1e-9, &format!("{nm} kol0[{i}][{j}]"));
            }
        }
        let inn = DalamMesh::baru(&r.v, &r.t);
        for u in k["uji"].as_array().unwrap() {
            assert_eq!(inn.di(u[0].as_f64().unwrap(), u[1].as_f64().unwrap(), u[2].as_f64().unwrap()), u[3].as_bool().unwrap(), "{nm} dalam {u}");
        }
    }
}

// ---------------- lapisan data (flag, kontak, titik, lajur, halo, tarik otomatis, serap) ----------------

use indexmap::IndexMap;
use oreworks::implisit::*;
use oreworks::model::Iv;
use oreworks::penampang::{Mode, Sayatan};

fn ivs(v: &J) -> Vec<(String, Vec<Iv>)> {
    v.as_array().unwrap().iter().map(|e| (e[0].as_str().unwrap().to_string(), e[1].as_array().unwrap().iter().map(|q| Iv { f: q["f"].as_f64().unwrap(), t: q["t"].as_f64().unwrap(), v: q["v"].as_object().unwrap().clone() }).collect())).collect()
}

fn flags_j(m: &IndexMap<String, Vec<[f64; 3]>>) -> J {
    let mut o = serde_json::Map::new();
    for k in kunci_js(m) {
        o.insert(k.clone(), serde_json::json!(m[k].iter().map(|x| serde_json::json!([x[0], x[1], x[2] as i64])).collect::<Vec<_>>()));
    }
    J::Object(o)
}

fn sama_j(a: &J, b: &J, tol: f64, jalur: &str) {
    match (a, b) {
        (J::Number(x), J::Number(y)) => dekat(x.as_f64().unwrap(), y.as_f64().unwrap(), tol, jalur),
        (J::Array(x), J::Array(y)) => {
            assert_eq!(x.len(), y.len(), "{jalur}: panjang");
            for (i, (p, q)) in x.iter().zip(y).enumerate() {
                sama_j(p, q, tol, &format!("{jalur}[{i}]"));
            }
        }
        (J::Object(x), J::Object(y)) => {
            let kx: Vec<&String> = x.keys().collect();
            let ky: Vec<&String> = y.keys().collect();
            assert_eq!(kx, ky, "{jalur}: kunci");
            for k in kx {
                sama_j(&x[k], &y[k], tol, &format!("{jalur}.{k}"));
            }
        }
        _ => assert_eq!(a, b, "{jalur}"),
    }
}

fn kontak_j(k: &[Kontak]) -> J {
    serde_json::json!(k.iter().map(|c| serde_json::json!({"id": c.id, "f": c.f, "t": c.t, "hw": c.hw, "fw": c.fw})).collect::<Vec<_>>())
}

fn titik_j(x: &Titik) -> J {
    serde_json::json!({"H": x.h, "W": x.w, "nc": x.nc, "nj": x.nj, "njAll": x.nj_all, "nsp": x.nsp, "ns": x.ns,
        "ST": x.st.iter().map(|s| serde_json::json!({"c": s.c, "n": s.n})).collect::<Vec<_>>(), "K": kontak_j(&x.k)})
}

#[test]
fn data_seperti_html() {
    let r: J = serde_json::from_str(&std::fs::read_to_string("tests/implisit_acuan_data.json").unwrap()).unwrap();
    let o = [0, 1, 2].map(|i| r["O"][i].as_f64().unwrap());
    let mut bor = IndexMap::new();
    for h in r["holes"].as_array().unwrap() {
        let p: Vec<f64> = h["p"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
        bor.insert(h["id"].as_str().unwrap().to_string(), Bor::baru(p.chunks(3).map(|q| [q[0] / 10.0 + o[0], q[1] / 10.0 + o[1], q[2] / 10.0 + o[2]]).collect()));
    }
    let asy = ivs(&r["asy"]);
    let geo = ivs(&r["geo"]);
    let stp: Vec<[f64; 5]> = r["stp"].as_array().unwrap().iter().map(|s| [s["E"].as_f64().unwrap(), s["N"].as_f64().unwrap(), s["Z"].as_f64().unwrap(), s["dip"].as_f64().unwrap(), s["dd"].as_f64().unwrap()]).collect();
    let cx = Ctx { bor, asy: asy.iter().map(|x| (x.0.as_str(), &x.1)).collect(), geo: geo.iter().map(|x| (x.0.as_str(), &x.1)).collect(), stp, topo: None };
    let tol = 1e-9;
    sama_j(&serde_json::json!(cx.iv_lubang("105")), &r["iv105"], tol, "ivLubang");
    let runs: Vec<J> = runs_kadar(cx.asy_of("GX31"), "Au", 0.5, 2.0, 1.0).iter().map(|x| serde_json::json!({"f": x[0], "t": x[1]})).collect();
    assert_eq!(runs.len(), r["runs"].as_array().unwrap().len());
    for (a, b) in runs.iter().zip(r["runs"].as_array().unwrap()) {
        dekat(a["f"].as_f64().unwrap(), b["f"].as_f64().unwrap(), tol, "runs f");
        dekat(a["t"].as_f64().unwrap(), b["t"].as_f64().unwrap(), tol, "runs t");
    }
    // 1. flag dari kolom kode
    let mut im = Implisit::default();
    let (n, msg) = im.flag_kolom(&cx, "LITO", &[("QV".into(), "Vein_A".into()), ("QVB".into(), "Cabang_B".into()), ("AND".into(), String::new())]);
    assert_eq!(n as f64, r["nKol"].as_f64().unwrap());
    assert_eq!(msg, r["msgKol"].as_str().unwrap());
    sama_j(&flags_j(&im.flags), &r["flags1"], tol, "flags1");
    for (d, e) in im.doms.iter().zip(r["doms1"].as_array().unwrap()) {
        assert_eq!((d.id, d.nm.as_str(), d.col.as_str()), (e["id"].as_i64().unwrap(), e["nm"].as_str().unwrap(), e["col"].as_str().unwrap()));
    }
    // 2. usul kadar
    im.dom_baru(Some("Kadar_C".into()));
    im.opt.el = "Au".into();
    im.opt.cut = 0.2;
    im.opt.dil = 2.0;
    im.opt.min_l = 1.5;
    let m = im.usul_kadar(&cx, "Au", None).unwrap();
    assert_eq!(m, r["msgKadar"].as_str().unwrap());
    sama_j(&flags_j(&im.flags), &r["flags2"], tol, "flags2");
    // 3. kontak vein A (cabang B → induk A)
    let ida = im.doms.iter().find(|d| d.nm == "Vein_A").unwrap().id;
    let idb = im.doms.iter().find(|d| d.nm == "Cabang_B").unwrap().id;
    im.dom_mut(idb).unwrap().par = Some(ida);
    let da = im.dom(ida).unwrap().clone();
    let (ka, na) = im.kontak(&cx, &da);
    sama_j(&kontak_j(&ka), &r["kontakA"]["L"], 1e-9, "kontakA");
    sama_j(&serde_json::json!(na), &r["kontakA"]["n"], 1e-9, "kontakA n");
    // 4. string kontrol + titik
    let q = Sayatan { m: Mode::Vertikal, e: o[0] + 1050.0, n: o[1] + 2050.0, azd: 90.0, off: 12.0, t: 5.0, st: 10.0, len: 0.0, ..Default::default() };
    let pl = Bidang::V { az: 90.0, e: q.e, n: q.n, off: 12.0 };
    let s0 = |nm: &str, role: &str, pts: Vec<[f64; 3]>, id: i64| StrK { id, dom: ida, role: role.into(), name: nm.into(), pts, vis: true, pl: Some(pl.clone()), src: None, ed: true, auto: false, tutup: false };
    let sid = im.sid;
    im.str.push(s0("Vein_A_HW_01", "HW", vec![[o[0] + 1005.0, o[1] + 2038.0, 302.0], [o[0] + 1030.0, o[1] + 2038.0, 287.0], [o[0] + 1031.0, o[1] + 2038.0, 295.0], [o[0] + 1060.0, o[1] + 2038.0, 270.0]], sid));
    im.str.push(s0("Vein_A_FW_01", "FW", vec![[o[0] + 1005.0, o[1] + 2038.0, 298.0], [o[0] + 1060.0, o[1] + 2038.0, 266.0]], sid + 1));
    im.sid += 2;
    let pa = da.param();
    let ta = im.titik(&cx, &da, &pa);
    sama_j(&titik_j(&ta), &r["titikA"], 1e-9, "titikA");
    let db = im.dom(idb).unwrap().clone();
    sama_j(&titik_j(&im.titik(&cx, &db, &db.param())), &r["titikB"], 1e-9, "titikB");
    let ra = oreworks::implisit_mesin::bangun(&pa, &ta, None).unwrap();
    dekat(ra.st.vol, r["volA"].as_f64().unwrap(), 1e-7, "volA");
    assert_eq!((ra.v.len() / 3) as f64, r["nvA"].as_f64().unwrap());
    // 5. tarik otomatis (cabang B, semua penampang)
    im.act = Some(idb);
    let m = im.tarik_otomatis(&cx, &q, true);
    assert_eq!(m, r["msgTarik"].as_str().unwrap());
    let st: Vec<J> = im.str.iter().filter(|s| s.auto).map(|s| {
        let J::Object(mut pl) = s.pl.as_ref().map(|p| match p { Bidang::V { az, e, n, off } => serde_json::json!({"m": "v", "az": az, "E": e, "N": n, "off": off}), Bidang::H { rl } => serde_json::json!({"m": "h", "rl": rl}) }).unwrap() else { unreachable!() };
        pl.shift_remove("x");
        serde_json::json!({"name": s.name, "role": s.role, "pts": s.pts, "pl": pl})
    }).collect();
    // pl HTML = objek `bidang(q)` (m, az, E, N, off)
    sama_j(&J::Array(st), &r["strTarik"], 1e-9, "strTarik");
    // 6. selubung + halo
    let e = im.selubung_baru(ida).unwrap();
    im.act = Some(e);
    for (k, v) in [("cut", 0.2), ("dil", 3.0), ("minL", 1.0)] {
        im.dom_mut(e).unwrap().env_o.insert(k.into(), serde_json::json!(v));
    }
    let m = im.usul_halo(&cx, e, "Au");
    assert_eq!(m, r["msgHalo"].as_str().unwrap());
    let mut ef = serde_json::Map::new();
    for (k, h) in &im.env_f {
        let mut hm = serde_json::Map::new();
        for hk in kunci_js(h) {
            hm.insert(hk.clone(), serde_json::json!(h[hk]));
        }
        ef.insert(k.to_string(), J::Object(hm));
    }
    sama_j(&J::Object(ef), &r["envF"], 1e-9, "envF");
    let de = im.dom(e).unwrap().clone();
    let bt: Vec<J> = im.bentang(&cx, &de).iter().map(|x| serde_json::json!({"id": x.id, "f": x.f, "t": x.t})).collect();
    sama_j(&J::Array(bt), &r["bentangE"], 1e-9, "bentangE");
    // 7. lajur splay (string tertutup Y)
    let dy = im.dom_baru(Some("Splay".into()));
    let y2: Vec<[f64; 3]> = r["Y2"].as_array().unwrap().iter().map(|p| [q.e + p[0].as_f64().unwrap(), q.n - 30.0, p[1].as_f64().unwrap()]).collect();
    let sid = im.sid;
    im.sid += 1;
    im.str.push(StrK { id: sid, dom: dy, role: "HW".into(), name: "Splay_Y_01".into(), pts: y2, vis: true, pl: Some(Bidang::V { az: 90.0, e: q.e, n: q.n, off: 30.0 }), src: None, ed: true, auto: false, tutup: true });
    let ddy = im.dom(dy).unwrap().clone();
    let (xs, _) = im.titik_lajur(&cx, &ddy, &ddy.param()).unwrap();
    let lj: Vec<J> = xs.iter().map(|x| serde_json::json!({"nH": x.h.len(), "nW": x.w.len(), "sH": x.h.iter().map(|p| p[0] + p[1] + p[2]).sum::<f64>(), "sW": x.w.iter().map(|p| p[0] + p[1] + p[2]).sum::<f64>(), "nc": x.nc, "ns": x.ns})).collect();
    sama_j(&J::Array(lj), &r["lajur"], 1e-12, "lajur");
    // 8. serap wireframe
    let m = im.serap(&cx, "vein_luar.obj", &ra.v, &ra.t, None, false, 15.0);
    // volume wireframe: HTML menjumlah tanpa pusat (presisi hilang di koordinat UTM); Rust dipusatkan
    let potong = |s: &str| s.split(" · volume wireframe").next().unwrap().to_string();
    assert_eq!(potong(&m), potong(r["msgSerap"].as_str().unwrap()));
    dekat(oreworks::implisit_mesin::vol_mesh(&ra.v, &ra.t), ra.st.vol, 1e-9, "volMesh = volume mesin");
    let ds = im.doms.last().unwrap().id;
    let mut sf = serde_json::Map::new();
    for k in kunci_js(&im.flags) {
        let l: Vec<J> = im.flags[k].iter().filter(|f| f[2] as i64 == ds).map(|x| serde_json::json!([x[0], x[1], x[2] as i64])).collect();
        if !l.is_empty() {
            sf.insert(k.clone(), J::Array(l));
        }
    }
    sama_j(&J::Object(sf), &r["serapFlags"], 1e-9, "serapFlags");
    let ss: Vec<J> = im.str.iter().filter(|s| s.dom == ds).map(|s| serde_json::json!({"name": s.name, "role": s.role, "n": s.pts.len(), "p0": s.pts[0], "pl": s.pl.as_ref().map(|p| match p { Bidang::V { az, e, n, off } => serde_json::json!({"m": "v", "az": az, "E": e, "N": n, "off": off}), _ => J::Null })})).collect();
    sama_j(&J::Array(ss), &r["serapStr"], 1e-7, "serapStr");
    // `flagCsv` = baris flag (acuan) + baris halo selubung
    let nhalo: usize = im.env_f.values().flat_map(|m| m.values()).map(|l| l.len()).sum();
    assert_eq!(im.flag_csv().unwrap().lines().count() as f64, r["csvFlag"].as_f64().unwrap() + nhalo as f64);
    // 9. simpan → JSON sama dengan msSave HTML; muat ulang identik
    let sv = im.json().unwrap();
    sama_j(&sv, &r["save"], 1e-9, "save");
    let mut im2 = Implisit::dari(&sv);
    im2.ver = im.ver;
    assert_eq!(im2, im);
}

/// elipsoid (pusat c, jari-jari r) sebagai mesh v/t datar
fn elipsoid(c: [f64; 3], r: [f64; 3], nu: usize, nv: usize) -> (Vec<f64>, Vec<u32>) {
    let mut v = vec![c[0], c[1], c[2] + r[2], c[0], c[1], c[2] - r[2]];
    for i in 1..nv {
        let th = std::f64::consts::PI * i as f64 / nv as f64;
        for j in 0..nu {
            let ph = 2.0 * std::f64::consts::PI * j as f64 / nu as f64;
            v.extend([c[0] + r[0] * th.sin() * ph.cos(), c[1] + r[1] * th.sin() * ph.sin(), c[2] + r[2] * th.cos()]);
        }
    }
    let id = |i: usize, j: usize| (2 + (i - 1) * nu + j % nu) as u32;
    let mut t = Vec::new();
    for j in 0..nu {
        t.extend([0, id(1, j), id(1, j + 1)]);
        t.extend([1, id(nv - 1, j + 1), id(nv - 1, j)]);
    }
    for i in 1..nv - 1 {
        for j in 0..nu {
            t.extend([id(i, j), id(i + 1, j), id(i + 1, j + 1)]);
            t.extend([id(i, j), id(i + 1, j + 1), id(i, j + 1)]);
        }
    }
    (v, t)
}

/// regresi: union lajur splay pada koordinat proyek besar (E ~60 000, N ~80 000) dulu dihitung tanpa digeser
/// ke pusat → presisi hilang, volume ≈ jumlah kedua lajur dan solid pecah jadi belasan bagian.
/// HTML (`MFB._pusat`) selalu menggeser dulu; hasil harus sama dengan union di sekitar titik nol.
#[test]
fn union_lajur_koordinat_besar() {
    let o = [61234.5, 80321.25, 150.0];
    let lajur = |o: [f64; 3]| {
        // dua "lengan" pipih yang bertumpuk sebagian (seperti batang + cabang Y)
        // permukaan batang hampir berimpit (selisih ~1 mm), seperti dua lajur RBF yang berbagi batang
        let a = elipsoid([o[0], o[1], o[2]], [40.0, 3.0, 60.0], 96, 48);
        let b = elipsoid([o[0] + 0.001, o[1] - 0.0007, o[2] + 0.0013], [40.002, 3.001, 60.001], 90, 46);
        (a, b)
    };
    let ((a0, ta0), (b0, tb0)) = lajur([0.0; 3]);
    let ((a1, ta1), (b1, tb1)) = lajur(o);
    let (_, _, v0, n0) = oreworks::implisit::union_mesh(&[(&a0, &ta0), (&b0, &tb0)]).unwrap();
    let (v, t, v1, n1) = oreworks::implisit::union_mesh(&[(&a1, &ta1), (&b1, &tb1)]).unwrap();
    assert_eq!(n0, 1);
    assert_eq!(n1, 1, "solid gabungan harus satu bagian");
    dekat(v1, v0, 1e-6 * v0, "volume union di koordinat besar");
    // ≈ elipsoid terbesar (faset membuat volume sedikit lebih kecil)
    let va = 4.0 / 3.0 * std::f64::consts::PI * 40.002 * 3.001 * 60.001;
    dekat(v1, va, 0.01 * va, "volume ≈ elipsoid");
    // koordinat hasil kembali ke posisi proyek
    assert!((v[0] - o[0]).abs() < 100.0 && (v[1] - o[1]).abs() < 100.0);
    assert_eq!(t.len() % 3, 0);
}

/// Ekspor STR + DTM menulis semua solid, satu pasang berkas per solid (HTML: `ekspor` → `strDtm` tiap solid).
/// Dulu native hanya menulis solid pertama, sehingga lapisan Limonit dan Saprolit hilang dari ekspor.
#[test]
fn str_dtm_semua_solid() {
    let tetra = |z: f64| (vec![0.0, 0.0, z, 10.0, 0.0, z, 0.0, 10.0, z, 0.0, 0.0, z + 5.0], vec![0u32, 2, 1, 0, 1, 3, 1, 2, 3, 2, 0, 3]);
    let l: Vec<(String, Vec<f64>, Vec<u32>)> = ["Lapisan_Tanah penutup", "Lapisan_Limonit", "Lapisan_Saprolit"].iter().enumerate().map(|(i, n)| { let (v, t) = tetra(-5.0 * i as f64); (n.to_string(), v, t) }).collect();
    let r = str_dtm_semua(&l, "30-Dec-26");
    assert_eq!(r.iter().map(|x| x.0.as_str()).collect::<Vec<_>>(), ["lapisan_tanah_penutup", "lapisan_limonit", "lapisan_saprolit"]);
    for (i, (nama, s, d)) in r.iter().enumerate() {
        assert_eq!((s.clone(), d.clone()), str_dtm(&l[i].0, &l[i].1, &l[i].2, "30-Dec-26"));
        assert!(d.starts_with(&format!("{nama}.str,")), "{nama}: DTM merujuk STR-nya sendiri");
    }
    assert!(r[0].1 != r[1].1 && r[1].1 != r[2].1, "tiap solid membawa titiknya sendiri");
}
