//! Bahasa antarmuka: Indonesia (teks sumber) · English · Español · Basa Sunda.
//! Kamus `kamus.tsv` (kunci Indonesia → EN, ES, SU) memakai kamus I18N Pit Studio HTML untuk teks yang sama,
//! ditambah teks khusus versi native. Teks tanpa terjemahan tampil dalam bahasa Indonesia.
//! Pilihan bahasa disimpan di `PitStudio_bahasa.txt` di samping .exe (portable, tanpa registry).

use std::collections::HashMap;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicUsize, Ordering};

pub const NAMA: [&str; 4] = ["Bahasa Indonesia", "English", "Español", "Basa Sunda"];
const KODE: [&str; 4] = ["id", "en", "es", "su"];
static BHS: AtomicUsize = AtomicUsize::new(0);

fn kamus() -> &'static HashMap<&'static str, [&'static str; 3]> {
    static K: OnceLock<HashMap<&'static str, [&'static str; 3]>> = OnceLock::new();
    K.get_or_init(|| {
        let lepas = |s: &str| -> &'static str { Box::leak(s.replace("\\n", "\n").into_boxed_str()) };
        include_str!("kamus.tsv")
            .lines()
            .filter_map(|l| {
                let p: Vec<&str> = l.split('\t').collect();
                (p.len() == 4).then(|| (lepas(p[0]), [lepas(p[1]), lepas(p[2]), lepas(p[3])]))
            })
            .collect()
    })
}

pub fn bahasa() -> usize {
    BHS.load(Ordering::Relaxed)
}

fn berkas() -> Option<std::path::PathBuf> {
    std::env::current_exe().ok().map(|p| p.with_file_name("PitStudio_bahasa.txt"))
}

/// Ganti bahasa dan simpan pilihan (bila folder .exe bisa ditulis).
pub fn atur(i: usize) {
    let i = i.min(3);
    BHS.store(i, Ordering::Relaxed);
    if let Some(f) = berkas() {
        let _ = std::fs::write(f, KODE[i]);
    }
}

/// Baca pilihan bahasa tersimpan (dipanggil sekali saat mulai).
pub fn muat() {
    let k = berkas().and_then(|f| std::fs::read_to_string(f).ok()).unwrap_or_default();
    if let Some(i) = KODE.iter().position(|c| *c == k.trim()) {
        BHS.store(i, Ordering::Relaxed);
    }
}

/// Terjemahan teks antarmuka (kunci = teks Indonesia).
pub fn t(s: &'static str) -> &'static str {
    match bahasa() {
        0 => s,
        b => kamus().get(s).map(|v| v[b - 1]).filter(|v| !v.is_empty()).unwrap_or(s),
    }
}

/// Seperti `t` untuk teks yang bukan 'static (naskah demo): None = tanpa terjemahan / bahasa Indonesia.
pub fn t_opsi(s: &str) -> Option<&'static str> {
    let b = bahasa();
    (b > 0).then(|| kamus().get(s).map(|v| v[b - 1])).flatten().filter(|v| !v.is_empty())
}

/// Catatan mesin (teks jadi dari ps-core) yang cocok dengan templat `{}` di kamus → terjemahannya; selain itu apa adanya.
pub fn catatan(s: &str) -> String {
    const POLA: [&str; 4] = [
        "RL {}: sebagian lantai lebih sempit dari {} m / luas < {} m² dihentikan.",
        "Jalan {} keluar ke permukaan di RL {} (ujung atas jalan bertemu topografi).",
        "Tangga jalan RL {} → {} diratakan: dua ruas jalan diberi kemiringan menerus {}%.",
        "Jalan ke dalam gagal dibuat di bentuk ini (lantai RL {} tidak tercapai (berhenti di RL {})) — dipakai jalan ke luar (lantai tetap).",
    ];
    for p in POLA {
        let Some(en) = t_opsi(p) else { continue };
        let b: Vec<&str> = p.split("{}").collect();
        let Some(mut sisa) = s.strip_prefix(b[0]) else { continue };
        let mut arg = Vec::new();
        for q in &b[1..] {
            let Some(i) = (if q.is_empty() { Some(sisa.len()) } else { sisa.find(q) }) else { break };
            arg.push(sisa[..i].to_string());
            sisa = &sisa[i + q.len()..];
        }
        if arg.len() == b.len() - 1 && sisa.is_empty() {
            return isi(en, &arg);
        }
    }
    s.to_string()
}

