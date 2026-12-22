# egui 0.38.0 — patch Ore Works

Salinan `egui` 0.38.0 (crates.io, MIT / Apache-2.0) dengan satu perubahan untuk pilihan bahasa antarmuka:

- `src/lib.rs`: `pub static TERJEMAH` (kait `fn(&str) -> Option<String>`) dan `terjemah()`.
- `src/widget_text.rs` `into_galley_impl`: teks `WidgetText::Text` dan `RichText` dilewatkan ke `terjemah()`
  sebelum ditata.

Dipakai lewat `[patch.crates-io]` di `oreworks-rs/Cargo.toml`. Saat menaikkan versi egui: salin ulang crate-nya dan
terapkan dua perubahan di atas.
