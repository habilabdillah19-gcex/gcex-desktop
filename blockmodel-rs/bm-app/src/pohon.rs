//! Project Tree: node akar dengan urutan dan judul yang sama dengan HTML (web-src/ptree_bm.js).

/// (id, judul)
pub const AKAR: [(&str, &str); 13] = [
    ("proj", "Proyek"),
    ("sp", "Data Spasial"),
    ("bm", "Block Model"),
    ("ref", "Data Referensi (DTM, titik, string)"),
    ("wf", "Import Wireframe Geologi"),
    ("fl", "Flitch Aktif"),
    ("dig", "Dig Block"),
    ("rep", "Laporan Grade × Tonnage"),
    ("out", "Layout & Ekspor Dig Plan"),
    ("am", "As-Mined"),
    ("reg", "Register & Laporan As-Mined"),
    ("sv", "Solid Vein Aktual (trial)"),
    ("set", "Pengaturan tampilan"),
];

/// Tahap migrasi yang mengisi node ini (sama dengan data/inventaris/tahap.tsv).
pub fn tahap(id: &str) -> &'static str {
    match id {
        "proj" => "1",
        "bm" | "set" => "2",
        "sp" | "ref" | "wf" => "3",
        "fl" | "dig" => "4",
        "rep" | "out" => "5",
        "am" | "reg" => "6",
        "sv" => "8",
        _ => "?",
    }
}
