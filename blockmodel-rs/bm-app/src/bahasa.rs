//! Bahasa antarmuka: Indonesia (teks sumber), English (UK), English (US), Español, Basa Sunda.
//! `kamus.tsv` = kamus HTML 0.24.127 ditambah teks khusus versi native; kolom ID, EN-UK, ES, SU (EN-US diturunkan dari EN-UK).
//! Teks yang tidak ada di kamus tampil dalam bahasa Indonesia, seperti di HTML.
use std::cell::Cell;
use std::collections::HashMap;
use std::sync::OnceLock;

pub const BAHASA: [(&str, &str); 5] = [("id", "Bahasa Indonesia"), ("en-GB", "English (UK)"), ("en-US", "English (US)"), ("es", "Español"), ("su", "Basa Sunda")];
thread_local! {
    // dipakai hanya oleh thread jendela
    static KINI: Cell<usize> = const { Cell::new(0) };
}
pub fn kini() -> usize {
    KINI.get()
}
pub fn setel(kode: &str) {
    KINI.set(BAHASA.iter().position(|b| b.0 == kode).unwrap_or(0));
}

type Kamus = HashMap<String, [&'static str; 3]>;
pub fn kamus() -> &'static Kamus {
    static K: OnceLock<Kamus> = OnceLock::new();
    K.get_or_init(|| {
        include_str!("kamus.tsv")
            .lines()
            .filter_map(|l| {
                let p: Vec<&str> = l.split('\t').collect();
                (p.len() == 4 && !p[0].is_empty()).then(|| (p[0].to_string(), [p[1], p[2], p[3]]))
            })
            .collect()
    })
}
/// Ejaan Amerika dari kolom EN-UK (`tools/bahasa/buat_kamus.py`)
const AMERIKA: [(&str, &str); 10] = [("colour", "color"), ("Colour", "Color"), ("metre", "meter"), ("Metre", "Meter"), ("centre", "center"), ("Centre", "Center"), ("grey", "gray"), ("Grey", "Gray"), ("licence", "license"), ("Licence", "License")];
fn amerika(t: &str) -> String {
    AMERIKA.iter().fold(t.to_string(), |t, (a, b)| t.replace(a, b))
}

/// Angka di teks diganti `#`; angkanya dikembalikan berurutan.
fn pola(t: &str) -> (String, Vec<&str>) {
    let (mut o, mut l, mut i) = (String::new(), vec![], 0);
    let b = t.as_bytes();
    while i < b.len() {
        if b[i].is_ascii_digit() {
            let a = i;
            while i < b.len() && (b[i].is_ascii_digit() || (matches!(b[i], b'.' | b',') && b.get(i + 1).is_some_and(u8::is_ascii_digit))) {
                i += 1;
            }
            o.push('#');
            l.push(&t[a..i]);
        } else {
            let c = t[i..].chars().next().unwrap();
            o.push(c);
            i += c.len_utf8();
        }
    }
    (o, l)
}
fn isi(t: &str, l: &[&str]) -> String {
    let mut l = l.iter();
    t.chars().fold(String::with_capacity(t.len() + 8), |mut o, c| {
        match (c, l.as_slice().first()) {
            ('#', Some(n)) => {
                o.push_str(n);
                l.next();
            }
            _ => o.push(c),
        }
        o
    })
}
/// Teks inti: tanpa ikon di depan dan tanpa tanda baca di belakang; keduanya dikembalikan apa adanya.
fn inti(t: &str) -> [&str; 3] {
    let a = t.find(|c: char| c.is_alphanumeric() || c == '(').unwrap_or(t.len());
    let s = &t[a..];
    let z = s.trim_end_matches([':', '…', '.', ' ']).len();
    [&t[..a], &s[..z], &s[z..]]
}
fn cari(t: &str, b: usize) -> Option<String> {
    let k = kamus();
    let kol = [0, 0, 1, 2][b - 1];
    let ambil = |t: &str| k.get(t).map(|v| v[kol]).filter(|v| !v.is_empty());
    let r = ambil(t).map(String::from).or_else(|| {
        let [a, s, z] = inti(t);
        if s.is_empty() {
            return None;
        }
        if let Some(v) = ambil(s) {
            return Some(format!("{a}{v}{z}"));
        }
        let (p, l) = pola(s);
        ambil(&p).filter(|_| !l.is_empty()).map(|v| format!("{a}{}{z}", isi(v, &l)))
    })?;
    Some(if b == 2 { amerika(&r) } else { r })
}
/// Terjemahan ke bahasa yang dipilih. Teks yang tidak ada di kamus dicoba per baris, lalu per kalimat.
pub fn tr(t: impl Into<String>) -> String {
    let (t, b) = (t.into(), kini());
    if b == 0 || t.is_empty() {
        return t;
    }
    terjemah(&t, b)
}
fn terjemah(t: &str, b: usize) -> String {
    if let Some(r) = cari(t, b) {
        return r;
    }
    for p in ["\n", ". ", " · ", ": "] {
        if t.contains(p) {
            return t.split(p).map(|t| terjemah(t, b)).collect::<Vec<_>>().join(p);
        }
    }
    t.into()
}

