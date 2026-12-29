//! Terjemahan ID → EN (port `terjemah` / `KAMUS` / `POLA` dari HTML). Kamus diekspor oleh tools/ekspor_skema.py ke data/kamus.json.
use regex::{Captures, Regex};
use std::collections::HashMap;
use std::sync::OnceLock;

type Fn2 = fn(&Captures, &dyn Fn(&str) -> String) -> String;
enum Rep { Teks(&'static str), Fn(Fn2) }

fn kamus() -> &'static HashMap<String, String> {
    static K: OnceLock<HashMap<String, String>> = OnceLock::new();
    K.get_or_init(|| serde_json::from_str(include_str!("../data/kamus.json")).expect("kamus.json"))
}

fn g<'a>(c: &'a Captures, i: usize) -> &'a str { c.get(i).map_or("", |m| m.as_str()) }

fn pola() -> &'static Vec<(Regex, Rep)> {
    static P: OnceLock<Vec<(Regex, Rep)>> = OnceLock::new();
    P.get_or_init(|| {
        let r = |s: &str| Regex::new(s).unwrap();
        let rs = |s: &str| regex::RegexBuilder::new(s).dot_matches_new_line(true).build().unwrap();
        use Rep::*;
        vec![
            (rs(r"^(\d{1,2}[.:]\d\d[.:]\d\d(?:\s?[AP]M)?\s+)(.*)$"), Fn(|c, t| format!("{}{}", g(c, 1), t(g(c, 2))))),
            (r(r"^Berkas dimuat: (.+)\.$"), Teks("File loaded: $1.")),
            (r(r"^Model: (.+) blok \((.+)\)\.$"), Teks("Model: $1 blocks ($2).")),
            (r(r"^(\S+) blok, (.+)$"), Teks("$1 blocks, $2")),
            (r(r"^Mulai: mode (\S+), harga (.+)\.$"), Fn(|c, t| format!("Start: {} mode, price {}.", t(g(c, 1)), g(c, 2)))),
            (r(r"^Selesai (\S+) s; (\S+) simpul, (\S+) pola busur, cut-off (\S+?)(?:, (\S+) kali min-cut)?\.$"), Fn(|c, _| format!("Finished {} s; {} nodes, {} arc patterns, cut-off {}{}.", g(c, 1), g(c, 2), g(c, 3), g(c, 4), if g(c, 5).is_empty() { String::new() } else { format!(", {} min-cut solves", g(c, 5)) }))),
            (r(r"^Selesai dalam (\S+) detik: (\d+) shell\.$"), Teks("Finished in $1 s: $2 shell(s).")),
            (r(r"^Selesai dalam (\S+) detik: tidak ada shell yang memenuhi syarat\.$"), Teks("Finished in $1 s: no shell meets the criteria.")),
            (r(r"^CSV: grid (\S+), blok (.+) m, (\S+) blok berisi\.$"), Teks("CSV: grid $1, blocks $2 m, $3 filled blocks.")),
            (r(r"^Grid: (\S+) blok (\S+) m, origin (.+)\.$"), Teks("Grid: $1 blocks $2 m, origin $3.")),
            (r(r"^Wilayah dari (.+): poligon (\d+) titik, luas (.+) m²\.$"), Fn(|c, _| format!("Area from {}: polygon {} points, area {} m².", if g(c, 1) == "digitasi" { "digitizing" } else { g(c, 1) }, g(c, 2), g(c, 3)))),
            (r(r"^Wilayah poligon digitasi: (\d+) titik, (.+) m²\.$"), Teks("Digitized area polygon: $1 points, $2 m².")),
            (r(r"^Wilayah: X (.+), Y (.+)\.$"), Teks("Area: X $1, Y $2.")),
            (r(r"^Poligon butuh minimal 3 titik \(baru (\d+)\)\. Tambah titik atau Esc untuk batal\.$"), Teks("A polygon needs at least 3 points (only $1). Add points or press Esc to cancel.")),
            (r(r"^Poligon wilayah diekspor ke (\S+) \((\d+) titik\)\.$"), Teks("Area polygon exported to $1 ($2 points).")),
            (r(r"^Proyek disimpan ke (\S+) \((.+) KB\)\.$"), Teks("Project saved to $1 ($2 KB).")),
            (r(r"^Proyek disimpan: (.+)\.$"), Teks("Project saved: $1.")),
            (r(r"^Proyek (.+) dibuka\.$"), Teks("Project $1 opened.")),
            (r(r"^Proyek dibuka dari (.+)$"), Teks("Project opened from $1")),
            (r(r"^Proyek tidak bisa (dibuka|disimpan): (.+)$"), Fn(|c, t| format!("Project could not be {}: {}", if g(c, 1) == "dibuka" { "opened" } else { "saved" }, t(g(c, 2))))),
            (r(r"^Parameter dimuat dari (.+)\. Berkas CSV perlu dipilih ulang bila dipakai\.$"), Teks("Parameters loaded from $1. CSV files must be chosen again if used.")),
            (r(r"^Berkas parameter tidak bisa dibaca: (.+)$"), Teks("Parameter file could not be read: $1")),
            (r(r"^Ekspor (\S+): (\d+) titik, (\d+) segitiga\.$"), Teks("Export $1: $2 points, $3 triangles.")),
            (r(r"^Ekspor (\S+): (\d+) poligon crest \(string 1\), (\d+) poligon lantai RL (\S+) \(string 2\)\.$"), Teks("Export $1: $2 crest polygons (string 1), $3 floor polygons RL $4 (string 2).")),
            (r(r"^Lantai RL (\S+)$"), Teks("Floor RL $1")),
            (r(r"^Dasar (.+) \(RL\): (.+)$"), Fn(|c, t| format!("Floor of {} (RL): {}", t(g(c, 1)), g(c, 2)))),
            (r(r"^Topografi \(RL\): (.+)$"), Teks("Topography (RL): $1")),
            (r(r"^Kadar tertinggi per kolom: (.+)$"), Teks("Highest grade per column: $1")),
            (r(r"^(\S+) \(tak layak\)$"), Teks("$1 (infeasible)")),
            (r(r"^Warna blok: kadar ≥ cut-off (\S+); abu-abu: di bawah cut-off\.$"), Teks("Block colour: grade ≥ cut-off $1; grey: below cut-off.")),
            (r(r"^Shell RF (\S+)$"), Teks("Shell RF $1")),
            (rs(r"^(.+)…$"), Fn(|c, t| { let a = g(c, 1); let x = t(a); if x == a { g(c, 0).to_string() } else { format!("{x}…") } })),
            (r(r#"^Isian "(.+)" di luar batas yang diizinkan\.$"#), Fn(|c, t| format!("Field \"{}\" is outside the allowed range.", t(g(c, 1))))),
            (r(r"^Berkas ini tidak dipakai pada pilihan sekarang\. Periksa parameter (.*) \(mis\. sumber data atau mode\)\.$"), Fn(|c, t| format!("This file is not used with the current choices. Check the {} parameters (e.g. data source or mode).", t(g(c, 1))))),
            (rs(r"^Galat: (.+)$"), Fn(|c, t| format!("Error: {}", t(g(c, 1))))),
            (rs(r"^Galat mesin: (.+)$"), Fn(|c, t| format!("Engine error: {}", t(g(c, 1))))),
            (rs(r"^Galat demo: (.+)$"), Fn(|c, t| format!("Demo error: {}", t(g(c, 1))))),
            (rs(r"^Mesin optimasi berhenti karena galat: (.+)$"), Fn(|c, t| format!("The optimization engine stopped with an error: {}", t(g(c, 1))))),
            (rs(r"^Demo berhenti: (.+)$"), Fn(|c, t| format!("Demo stopped: {}", t(g(c, 1))))),
            (r(r"^Demo terpandu dimulai \(proyek demo (.+)\)\.$"), Teks("Guided demo started (demo project $1).")),
            (r(r"^Pengaturan disesuaikan untuk impor: (.+)\.$"), Teks("Settings adjusted for import: $1.")),
            (r(r"^Berkas demo diingat: (.+)$"), Teks("Demo file remembered: $1")),
            (r(r"^(Jenis optimasi|Sumber data): (.+)\.$"), Fn(|c, t| format!("{}: {}.", t(g(c, 1)), t(g(c, 2))))),
            (r(r"^Tidak ada kandidat lantai dengan SR di bawah (\S+)\. SR terendah yang ditemukan (\S+); naikkan SR maksimum atau ubah wilayah dan lebar lantai\.$"), Teks("No floor candidate with SR below $1. Lowest SR found $2; raise the maximum SR or change the area and floor width.")),
            (r(r"^versi (\S+) \(keluarga GC-Ex\)\.$"), Teks("version $1 (GC-Ex family).")),
            (r(r"^— prototipe\.$"), Teks("— prototype.")),
            (r(r"^(.+) — Pit Shell Optimization(.*)$"), Fn(|c, t| format!("{} — Pit Shell Optimization{}", t(g(c, 1)), g(c, 2).replace(" (prototipe)", " (prototype)")))),
            (r(r"^Grid (\S+) \((.+) blok\) terlalu besar untuk prototipe\. (.+)$"), Teks("Grid $1 ($2 blocks) is too large for the prototype. Increase the block size, reduce the buffer, or set the grid manually.")),
            (rs(r"^Optimasi tidak menghasilkan shell: (.+)$"), Fn(|c, t| format!("The optimization produced no shell: {}", t(g(c, 1))))),
        ]
    })
}

fn ke_rust_templat(s: &str) -> String {
    // "$1" -> "${1}" agar tidak bentrok dengan karakter berikutnya
    let mut o = String::new();
    let b: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < b.len() {
        if b[i] == '$' && i + 1 < b.len() && b[i + 1].is_ascii_digit() { o.push_str(&format!("${{{}}}", b[i + 1])); i += 2; } else { o.push(b[i]); i += 1; }
    }
    o
}

/// Label yang hanya ada di aplikasi native (tidak ada di kamus HTML).
const KHUSUS_NATIVE: &[(&str, &str)] = &[("Baru", "New"), ("Buka", "Open"), ("Simpan", "Save"), ("Muat parameter", "Load parameters"),
    ("Simpan parameter", "Save parameters"), ("Bagi", "Split"), ("Peta level", "Level plan"), ("Pilih berkas…", "Choose files…"), ("Siap.", "Ready."), ("Pit Shell Optimization siap.", "Pit Shell Optimization ready."),
    ("proyek", "project"), ("sintetis", "synthetic"), ("Termuat:", "Loaded:"), ("Logam", "Metal"),
    ("Blok: shell", "Blocks: in shell"), ("Blok: semua", "Blocks: all"), ("Blok: tidak", "Blocks: hidden"),
    ("Kedalaman shell", "Shell depth"), ("tak layak", "infeasible"), ("Kadar maks. kolom", "Max. column grade")];

/// `terjemah(s)` untuk bahasa Inggris (kembalikan `s` bila tidak ada padanan).
pub fn terjemah_en(s: &str) -> String {
    let k = s.trim();
    if k.is_empty() { return s.to_string(); }
    if let Some(e) = kamus().get(k) { return s.replacen(k, e, 1); }
    if let Some((_, e)) = KHUSUS_NATIVE.iter().find(|x| x.0 == k) { return s.replacen(k, e, 1); }
    for (re, rep) in pola() {
        if let Some(c) = re.captures(k) {
            let t = match rep {
                Rep::Teks(tpl) => re.replace(k, ke_rust_templat(tpl).as_str()).into_owned(),
                Rep::Fn(f) => f(&c, &terjemah_en),
            };
            if t != k { return s.replacen(k, &t, 1); }
        }
    }
    s.to_string()
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Bahasa { Id, En }
pub fn terjemah(b: Bahasa, s: &str) -> String { if b == Bahasa::En { terjemah_en(s) } else { s.to_string() } }
