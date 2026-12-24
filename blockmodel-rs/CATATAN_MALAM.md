# Catatan kerja malam 24–25 Des 2026 (untuk dibaca pemilik)

Permintaan: lanjutkan tahap 3 sampai selesai tanpa konfirmasi, catat selama pekerjaan.
**Yang sengaja tidak dilakukan tanpa Anda:** merge ke `main`, menerbitkan Release, menghapus versi HTML.

## Ringkas
(diisi di akhir)

## Kemajuan
### Tahap 3 — data spasial, data referensi, wireframe, ortofoto: selesai
- Topografi, pit, ortofoto, permukaan DTM, wireframe, titik survey, dan string bisa diimpor, tampil di 3D dan 2D, tersimpan, dan terbuka lagi.
- Pembacaan berkas dicocokkan dengan HTML pada data buatan; hasilnya sama.
- **Perlu keputusan Anda:** garis profil topografi di penampang dihitung dari string, bukan dari permukaan. Topografi berupa titik XYZ lepas
  tidak punya garis profil. HTML juga begitu; saya tiru. Saya sarankan nanti memakai permukaannya.
- Pemeriksa independen menemukan 12 masalah, semuanya sudah diperbaiki. Yang terpenting: topografi salah koordinat mengunci project;
  titik tanpa Z memakai topografi lama; data yang dihapus selama import muncul lagi; GeoTIFF rusak menutup aplikasi; ortofoto JPG
  besar ditolak; data referensi yang tidak terbaca terhapus saat disimpan. Delapan di antaranya punya uji yang gagal di kode lama.
  Dua tidak diuji langsung karena butuh file sangat besar: ortofoto beberapa GB (sekarang dipetakan, tidak dibaca utuh) dan ortofoto
  di atas DTM > 4 juta segitiga.
- Keputusan saya: acuan koordinat project dihitung ulang saat topografi / pit dihapus atau diganti, kecuali sudah ada string digitasi.
  Biaya bila salah: string bisa tampak bergeser; karena itu dikecualikan.
- Dua bug kecil HTML ditiru: CSV survey dengan dua kolom senama, dan DTM biner berekaman 29 bita (rincian di MIGRASI.md).
