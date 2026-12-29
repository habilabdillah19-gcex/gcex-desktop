//! Paritas desain bench demi bench (a9 IB, Bench Break) dan hitungan desain terpandu (a13) dengan Pit Studio HTML 0.1.45.
//! Kunci `data/ib/ib.json.gz` dari `data/ib/ekspor_ib.js`: isian project + perintah + keadaan sesudah tiap perintah.
//! ONLY=nama,nama · KUNCI=path
mod umum;
use ps_core::clipper::Paths;
use ps_core::desain::ib::{Ib, Pilihan, Pratinjau, Saran};
use ps_core::desain::klip::f1;
use ps_core::desain::{Konteks, Opsi};
use serde_json::Value;

type P2 = [f64; 2];

fn f(v: &Value) -> f64 {
    v.as_f64().unwrap_or(f64::NAN)
}
fn p2(v: &Value) -> P2 {
    [f(&v[0]), f(&v[1])]
}
fn cincin(v: &Value) -> Vec<P2> {
    v.as_array().map(|a| a.iter().map(p2).collect()).unwrap_or_default()
}
/// cincin bilangan bulat Clipper → dunia (`ringOf`)
fn dunia(v: &Value, o: &[f64]) -> Vec<Vec<P2>> {
    v.as_array().map(|a| a.iter().map(|r| r.as_array().unwrap().iter().map(|q| [f(&q[0]) / 100.0 + o[0], f(&q[1]) / 100.0 + o[1]]).collect()).collect()).unwrap_or_default()
}
fn paths(p: &Paths) -> Vec<Vec<P2>> {
    p.iter().map(|r| r.iter().map(|q| [q.x as f64, q.y as f64]).collect()).collect()
}
fn mentah(v: &Value) -> Vec<Vec<P2>> {
    v.as_array().map(|a| a.iter().map(cincin).collect()).unwrap_or_default()
}
fn dekat(a: f64, b: f64) -> bool {
    a == b || (a.is_nan() && b.is_nan()) || (a - b).abs() <= 1e-9 * a.abs().max(1.0)
}

