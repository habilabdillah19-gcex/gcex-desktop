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

### Tahap 4 — flitch dan dig block: selesai
- Flitch aktif, komposit flitch, dig block otomatis, digitasi manual yang menempel ke sudut blok, edit bentuk, garis ganda / flag,
  tujuan, preset, pemeriksaan, dan ekspor STR teks / STR biner / DXF / CSV / .ssi sudah ada. Batas poligon, tonase, kadar, dan isi berkas
  ekspornya dicocokkan dengan HTML pada data buatan; hasilnya sama.
- `gcex_proyek.db` sekarang terisi tabel dig block setiap project tersimpan ke folder, lengkap dengan riwayatnya.
- **Perlu keputusan Anda (semuanya ditiru dari HTML dulu):**
  1. Kolom metal: CSV satu flitch memakai ton total, CSV semua flitch memakai ton berkadar. Angkanya berbeda bila ada blok tanpa kadar.
     Saran saya: pakai ton berkadar di keduanya.
  2. Model terotasi: tonase dig block dan dig block otomatis menganggap blok sejajar utara, jadi angkanya bisa salah untuk model berotasi (menurut kode; selisihnya belum saya ukur).
     Saran saya: perbaiki di native.
  3. Dig block otomatis yang berlubang dilaporkan "garis saling memotong" oleh pemeriksaan. Saran saya: dikecualikan.
- Keputusan saya: bila `gcex_proyek.db` di folder rusak, native memberi tahu dan tidak menimpanya (HTML menimpa, riwayat lama hilang).
  Biaya bila salah: database berhenti diperbarui sampai berkas rusaknya Anda pindahkan; project tetap tersimpan.
- Pemeriksa independen menemukan 12 masalah; 11 diperbaiki, 7 di antaranya punya uji yang gagal di kode lama. Yang terpenting:
  "Urungkan hapus" ikut membuang pekerjaan sesudahnya; acuan koordinat bisa bergeser bila string belum tersimpan (tonase jadi 0);
  database project tertinggal satu simpanan; folder baru mewarisi database folder senama. Yang ke-12 (dig block otomatis di
  jendela, 5 ms pada 1 juta blok) dibiarkan.

### Tahap 5 — laporan, layout PDF, ringkasan harian: selesai
- Running grade & tonnage, per material / tujuan / flitch, elemen dan satuannya, CSV, ringkasan harian, dan lembar PDF dengan
  pratinjau yang unsurnya bisa diseret. PDF hasilnya **sama bita** dengan HTML untuk data uji yang sama.
- **Perlu keputusan Anda (ditiru dulu):**
  1. "Sumber data" di kop tidak pernah memuat nama berkas topografi / pit, padahal kodenya berniat begitu. Saran: tampilkan.
  2. Label dig block di PDF selalu bertuliskan "g/t", juga untuk elemen yang satuannya %. Saran: ikuti satuan elemennya.
  3. Halaman ringkasan PDF A4 hanya memuat 49 dig block. Sisanya dan baris TOTAL hilang tanpa peringatan. Saran: sambung ke halaman berikutnya.
  4. Kadar TOTAL di halaman peta dan halaman ringkasan bisa berbeda bila ada blok tanpa kadar. Saran: pakai ton berkadar di keduanya.
  5. Rekap CSV semua flitch: material / tujuan yang memuat koma menggeser kolom, dan string tanpa tanda flitch bisa terhitung dua kali. Saran: perbaiki.
  6. Legenda PDF menulis "≥" dan "≤" sebagai "-". Saran: tulis ">=" dan "<=".
- Pemeriksa independen menemukan 12 masalah: lima milik HTML (butir 3–6 di atas), enam diperbaiki di native dan masing-masing punya uji yang
  gagal di kode lama ("Urungkan hapus" menggandakan garis ganda; node laporan tanpa material kosong; jumlah dig block tercetak salah;
  kadar flitch berbeda antar node; jumlah semua flitch terhitung dua kali; satu string rusak menggagalkan semua lembar). Node per material
  kini juga memisahkan tujuan seperti HTML. Dua hal dibiarkan: jendela melambat pada ±3.000 dig block (87 ms per gambar), dan memori besar bila
  ortofoto dicetak "1 lembar per dig block" untuk ratusan dig block.
