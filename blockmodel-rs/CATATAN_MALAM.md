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
- Dua bug kecil HTML ditiru: CSV survey dengan dua kolom senama, dan DTM biner berekaman 29 bita (rincian di MIGRASI.md).