fn cek_lihat(l: &Pratinjau, x: &Value, o: &[f64], e: &mut Vec<String>, di: &str) {
    let mut c = |n: &str, ok: bool, t: String| {
        if !ok {
            e.push(format!("{di} {n}: {t}"));
        }
    };
    c("n", l.n as f64 == f(&x["n"]), format!("{} vs {}", l.n, x["n"]));
    c("z", l.z == f(&x["z"]), format!("{} vs {}", l.z, x["z"]));
    c("stop", l.stop == x["stop"].as_str(), format!("{:?} vs {}", l.stop, x["stop"]));
    c("mask", (l.diubah, l.mask_gagal) == (x["mask"] == true, x["mf"].as_str()), format!("{:?} vs {} {}", (l.diubah, l.mask_gagal), x["mask"], x["mf"]));
    c("keluar", l.keluar == (x["keluar"] == true), format!("{} vs {}", l.keluar, x["keluar"]));
    c("vol", dekat(l.vol, f(&x["vol"])), format!("{} vs {}", l.vol, x["vol"]));
    let w: Vec<&str> = x["warn"].as_array().unwrap().iter().filter_map(|w| w.as_str()).collect();
    c("warn", l.warn == w, format!("{:?} vs {w:?}", l.warn));
    let r = x["ramps"].as_array().unwrap();
    c("jumlah jalan", l.ramps.len() == r.len(), format!("{} vs {}", l.ramps.len(), r.len()));
    for (a, b) in l.ramps.iter().zip(r) {
        let sama = b["nm"] == a.nm.as_str() && f(&b["dir"]) == a.dir && b["on"] == a.on && b["sbe"] == a.sb_end && f(&b["sbs"]) == a.sbs as f64 && a.pt == b["pt"].is_array().then(|| p2(&b["pt"]));
        c("jalan", sama, format!("{a:?} vs {b}"));
    }
    match (&l.bench, x["bench"].is_object()) {
        (Some(b), true) => {
            let q = &x["bench"];
            c("bench", (b.zt, b.zc, b.berm) == (f(&q["zt"]), f(&q["zc"]), q["berm"] == true), format!("{} {} {} vs {} {} {}", b.zt, b.zc, b.berm, q["zt"], q["zc"], q["berm"]));
            c("toe", b.toe == dunia(&q["toe"], o), format!("{} vs {} cincin", b.toe.len(), q["toe"].as_array().unwrap().len()));
            c("crest", b.crest == dunia(&q["crest"], o), "beda".into());
            let rd = q["roads"].as_array().unwrap();
            let p3 = |v: &Value| -> Vec<[f64; 3]> { v.as_array().map(|a| a.iter().map(|p| [f(&p[0]), f(&p[1]), f(&p[2])]).collect()).unwrap_or_default() };
            c("badan jalan", b.jalan.len() == rd.len() && b.jalan.iter().zip(rd).all(|(a, b)| a.0 == p3(&b[0]) && a.1 == p3(&b[1])), format!("{} vs {}", b.jalan.len(), rd.len()));
        }
        (None, false) => {}
        (a, b) => c("bench", false, format!("ada {} vs {b}", a.is_some())),
    }
}
/// teks saran seperti panel HTML (tanpa tag)
fn teks(s: &Saran, nm: &dyn Fn(usize) -> (String, bool)) -> String {
    let nf = |v: f64| {
        let s = format!("{}", ps_core::desain::klip::js_round(v));
        let mut o = String::new();
        for (i, c) in s.chars().enumerate() {
            if i > 0 && (s.len() - i).is_multiple_of(3) {
                o.push('.');
            }
            o.push(c);
        }
        o
    };
    let p0 = |v: f64| ps_core::js::to_fixed(v, 0);
    let t = match s {
        Saran::CukupTerima => "Volume sudah di rentang target bila bench ini diterima. Terima bench ini, lalu klik Selesai.".into(),
        Saran::CukupSelesai(p) => format!("Volume yang sudah diterima sudah cukup; bench ini membuatnya {}% di atas target. Klik Selesai tanpa menerima bench ini.", p0(*p)),
        Saran::TerlaluBesar(p) => format!("Bench ini membuat volume {}% di atas target. Kecilkan bench ini dengan Ubah bentuk bench ini (tarik sisi yang tidak perlu digali), atau terima apa adanya.", p0(*p)),
        Saran::Lebarkan(z, zt, ex) => format!(
            "Bentuk sekarang hanya sampai RL {0}; untuk sampai RL {1} lantai harus ±{2} m lebih lebar di arah sempitnya. Lebih murah dikoreksi di bench atas: klik Batalkan bench terakhir sampai bench yang masih bisa dilebarkan, atau terima lantai akhir di RL {0}.",
            f1(*z), f1(*zt), nf(*ex)
        ),
        Saran::TertahanFinal(z, zt) => format!("Di bawah RL {} galian tertahan pit final. RL target {} tidak bisa dicapai di lokasi ini.", f1(*z), f1(*zt)),
        Saran::LantaiMinimum => "Setelah bench ini lantai sudah minimum. Terima bench ini lalu klik Selesai.".into(),
        Saran::TanpaJalan => "Tidak ada jalan aktif di bench ini — lantai di bawahnya tidak terjangkau alat angkut. Centang aktif pada jalan bila bench ini perlu jalan.".into(),
        Saran::JalanLain(p, z2, z, a2, a) => {
            let n = match *p {
                Pilihan::Balik(i) => format!("balik arah jalan {} mulai bench ini", nm(i).0),
                Pilihan::SbUjung(i) => format!("{} switchback di ujung bench ini (jalan {})", if nm(i).1 { "hapus" } else { "pasang" }, nm(i).0),
            };
            format!("Pilihan jalan lain lebih baik: {n} → bisa turun sampai RL {} (sekarang RL {}), lantai akhir {} m² (sekarang {} m²).", f1(*z2), f1(*z), nf(*a2), nf(*a))
        }
    };
    format!("Saran: {t}")
}

