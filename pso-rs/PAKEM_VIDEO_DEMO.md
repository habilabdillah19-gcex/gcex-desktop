# Pakem video demo Pit Shell Optimization (native)

Video pamer dan tombol **Bantuan → Demo langsung → Pushback pit** memakai **naskah yang sama** (`pso-app/src/naskah_pushback.rs`).
Ada pembaruan aplikasi → rekam ulang dengan satu perintah; konsep videonya tetap. Pakem ini sejalan dengan
`pitstudio-rs/PAKEM_VIDEO_DEMO.md`, supaya video semua aplikasi terlihat satu keluarga.

Tekanannya **unjuk UI/UX langkah demi langkah** (permintaan pemilik 29 Des 2026): setiap berkas terlihat dipilih dan setiap angka diketik.

Alur: nama proyek → grid block model → topografi & pit → bor (collar, survey, assay per set) → wireframe per set → estimasi → ekonomi →
lereng & jadwal → shell bersarang seluruh area (peta per shell, grafik, log) → aturan pushback → tiap wilayah (gambar batas → hitung → lihat
3D) → peringkat → lapisan 3D → penampang → kepekaan NPV → ekspor Surpac → simpan proyek.

## Merekam ulang

Di Linux (kontainer Claude), dari folder `pso-rs/`:

```bash
cargo build --release --locked -p pso-app
```

```bash
alat/rekam_pamer.sh /tmp/draf en 5
```

```bash
alat/rekam_pamer.sh /tmp/final en 30
```

- Draf 5 fps dulu (±5 menit), periksa gambarnya, baru final 30 fps (±10 menit). Bahasa `en` atau `id`.
- `PSO_REKAM_CUPLIK=<folder>` menyimpan PNG setiap pergantian kartu.
- Skrip menulis `LULUS` bila **0 langkah gagal**. `GAGAL` = videonya tidak dipakai; baris `NASKAH GAGAL` di `.log` menyebut langkahnya.

## Skenario: data latihan atau data asli

Naskah digerakkan `skenario.json`: berkas yang dimuat, angka yang diketik, batas wilayah, sudut kamera, dan teks dwibahasa.

| Skenario | Letak | Dipakai |
|---|---|---|
| Latihan (fiktif) | `data/demo/pushback.json.gz`, dibuat `tools/buat_data_demo.py` | tombol Demo langsung, uji CI, video bawaan |
| Data asli | folder **di luar repo** berisi `skenario.json` + berkasnya | video saja: `PSO_SKENARIO=<folder> alat/rekam_pamer.sh …` |

**Data asli tidak pernah di-commit** (repo publik) dan hanya terbaca saat merekam, tidak dari tombol demo. Sebelum video data asli
diunggah ke publik, pemilik memastikan izinnya: koordinat, nama berkas, kadar dan tonase terbaca di layar.

## Yang tidak boleh berubah

1. **Laju 2×**, 1920×1080, 30 fps, pudar silang 0,3 detik di pergantian mendadak.
2. **Semua lewat masukan asli.** Kursor bergerak seperti tangan, batas wilayah diklik titik demi titik, angka diketik huruf demi huruf.
   `jalan(…)` hanya untuk persiapan yang tidak dilihat penonton, bukan untuk memalsukan hasil.
3. **Kartu keterangan** tembus pandang di panel kiri, tidak pernah di atas viewport; satu gagasan per kartu, minimal 6,5 detik.
4. **Hillshade TIN** di 3D dan peta denah (`raster3d.rs`): DTM asli, cahaya azimut 315° tinggi 45°, crest / toe tetap tegas, topografi
   berlubang di tapak pit dan shell, vein di bawah permukaan tembus pandang. Vein yang sudah tergali tidak digambar.
5. **Angka di kartu dibaca dari hasil hitungan** saat itu, tidak ditulis tetap.
6. **Logika mine planner**, dijaga `Op::Periksa`: harga, cut-off, ukuran blok, lebar lantai dan SR yang terketik benar; setiap pushback
   lantainya cukup lebar, SR di bawah batas dan bernilai positif; semua wilayah dihitung dengan aturan yang sama; penampang memotong shell.
7. Kartu penutup menyebut hasilnya **konseptual, bukan Cadangan Bijih**.
8. **Bor GC dan bor eksplorasi ditampilkan** (permintaan pemilik 29 Des 2026): semua interval assay berwarna kadar, collar GC putih, collar
   eksplorasi merah muda (`"bor2"` = set kedua). Interval yang sudah tergali tidak digambar. Bila satu database memuat kedua jenis lubang,
   pecah dulu; jangan memuat lubang yang sama dua kali karena sampelnya terhitung ganda.

9. **Popup pilih berkas selalu terlihat** saat impor, ekspor dan simpan proyek (`dialog_demo.rs`): folder, daftar berkas, jenis, ukuran,
   lalu Buka. Popup ini menggantikan dialog Windows hanya saat demo, karena jendela sistem tidak bisa direkam; isinya disk latihan di
   memori dan tidak ada berkas yang ditulis.
10. **Tidak ada data yang ditinggalkan diam-diam**: set bor atau wireframe yang tersedia tetapi tidak dipakai disebutkan ke pemilik.

## Mengubah naskah

- Menu: dari judulnya kursor turun lurus (`Sasaran::Setinggi`), dan masuk submenu mendatar dulu (`Sasaran::Sebaris`); gerak diagonal
  membuka menu atau submenu tetangga. Fungsi `menu(…)` sudah melakukannya.

- Tombol dan isian dicari dari **teks Indonesia**-nya (`klik("Poligon")`, `["isi", "Harga logam", "3000"]`), jadi jalan di dua bahasa.
  Bila label di aplikasi diganti, langkah itu gagal dengan `"…" tidak ditemukan`: samakan teksnya.
- Kasus baru (pit lain) cukup `skenario.json` baru; kodenya tidak diubah.
- Fitur baru yang layak dipamerkan: tambah kartu + langkah + satu `Op::Periksa` yang membuktikan hasilnya.
