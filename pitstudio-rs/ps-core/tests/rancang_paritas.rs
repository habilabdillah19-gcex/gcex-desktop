//! a11 Rancang Otomatis: daftar kandidat, angka, skor, peringatan, dan pit hasil *Pakai* sama dengan HTML; pola "Lurus bebas"
//! mode Batas topo (lineRamps) menghasilkan pit yang sama. Kunci `data/rancang/rancang.json.gz` (`ekspor_rancang.js`).
mod umum;
use ps_core::desain::rancang::{self, Pilihan};
use ps_core::desain::{Hasil, Konteks, Opsi, buat_pit};
use serde_json::Value;
use std::sync::atomic::{AtomicBool, AtomicUsize};

fn dekat(a: f64, b: &Value) -> bool {
    match b.as_f64() {
        Some(b) => (a - b).abs() <= 1e-6 * b.abs().max(1.0),
        None => !a.is_finite(),
    }
}
fn nama(s: &str) -> String {
    s.replace("Lurus + sb", "Lurus + switchback").replace(" jj", " jarum jam")
}
fn teks(v: &Value) -> Vec<String> {
    v.as_array().into_iter().flatten().filter_map(|w| w.as_str().map(String::from)).collect()
}
fn banding_string(h: &Hasil, s: &Value, e: &mut Vec<String>, nm: &str) {
    let q = s.as_array().unwrap();
    if h.s.len() != q.len() {
        e.push(format!("{nm}: {} string ≠ {}", h.s.len(), q.len()));
        return;
    }
    for (i, (a, b)) in h.s.iter().zip(q).enumerate() {
        let p = b["p"].as_array().unwrap();
        let mut d = if a.pts.len() == p.len() && b["t"] == a.t.as_str() { 0.0f64 } else { f64::INFINITY };
        for (x, y) in a.pts.iter().zip(p) {
            for k in 0..3 {
                d = d.max((x[k] - y[k].as_f64().unwrap_or(f64::NAN)).abs());
            }
        }
        if !(d <= 1e-6) {
            e.push(format!("{nm}: string {i} {} RL {} ({} titik) ≠ {} ({} titik), beda {d}", a.t, a.z, a.pts.len(), b["t"], p.len()));
        }
    }
}

