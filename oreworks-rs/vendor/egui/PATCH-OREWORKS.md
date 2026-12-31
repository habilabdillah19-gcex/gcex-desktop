# egui 0.38.0 — patch Ore Works

Salinan `egui` 0.38.0 (crates.io, MIT / Apache-2.0) dengan perubahan berikut:

- `src/lib.rs`: `pub static TERJEMAH` (kait `fn(&str) -> Option<String>`) dan `terjemah()`.
- `src/widget_text.rs` `into_galley_impl`: teks `WidgetText::Text` dan `RichText` dilewatkan ke `terjemah()`
  sebelum ditata.
- `src/lib.rs`: `pub static CATAT_WIDGET` (kait `fn(Rect, LayerId, &WidgetInfo)`); `src/response.rs`
  `Response::widget_info` memanggilnya untuk tiap widget bila terpasang — dipakai kursor demo untuk menemukan tombol /
  menu / isian dari teksnya.

Dipakai lewat `[patch.crates-io]` di `oreworks-rs/Cargo.toml`. Saat menaikkan versi egui: salin ulang crate-nya dan
terapkan perubahan di atas.

- `widget_text.rs` `WidgetText::into_layout_job`: kait `TERJEMAH` juga di jalur ini (dipakai `Label`), sebelumnya label biasa tidak ikut diterjemahkan.
- `painter.rs` `Painter::layout` / `layout_no_wrap` (dipakai juga oleh `Painter::text`): kait `TERJEMAH` untuk teks grafik / kanvas yang digambar langsung.
- `src/lib.rs`: `pub static TEBAL` (keluarga huruf); `widget_text.rs` `RichText::into_text_and_format`: teks `strong()` memakai huruf itu
  bila terpasang, jadi judul benar-benar tebal (egui asli hanya mengganti warnanya).
