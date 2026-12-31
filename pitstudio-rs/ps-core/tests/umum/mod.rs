//! Pembaca fikstur uji bersama. Fikstur besar disimpan ter-gzip (`<nama>.gz`) agar repo tetap kecil:
//! `byte("x.json")` membaca `data/x.json` bila ada, bila tidak `data/x.json.gz` didekompresi.
#![allow(dead_code)]
use std::io::Read;
use std::path::PathBuf;

pub fn data() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data")
}

pub fn byte(rel: &str) -> Vec<u8> {
    let p = data().join(rel);
    if p.exists() {
        return std::fs::read(p).unwrap();
    }
    let gz = data().join(format!("{rel}.gz"));
    let f = std::fs::File::open(&gz).unwrap_or_else(|e| panic!("{}: {e}", gz.display()));
    let mut v = Vec::new();
    flate2::read::GzDecoder::new(f).read_to_end(&mut v).unwrap();
    v
}

static KUNCI_BARU: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// Kunci direkam dari HTML ≥ 0.1.48 (cincin tidak lagi runtuh). Dipanggil di awal SETIAP uji pada berkas uji itu, sebelum `json`.
#[allow(dead_code)]
pub fn kunci_baru() {
    KUNCI_BARU.store(true, std::sync::atomic::Ordering::Relaxed);
}

/// Kunci paritas (rekaman HTML): cincin string tanpa titik tetap juga runtuh seperti di HTML selama uji ini.
pub fn json(rel: &str) -> serde_json::Value {
    ps_core::desain::CINCIN_RUNTUH_SEPERTI_HTML.store(!KUNCI_BARU.load(std::sync::atomic::Ordering::Relaxed), std::sync::atomic::Ordering::Relaxed);
    let mut v = serde_json::from_slice(&byte(rel)).unwrap();
    null_seperti_html(&mut v);
    v
}

/// Kunci direkam dari project yang dibuka ulang di HTML, yang membaca isian kosong (`null`) sebagai 0 (`isFinite(null)`); mesin
/// native membacanya sebagai kosong (MIGRASI.md). Supaya keduanya dibandingkan pada masukan yang sama, `null` pada aturan RL,
/// zona, dan RL area ditulis 0 di sini.
pub fn null_seperti_html(v: &mut serde_json::Value) {
    use serde_json::Value;
    match v {
        Value::Array(a) => a.iter_mut().for_each(null_seperti_html),
        Value::Object(o) => {
            let kunci: &[&str] = if o.contains_key("z0") && o.contains_key("z1") {
                &["z0", "z1", "A", "B", "N", "_B"]
            } else if o.contains_key("src") {
                &["z", "zTop", "zBot", "w"]
            } else {
                &[]
            };
            for k in kunci {
                if let Some(q) = o.get_mut(*k).filter(|q| q.is_null()) {
                    *q = 0.into();
                }
            }
            o.values_mut().for_each(null_seperti_html);
        }
        _ => {}
    }
}

/// berkas .mdl siap dibaca `mdl::baca_mdl` (Read + Seek)
pub fn mdl(rel: &str) -> std::io::Cursor<Vec<u8>> {
    std::io::Cursor::new(byte(rel))
}

/// Model yang sama, ditulis seluruhnya dalam sub-blok minimum (blok gabungan dipecah).
pub fn pecah(m: &ps_core::mdl::ModelBlok) -> ps_core::mdl::ModelBlok {
    let s = m.sub_min();
    let mut o = (vec![], vec![], vec![], vec![]);
    for b in 0..m.n {
        let (p, l) = ([m.x[b], m.y[b], m.z[b]], [m.sx[b] as f64, m.sy[b] as f64, m.sz[b] as f64]);
        let n = [0, 1, 2].map(|k| (l[k] / s[k]).round() as usize);
        for i in 0..n[0] * n[1] * n[2] {
            let q = [i / (n[1] * n[2]), i / n[2] % n[1], i % n[2]];
            let c = |k: usize| p[k] - l[k] / 2.0 + (q[k] as f64 + 0.5) * l[k] / n[k] as f64;
            o.0.push(c(0));
            o.1.push(c(1));
            o.2.push(c(2));
            o.3.push(b);
        }
    }
    let n = o.0.len();
    let num = m.num.iter().map(|(k, v)| (k.clone(), o.3.iter().map(|&b| v[b]).collect())).collect();
    ps_core::mdl::ModelBlok::dari_larik(o.0, o.1, o.2, vec![s[0] as f32; n], vec![s[1] as f32; n], vec![s[2] as f32; n], num)
}
