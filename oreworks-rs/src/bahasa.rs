//! Pilihan bahasa antarmuka (port penerjemah waktu-jalan Ore Works HTML 0.30 – 0.40: `KAMUS`, `POLA`, `tr`, `trPola`,
//! `baku`). Bahasa Indonesia = teks asli. Teks dicocokkan ke kamus dengan angka diganti `#` (angka asli disisipkan
//! kembali berurutan). Kamus diambil dari HTML (`alat/kamus_dari_html.js` → `aset/kamus.json.gz`).

use regex::Regex;
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock, RwLock};

/// (kunci, nama, singkatan) — HTML `LANG`
pub const BAHASA: [(&str, &str, &str); 5] = [
    ("id", "Bahasa Indonesia", "ID"),
    ("en", "English (US)", "EN"),
    ("gb", "English (UK)", "UK"),
    ("es", "Español", "ES"),
    ("su", "Basa Sunda", "SU"),
];

struct Kamus {
    kata: HashMap<String, [String; 4]>,
    pola: Vec<(Regex, [String; 4])>,
    angka: Regex,
}

fn kamus() -> &'static Kamus {
    static K: OnceLock<Kamus> = OnceLock::new();
    K.get_or_init(|| {
        use std::io::Read;
        let mut s = String::new();
        let _ = flate2::read::GzDecoder::new(&include_bytes!("../aset/kamus.json.gz")[..]).read_to_string(&mut s);
        let j: serde_json::Value = serde_json::from_str(&s).unwrap_or_default();
        let empat = |v: &serde_json::Value| -> Option<[String; 4]> {
            let a = v.as_array()?;
            Some([0, 1, 2, 3].map(|i| a.get(i).and_then(|x| x.as_str()).unwrap_or("").to_string()))
        };
        let kata = j["kamus"].as_object().map(|m| m.iter().filter_map(|(k, v)| Some((k.clone(), empat(v)?))).collect()).unwrap_or_default();
        let pola = j["pola"].as_array().map(|a| a.iter().filter_map(|p| Some((Regex::new(p[0].as_str()?).ok()?, empat(&p[2])?))).collect()).unwrap_or_default();
        Kamus { kata, pola, angka: Regex::new(r"\d+(?:[.,]\d+)*").unwrap() }
    })
}

static AKTIF: RwLock<usize> = RwLock::new(0);
static CACHE: Mutex<Option<HashMap<String, Option<String>>>> = Mutex::new(None);

/// indeks bahasa (0 = Indonesia)
pub fn aktif() -> usize {
    AKTIF.read().map(|g| *g).unwrap_or(0)
}

pub fn indeks(k: &str) -> usize {
    BAHASA.iter().position(|b| b.0 == k).unwrap_or(0)
}

/// pasang bahasa (kunci `id` / `en` / `gb` / `es` / `su`; tak dikenal = Indonesia) dan kait terjemahan egui
pub fn pasang(k: &str) {
    if let Ok(mut g) = AKTIF.write() {
        *g = indeks(k);
    }
    if let Ok(mut c) = CACHE.lock() {
        *c = None;
    }
    if let Ok(mut h) = eframe::egui::TERJEMAH.write() {
        *h = Some(tr_cache);
    }
}

fn tr_cache(s: &str) -> Option<String> {
    if aktif() == 0 {
        return None;
    }
    if let Ok(mut c) = CACHE.lock() {
        let m = c.get_or_insert_with(HashMap::new);
        if let Some(v) = m.get(s) {
            return v.clone();
        }
        let v = tr(s);
        if m.len() > 20_000 {
            m.clear();
        }
        m.insert(s.to_string(), v.clone());
        return v;
    }
    tr(s)
}

/// teks dalam bahasa aktif, atau aslinya (`owTr`)
pub fn t(s: &str) -> String {
    tr_cache(s).unwrap_or_else(|| s.to_string())
}

fn tepi(s: &str) -> (&str, &str) {
    let a = &s[..s.len() - s.trim_start().len()];
    let b = &s[s.trim_end().len()..];
    (a, b)
}

/// `tr`: None = tidak ada terjemahan
pub fn tr(s: &str) -> Option<String> {
    tr_di(s, aktif())
}

fn tr_di(s: &str, l: usize) -> Option<String> {
    if l == 0 {
        return None;
    }
    let ix = l - 1;
    let t = s.split_whitespace().collect::<Vec<_>>().join(" ");
    if t.is_empty() || !t.chars().any(|c| c.is_ascii_alphabetic()) {
        return None;
    }
    let k = kamus();
    let nums: Vec<&str> = k.angka.find_iter(&t).map(|m| m.as_str()).collect();
    let kunci = k.angka.replace_all(&t, "#");
    let (mut e, mut tn) = (k.kata.get(kunci.as_ref()), false);
    if e.is_none() {
        if let Some(x) = k.kata.get(&format!("# · {kunci}")) {
            e = Some(x);
            tn = true;
        }
    }
    let (a, b) = tepi(s);
    let Some(e) = e else {
        let q = tr_pola(&t, l)?;
        return Some(format!("{a}{}{b}", baku(&q, l)));
    };
    let mut src = e[ix].clone();
    if tn {
        src = Regex::new(r"^#\s*·\s*").unwrap().replace(&src, "").into_owned();
    }
    let mut i = 0;
    let mut o = String::with_capacity(src.len());
    for c in src.chars() {
        if c == '#' && i < nums.len() {
            o.push_str(nums[i]);
            i += 1;
        } else {
            o.push(c);
        }
    }
    Some(format!("{a}{}{b}", baku(&o, l)))
}