fn uji(nm: &str, d: &Value) -> Vec<String> {
    let t0 = std::time::Instant::now();
    let mut pj = umum::json("stage/stg.pit.json");
    for (k, v) in d["pj"].as_object().unwrap() {
        if k == "prm" {
            for (a, b) in v.as_object().unwrap() {
                pj["prm"][a] = b.clone();
            }
        } else {
            pj[k] = v.clone();
        }
    }
    let mut k = Konteks::dari_pit(&pj).expect("konteks");
    if pj["mode"] == "stage" {
        k = k.staging().expect("staging");
    }
    if let Some(p) = d["pola"].as_str() {
        k.rpat = p.into();
    }
    let op = Opsi::default();
    let mut e = Vec::new();
    let o: Vec<f64> = d["O"].as_array().unwrap().iter().map(f).collect();
    let mut ib = match Ib::mulai(&k, &op) {
        Ok(i) => i,
        Err(g) => return vec![format!("{nm} mulai: {g}")],
    };
    let lk = d["lk"].as_array().unwrap();
    cek_lihat(&ib.lihat(), &lk[0], &o, &mut e, &format!("{nm} mulai"));
    for (i, (x, y)) in d["op"].as_array().unwrap().iter().zip(&lk[1..]).enumerate() {
        let di = format!("{nm} #{} {}", i + 1, x[0].as_str().unwrap());
        let u = x[1].as_u64().unwrap_or(0) as usize;
        let mut pesan: Option<String> = None;
        let r: Result<(), String> = match x[0].as_str().unwrap() {
            "terima" => ib.terima().map(|_| ()),
            "batal" => ib.batalkan().map(|_| ()),
            "auto" => ib.otomatis().map(|_| ()),
            "udara" => ib.lewati_udara(),
            "on" => ib.ramp_aktif(u, x[2] == true),
            "balik" => ib.ramp_pilih(Pilihan::Balik(u)),
            "sbu" => ib.ramp_pilih(Pilihan::SbUjung(u)),
            "sbhapus" => ib.ramp_sb_hapus(u),
            "sb" => ib.tambah_sb(p2(&x[1])),
            "arah" => ib.arah_jalan(p2(&x[1]), p2(&x[2])),
            "bentuk" => ib.ubah_bentuk(None),
            "cincin" => ib.ubah_bentuk(Some(&[cincin(&x[1])])),
            "zona" => ib.zona_tambah(cincin(&x[1])).map(|_| ()),
            "zonahapus" => ib.zona_hapus(u),
            "seret" => {
                let mut r = ib.bentuk_awal();
                if r != mentah(&y["ring"]) {
                    e.push(format!("{di}: cincin awal beda"));
                }
                let j = x[2].as_u64().unwrap() as usize;
                r[u][j][0] += f(&x[3]);
                r[u][j][1] += f(&x[4]);
                ib.ubah_bentuk(Some(&r))
            }
            "saran" => {
                let l = ib.pandang();
                let Some(l) = l else {
                    if y["L"].is_object() {
                        e.push(format!("{di}: tidak ada pandangan"));
                    }
                    continue;
                };
                let q = &y["L"];
                if (l.n as f64, l.z, l.stop, l.jalan) != (f(&q["n"]), f(&q["z"]), q["stop"].as_str().unwrap_or(""), q["road"] == true) || !dekat(l.luas, f(&q["area"])) || !dekat(l.lebar, f(&q["w"])) || l.lantai != mentah(&q["floor"]) {
                    e.push(format!("{di}: pandangan {} {} {} {} {} vs {} {} {} {} {}", l.n, l.z, l.stop, l.luas, l.lebar, q["n"], q["z"], q["stop"], q["area"], q["w"]));
                }
                let dj = y["D"].as_array().map(|a| [f(&a[0]), f(&a[1]), f(&a[2]), f(&a[3])]);
                if l.jarak.is_some() != dj.is_some() || l.jarak.zip(dj).is_some_and(|(a, b)| (0..4).any(|i| !dekat(a[i], b[i]))) {
                    e.push(format!("{di}: jarak {:?} vs {dj:?}", l.jarak));
                }
                let mut s = ib.saran(&l, f(&y["V0"]), f(&x[1]));
                s.extend(ib.pilihan(&l).into_iter().filter_map(|p| ib.bandingkan(&l, p)));
                let v = ib.lihat();
                let s: Vec<String> = s.iter().map(|q| teks(q, &|i| (v.ramps[i].nm.clone(), v.ramps[i].sb_end))).collect();
                let h: Vec<&str> = y["S"].as_array().unwrap().iter().filter_map(|q| q.as_str()).collect();
                if s != h {
                    e.push(format!("{di}: saran\n   {s:?}\n   {h:?}"));
                }
                continue;
            }
            q => panic!("perintah {q}"),
        };
        if let Err(g) = r {
            pesan = Some(g);
        }
        if pesan.as_deref() != y["alert"].as_str() {
            e.push(format!("{di}: pesan {pesan:?} vs {}", y["alert"]));
        }
        cek_lihat(&ib.lihat(), y, &o, &mut e, &di);
        if e.len() > 6 {
            return e;
        }
    }
    let a = &d["akhir"];
    match ib.hasil() {
        Err(g) => e.push(format!("{nm} akhir: {g}")),
        Ok(h) => {
            let b = a["B"].as_array().unwrap();
            if h.bench.len() != b.len() || !h.bench.iter().zip(b).all(|(p, q)| p.zt == f(&q["zt"]) && paths(&p.toe) == mentah(&q["toe"]) && paths(&p.crest) == mentah(&q["crest"])) {
                e.push(format!("{nm} akhir: bench {} vs {}", h.bench.len(), b.len()));
            }
            let s = a["S"].as_array().unwrap();
            if h.s.len() != s.len() {
                e.push(format!("{nm} akhir: string {} vs {}", h.s.len(), s.len()));
            }
            for (i, (p, q)) in h.s.iter().zip(s).enumerate() {
                let t: Vec<[f64; 3]> = q["pts"].as_array().unwrap().iter().map(|p| [f(&p[0]), f(&p[1]), f(&p[2])]).collect();
                if p.t != q["t"].as_str().unwrap() || p.pts != t {
                    e.push(format!("{nm} akhir: string {i} {} {} ({} titik) vs {} {} ({} titik)", p.t, p.z, p.pts.len(), q["t"], q["z"], t.len()));
                    break;
                }
            }
            let w: Vec<&str> = a["warn"].as_array().unwrap().iter().filter_map(|w| w.as_str()).collect();
            if h.warn != w {
                e.push(format!("{nm} akhir: peringatan\n   {:?}\n   {w:?}", h.warn));
            }
        }
    }
    println!("{nm}: {} perintah · {} bench · {} ms", d["op"].as_array().unwrap().len(), a["B"].as_array().unwrap().len(), t0.elapsed().as_millis());
    e
}

#[test]
fn bench_demi_bench_sama_dengan_html() {
    umum::kunci_baru();
    let d = umum::json(&std::env::var("KUNCI").unwrap_or("ib/ib.json".into()));
    let only = std::env::var("ONLY").ok();
    let q: Vec<(&String, &Value)> = d.as_object().unwrap().iter().filter(|(k, _)| only.as_ref().is_none_or(|o| o.split(',').any(|x| x == *k))).collect();
    assert!(!q.is_empty());
    let e: Vec<String> = std::thread::scope(|s| {
        let h: Vec<_> = q.iter().map(|(k, v)| s.spawn(move || uji(k, v))).collect();
        h.into_iter().flat_map(|h| h.join().unwrap_or_else(|_| vec!["panik".into()])).collect()
    });
    assert!(e.is_empty(), "{}", e.join("\n"));
}