#[cfg(test)]
mod uji {
    use super::*;

    #[test]
    fn kamus_utuh() {
        let k = kamus();
        assert!(k.len() > 900, "{}", k.len());
        assert_eq!(k.len(), include_str!("kamus.tsv").lines().filter(|l| !l.is_empty()).count(), "baris rusak atau ganda");
        for (id, v) in k {
            for x in v.iter().filter(|x| !x.is_empty()) {
                assert_eq!(x.matches('#').count(), id.matches('#').count(), "{id} → {x}");
            }
        }
    }
    #[test]
    fn terjemahan() {
        assert_eq!(tr("Simpan sekarang"), "Simpan sekarang");
        setel("en-GB");
        assert_eq!(tr("Langkah 3 / 11 · selesai"), "Step 3 / 11 · done");
        assert_eq!(tr("1.234 blok tampil"), "1.234 blocks shown");
        assert_eq!(tr("(warna kelas kadar)"), "(grade class colour)");
        assert_eq!(tr("Nama barang tidak dikenal"), "Nama barang tidak dikenal");
        assert_eq!(tr("⚠ Simpan sekarang…"), "⚠ Save now…");
        setel("en-US");
        assert_eq!(tr("(warna kelas kadar)"), "(grade class color)");
        setel("xx");
        assert_eq!((kini(), tr("Proyek").as_str()), (0, "Proyek"));
        assert_eq!(pola("RL 100,5 – 99 (3.200 blok)"), ("RL # – # (# blok)".into(), vec!["100,5", "99", "3.200"]));
        assert_eq!(isi("# / #", &["1", "2,5"]), "1 / 2,5");
    }
    /// Setiap teks tetap yang dikirim ke penerjemah ada di kamus; yang memuat isian program tidak diperiksa.
    #[test]
    fn semua_teks_tetap_diterjemahkan() {
        let r = regex::Regex::new(r#"\b(?:tr|butir|tebal|judul_seksi|penjelas|catatan|awas|utama)\((?:ui, )?"((?:[^"\\]|\\.)*)""#).unwrap();
        let mut kurang = vec![];
        for e in std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/src")).unwrap().flatten() {
            let n = e.file_name().into_string().unwrap();
            if !n.ends_with(".rs") || ["uji_ui.rs", "bahasa.rs"].contains(&&*n) {
                continue;
            }
            for c in r.captures_iter(&std::fs::read_to_string(e.path()).unwrap()) {
                let t = c[1].replace("\\\"", "\"").replace("\\n", "\n");
                if t.contains('{') {
                    continue;
                }
                fn ada(t: &str) -> bool {
                    cari(t, 1).is_some() || t.chars().filter(|c| c.is_alphabetic()).count() < 2 || ["\n", ". ", " · "].iter().any(|p| t.contains(p) && t.split(p).all(ada))
                }
                if !ada(&t) {
                    kurang.push(format!("{n}: {t}"));
                }
            }
        }
        assert!(kurang.is_empty(), "{} teks\n{}", kurang.len(), kurang.join("\n"));
    }
}