/// `trPola`: pola dengan nama dinamis, lalu (en / gb) teks gabungan `a · b · c` per bagian
fn tr_pola(t: &str, l: usize) -> Option<String> {
    let en = l == 1 || l == 2;
    // bagian sederhana POLA2 HTML
    if en {
        if let Some(x) = t.strip_prefix("✓ ") {
            return tr_di(x, l).map(|q| format!("✓ {}", q.trim()));
        }
        if let Some(x) = t.strip_prefix("Kadar ") {
            if !x.contains(' ') {
                return Some(format!("{x} grade"));
            }
        }
        if let Some(x) = t.strip_suffix(" (cabang)") {
            return Some(format!("{x} (branch)"));
        }
        if let Some(x) = t.strip_prefix("Tampilkan ") {
            let q = tr_di(x, l);
            return Some(format!("Show {}", q.as_deref().map(str::trim).unwrap_or(x)));
        }
    }
    let k = kamus();
    for (r, v) in &k.pola {
        if r.is_match(t) {
            return Some(r.replace(t, v[l - 1].as_str()).into_owned());
        }
    }
    if en && t.contains(" · ") {
        let mut ubah = false;
        let o: Vec<String> = t
            .split(" · ")
            .map(|x| match tr_di(x, l) {
                Some(q) => {
                    ubah = true;
                    q.trim().to_string()
                }
                None => x.to_string(),
            })
            .collect();
        if ubah {
            return Some(o.join(" · "));
        }
    }
    None
}

/// `baku`: istilah baku Inggris (Leapfrog / JORC) pada keluaran en / gb
fn baku(s: &str, l: usize) -> String {
    if l != 1 && l != 2 {
        return s.to_string();
    }
    static R: OnceLock<Vec<(Regex, &'static str)>> = OnceLock::new();
    let r = R.get_or_init(|| {
        [
            (r"\b([Dd])rill holes\b", "${1}rillholes"),
            (r"\b([Dd])rill hole\b", "${1}rillhole"),
            (r"\bDrill data\b", "Drillhole data"),
            (r"\bdrill data\b", "drillhole data"),
            (r"\b([Dd])rill dataset", "${1}rillhole dataset"),
            (r"\b(GC|[Ee]xploration|[Pp]roposed|[Aa]ll|existing|[Aa]ssayed|[Cc]hannel|campaign) holes\b", "${1} drillholes"),
            (r"(\d[\d.,]*) holes\b", "${1} drillholes"),
            (r"^Holes\b", "Drillholes"),
            (r"\bSlicing\b", "Slice"),
        ]
        .into_iter()
        .map(|(a, b)| (Regex::new(a).unwrap(), b))
        .collect()
    });
    let mut o = s.to_string();
    for (re, g) in r {
        o = re.replace_all(&o, *g).into_owned();
    }
    o
}

#[cfg(test)]
mod uji {
    use super::*;

    #[test]
    fn kamus_termuat_dan_pola_terkompilasi() {
        let k = kamus();
        assert!(k.kata.len() > 2000, "{}", k.kata.len());
        assert_eq!(k.pola.len(), 29);
    }

    #[test]
    fn terjemah_seperti_html() {
        assert_eq!(tr_di("Kontras tinggi", 0), None);
        assert_eq!(tr_di("Kontras tinggi", 1).as_deref(), Some("High contrast"));
        assert_eq!(tr_di("Kontras tinggi", 3).as_deref(), Some("Alto contraste"));
        assert_eq!(tr_di("Kontras tinggi", 4).as_deref(), Some("Kontras luhur"));
        // spasi tepi dipertahankan, spasi dalam dirapatkan
        assert_eq!(tr_di("  Garis   penampang ", 1).as_deref(), Some("  Section line "));
        // angka → '#' → disisipkan kembali
        let k = kamus();
        let (kunci, v) = k.kata.iter().find(|(k, v)| k.matches('#').count() == 1 && v[0].contains('#') && !k.starts_with("# ")).unwrap();
        let s = kunci.replace('#', "12,5");
        assert_eq!(tr_di(&s, 1).unwrap(), baku(&v[0].replace('#', "12,5"), 1));
        // tanpa huruf / tak dikenal
        assert_eq!(tr_di("12 / 34", 1), None);
        assert_eq!(tr_di("xyz tidak ada di kamus qq", 1), None);
        // pola dinamis
        assert_eq!(tr_di("Set \"A\" dihapus.", 1).as_deref(), Some("Set \"A\" deleted."));
        // gabungan ' · ' per bagian (en)
        assert_eq!(tr_di("Kontras tinggi · Garis penampang", 1).as_deref(), Some("High contrast · Section line"));
        // istilah baku
        assert_eq!(baku("3 holes · Drill data · Slicing", 1), "3 drillholes · Drillhole data · Slice");
        assert_eq!(baku("Drill holes", 3), "Drill holes");
    }

    #[test]
    fn kait_egui_menerjemahkan_teks_widget() {
        use eframe::egui;
        let ctx = egui::Context::default();
        let teks = |w: egui::WidgetText| -> String {
            let mut o = String::new();
            let _ = ctx.run_ui(Default::default(), |ui| {
                o = w.clone().into_galley(ui, None, 500.0, egui::TextStyle::Body).text().to_string();
            });
            o
        };
        pasang("en");
        assert_eq!(teks("Kontras tinggi".into()), "High contrast");
        assert_eq!(teks(egui::RichText::new("Garis penampang").strong().into()), "Section line");
        pasang("id");
        assert_eq!(teks("Kontras tinggi".into()), "Kontras tinggi");
    }
}