fn uji(nm: &str, sk: &Value) -> Vec<String> {
    let mut pj = if sk["pit"].is_object() { sk["pit"].clone() } else { umum::json("proyek/k.pit.json") };
    pj["rOn"] = true.into();
    if sk["base"].is_object() {
        pj["base"] = sk["base"].clone();
        pj["dir"] = sk.get("dir").cloned().unwrap_or(1.into());
    }
    if sk["free"] == 1 {
        pj["rpat"] = "free".into();
    }
    let mut k = Konteks::dari_pit(&pj).unwrap();
    if sk["stage"] == 1 {
        k = k.staging().unwrap();
    }
    let mut e = Vec::new();
    if sk["free"] == 1 {
        let op = Opsi::default();
        let h = buat_pit(&k, &op).unwrap();
        banding_string(&h, &sk["S"], &mut e, nm);
        let html = sk["html"].as_str().unwrap().split_whitespace().collect::<Vec<_>>().join(" ");
        for w in h.warn.iter().filter(|w| w.contains("lurus") || w.contains("ramp")) {
            if !html.contains(w.trim_start_matches(['ℹ', '⚠', ' '])) {
                e.push(format!("{nm}: peringatan tidak ada di HTML: {w}"));
            }
        }
        println!("{nm}: {} string, {} ruas jalan", h.s.len(), h.jalan.len());
        return e;
    }
    let t0 = std::time::Instant::now();
    let r = rancang::jalankan(&k, &Pilihan::default(), 3, &AtomicUsize::new(0), &AtomicBool::new(false)).unwrap();
    let (s, bi) = rancang::skor_semua(&r, k.num("rG") / 100.0);
    let q = sk["rows"].as_array().unwrap();
    println!("{nm}: {} kandidat {:.1} dtk, terbaik {}", r.len(), t0.elapsed().as_secs_f64(), bi.map_or("-", |i| r[i].k.nama.as_str()));
    if r.len() != q.len() {
        return vec![format!("{nm}: {} kandidat ≠ {}", r.len(), q.len())];
    }
    for ((a, sa), b) in r.iter().zip(&s).zip(q) {
        let n = format!("{nm} · {}", a.k.nama);
        if a.k.nama != nama(b["nm"].as_str().unwrap()) || a.k.mode != b["mode"].as_str() {
            e.push(format!("{n} ≠ {}", b["nm"]));
        }
        let v = match (&a.nilai, b["err"].as_str()) {
            (Ok(v), None) => v,
            (Err(x), Some(y)) if x == y => continue,
            (x, y) => {
                e.push(format!("{n}: {:?} ≠ {y:?}", x.as_ref().map(|v| v.vol)));
                continue;
            }
        };
        // HTML galat menilai kandidat yang jalannya tidak terbentuk sama sekali (roadCheck null): tidak dibandingkan
        if b["s"] != "galat" && *sa != b["s"].as_f64() {
            e.push(format!("{n}: skor {sa:?} ≠ {}", b["s"]));
        }
        for (k, x, y) in [
            ("lantai", v.lantai, &b["floor"]),
            ("zr", v.zr, &b["zr"]),
            ("langsung", v.langsung.unwrap_or(f64::NAN), &b["direct"]),
            ("vol", v.vol, &b["vol"]),
            ("akses", v.tanpa_akses, &b["noAcc"]),
        ] {
            if !dekat(x, y) {
                e.push(format!("{n}: {k} {x} ≠ {y}"));
            }
        }
        if b["q"].is_object() {
            for (k, x, y) in [
                ("panjang", v.panjang, &b["q"]["len"]),
                ("kemiringan", v.grade, &b["q"]["g"]),
                ("bertumpuk", v.tumpuk as f64, &b["q"]["ovl"]),
                ("sb", v.sb as f64, &b["sb"]),
                ("putus", v.putus as f64, &b["brk"]),
                ("tidak rata", v.off, &b["off"]),
            ] {
                if !dekat(x, y) && !(k == "panjang" && (x - y.as_f64().unwrap_or(f64::NAN)).abs() < 0.51) {
                    e.push(format!("{n}: {k} {x} ≠ {y}"));
                }
            }
        }
        if v.miss != b["miss"].as_bool().unwrap_or(false) || v.warn != teks(&b["warn"]) {
            e.push(format!("{n}: peringatan {:#?} ≠ {:#?}", v.warn, teks(&b["warn"])));
        }
        if let Some(m) = a.k.masuk {
            let x = &b["entry"];
            if !dekat(m.pt[0], &x["pt"][0]) || !dekat(m.pt[1], &x["pt"][1]) || !dekat(m.dir, &x["dir"]) || !dekat(m.dicoba as f64, &x["n"]) {
                e.push(format!("{n}: pintu {m:?} ≠ {x}"));
            }
        }
    }
    if sk["use"].is_object() {
        let u = &sk["use"];
        if bi != u["i"].as_u64().map(|i| i as usize) {
            e.push(format!("{nm}: terbaik {bi:?} ≠ {}", u["i"]));
            return e;
        }
        let c = &r[bi.unwrap()].k;
        banding_string(&rancang::pakai(&k, c).unwrap(), &u["S"], &mut e, &format!("{nm} pakai"));
        // pengaturan yang ditulis ke project = keadaan HTML sesudah auUse
        rancang::ke_project(c, &mut pj);
        let k2 = Konteks::dari_pit(&pj).unwrap();
        let p = |v: Option<[f64; 2]>, u: &Value| v.map_or(u.is_null(), |v| dekat(v[0], &u[0]) && dekat(v[1], &u[1]));
        if u["rpat"] != k2.rpat.as_str() || k2.balik != (u["rflip"] == -1) || !p(k2.base.rs, &u["rs"]) || !p(k2.base.rv, &u["rv"]) {
            e.push(format!("{nm}: project {} {} {:?} {:?} ≠ {} {} {} {}", k2.rpat, k2.balik, k2.base.rs, k2.base.rv, u["rpat"], u["rflip"], u["rs"], u["rv"]));
        }
    }
    e
}

#[test]
fn rancang_otomatis_sama_dengan_html() {
    umum::kunci_baru();
    let k = umum::json("rancang/rancang.json");
    let pilih = std::env::var("ONLY").unwrap_or_default();
    let e: Vec<String> = k.as_object().unwrap().iter().filter(|q| pilih.is_empty() || pilih == *q.0).flat_map(|(n, s)| uji(n, s)).collect();
    assert!(e.is_empty(), "\n{}", e.iter().take(30).cloned().collect::<Vec<_>>().join("\n"));
}