/// Label periode kalender ("Mg 5 (1 Mei)") kata demi kata dalam bahasa antarmuka.
pub fn label_periode(s: &str) -> String {
    let kata = |w: &str| {
        let k = w.trim_matches(['(', ')']);
        if k.is_empty() { w.to_string() } else { w.replace(k, t_opsi(k).unwrap_or(k)) }
    };
    s.split(' ').map(kata).collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
pub fn ada(s: &str) -> bool {
    kamus().get(s).is_some_and(|v| v.iter().all(|x| !x.is_empty()))
}

/// Isi `{}` berurutan dengan argumen (pasangan `tr!`).
pub fn isi(tmpl: &str, args: &[String]) -> String {
    let mut o = String::with_capacity(tmpl.len() + 16);
    let mut it = args.iter();
    let mut rest = tmpl;
    while let Some(i) = rest.find("{}") {
        o.push_str(&rest[..i]);
        if let Some(a) = it.next() {
            o.push_str(a);
        }
        rest = &rest[i + 2..];
    }
    o.push_str(rest);
    o
}

/// Seperti `format!` dengan templat `{}` yang diterjemahkan.
macro_rules! tr {
    ($k:literal $(, $a:expr)* $(,)?) => {
        $crate::i18n::isi($crate::i18n::t($k), &[$(format!("{}", $a)),*])
    };
}
pub(crate) use tr;

#[cfg(test)]
mod uji {
    use super::*;

    /// setiap teks literal di `t("…")` dan `tr!("…")` harus ada di kamus (kecuali tanpa huruf, atau contoh di berkas ini)
    #[test]
    fn semua_teks_ada_di_kamus() {
        let k = kamus();
        let mut hilang = Vec::new();
        for f in std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/src")).unwrap() {
            let f = f.unwrap().path();
            let nama = f.file_name().unwrap().to_string_lossy().to_string();
            if !nama.ends_with(".rs") || nama == "i18n.rs" {
                continue;
            }
            let s = std::fs::read_to_string(&f).unwrap();
            for awal in ["t(", "tr!("] {
                for (i, _) in s.match_indices(awal) {
                    if s[..i].ends_with(|c: char| c.is_alphanumeric() || c == '_') {
                        continue;
                    }
                    let Some(r) = s[i + awal.len()..].trim_start().strip_prefix('"') else { continue };
                    let mut teks = String::new();
                    let mut c = r.chars();
                    while let Some(q) = c.next() {
                        match q {
                            '"' => break,
                            '\\' => match c.next() {
                                Some('n') => teks.push('\n'),
                                Some(x) => teks.push(x),
                                None => break,
                            },
                            _ => teks.push(q),
                        }
                    }
                    if teks.chars().filter(|c| c.is_alphabetic()).count() > 2 && !k.contains_key(teks.as_str()) {
                        hilang.push(format!("{nama}: {teks}"));
                    }
                }
            }
        }
        assert!(hilang.is_empty(), "belum ada di kamus.tsv:\n{}", hilang.join("\n"));
    }

    #[test]
    fn kamus_lengkap_dan_templat() {
        let k = kamus();
        assert!(k.len() > 150);
        for (id, v) in k {
            let n = id.matches("{}").count();
            for x in v {
                assert_eq!(x.matches("{}").count(), n, "jumlah {{}} beda: {id} → {x}");
            }
        }
        BHS.store(1, Ordering::Relaxed);
        assert_eq!(t("Laporan"), "Report");
        assert_eq!(tr!("{} blok · {} periode", 5, 3), "5 blocks · 3 periods");
        assert_eq!(t("teks tanpa kamus"), "teks tanpa kamus");
        BHS.store(0, Ordering::Relaxed);
        assert_eq!(tr!("{} blok", 2), "2 blok");
    }
}

#[cfg(test)]
mod uji_catatan {
    /// catatan mesin berbahasa Indonesia diterjemahkan; yang tidak dikenal tetap apa adanya
    #[test]
    fn catatan_mesin_diterjemahkan() {
        super::BHS.store(1, super::Ordering::Relaxed);
        let a = super::catatan("Jalan A keluar ke permukaan di RL 318.0 (ujung atas jalan bertemu topografi).");
        let b = super::catatan("Tangga jalan RL 279.4 → 279.7 diratakan: dua ruas jalan diberi kemiringan menerus 9.4%.");
        let c = super::catatan("lain");
        let d = super::label_periode("Mg 18 (3 Mei)");
        super::BHS.store(0, super::Ordering::Relaxed);
        assert_eq!(a, "Road A daylights at RL 318.0 (top of the road meets the topography).");
        assert_eq!(b, "Road step RL 279.4 → 279.7 smoothed: two road segments share a continuous 9.4% grade.");
        assert_eq!(c, "lain");
        assert_eq!(d, "Wk 18 (3 May)");
        assert_eq!(super::label_periode("Mg 18 (3 Mei)"), "Mg 18 (3 Mei)");
    }
}
