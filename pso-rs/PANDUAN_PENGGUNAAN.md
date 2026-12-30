# Panduan Penggunaan — Pit Shell Optimization Native (prototipe, Rust)

Versi native (Rust + egui) dari Pit Shell Optimization, keluarga GC-Ex. Bekerja sepenuhnya **offline**.
Aplikasi resmi tetap versi Electron; berkas proyek `.owproj` dapat dipertukarkan dua arah antara keduanya.

> Shell adalah hasil **optimasi**, bukan desain pit: belum ada bench, berm, jalan angkut, atau sudut geoteknik rinci.

## 1. Pemasangan

| Cara | Langkah |
|---|---|
| Installer | Jalankan `Pit-Shell-Optimization-Native-Setup-<v>.exe`. Terpasang per pengguna di `%LOCALAPPDATA%\Programs\Pit Shell Optimization Native` — tanpa hak administrator, tanpa internet. Hapus lewat *Settings > Apps*. |
| Portabel | Ekstrak `Pit-Shell-Optimization-Native-Portabel-<v>.zip` ke folder yang boleh ditulisi, klik dua kali `pso.exe`. |

- SmartScreen ("Windows protected your PC"): **More info → Run anyway** (exe belum bertanda tangan penerbit).
- Persyaratan: Windows 10/11 64-bit, driver grafis DirectX 12 / Vulkan.

## 2. Pertama kali dibuka: syarat & lisensi

1. Baca **Syarat Penggunaan**, klik **Setuju** (Tidak setuju = aplikasi ditutup).
2. Layar **Aktivasi**: salin **ID KOMPUTER** (tombol *Salin*) dan kirim ke penerbit GC-Ex.
3. Tempel kunci `GCEX1....` atau **Buka berkas** `.gcexlic` / `.txt`, lalu **Aktifkan**.
   Kunci harus mencakup Pit Shell Optimization (atau "semua aplikasi").
4. Lisensi dipakai bersama seluruh aplikasi GC-Ex di komputer itu (`%APPDATA%\GC-Ex Lisensi\lisensi.json`):
   bila aplikasi GC-Ex lain sudah aktif dengan kunci yang sama, layar ini terlewati.
5. Peringatan muncul ≤ 14 hari sebelum masa berlaku habis. Info / ganti / hapus: **Bantuan > Lisensi GC-Ex**.

## 3. Tata letak layar

```
┌ Menu: Berkas · Data · Model · Optimasi · Tampilan · Bantuan ───────────────────────┐
├ Toolbar: ◧ Baru Buka Simpan | Jalankan | Wilayah Poligon Hapus wilayah      ◨ ⛶ ◐ EN ┤
├ Project tree ┬ Viewport (tab)                              ┬ Panel Properti / Data ┤
│ (Ctrl+B)     │ Peta+penampang · Peta · Penampang · Grafik · │ (Ctrl+Shift+B)        │
│              │ Catatan · 3D · Sensitivitas  (Ctrl+1 … 7)   │                       │
└──────────────┴─────────────────────────────────────────────┴───────────────────────┘
```

- **Project tree**: *Data masukan* (berkas; titik hijau = sudah dimuat), *Pemodelan*, *Optimasi*, *Hasil*. Setiap konsep
  hanya satu simpul; simpul yang tidak berlaku untuk sumber data sekarang disembunyikan (mis. Bor GC / EXP hanya untuk
  data proyek, *Block model (CSV / .mdl)* hanya untuk sumber CSV). Klik butir untuk membuka grupnya di panel Properti.
- **Panel Properti**: formulir parameter per grup (Proyek, Sumber & grid block model, Block model (CSV / .mdl), Data bor &
  wireframe, Estimasi kadar, Vein konseptual, Block model konseptual, Topografi, Pit eksisting, Ekonomi, Jadwal & NPV,
  Lereng, Jenis optimasi).
- **Panel Data**: ringkasan model, berkas termuat, tabel shell, kandidat pushback, sensitivitas, tombol ekspor.

## 4. Alur kerja

### 4.1 Pilih sumber data — **Model > Sumber & grid block model…**

| Sumber | Isi yang diperlukan |
|---|---|
| **Model sintetis (fiktif)** | Tidak ada; untuk latihan. Ukuran diatur di grup *Sumber & grid block model*. |
| **Block model (CSV / .mdl)** | **Data > Block model (CSV / .mdl)…** — CSV X/Y/Z/kadar atau `.mdl` Surpac. Opsi *Lengkapi grid* mengisi blok kosong (udara/waste). |
| **Data proyek (bor + wireframe)** | Bor GC / EXP (collar, survey, assay CSV), wireframe GC / EXP (`.str` + `.dtm`), topografi dan pit eksisting (`.str` + `.dtm`). Block model dibangun otomatis: subcell di dalam solid + IDW (grup *Estimasi kadar*). Tanpa wireframe: *Vein konseptual* (koridor polyline STR) atau *Block model konseptual* (KBM). |

Setiap item di menu **Data** menyesuaikan pilihan yang dibutuhkan berkasnya sebelum membuka dialog berkas (mis. *Pit
eksisting (.str + .dtm)…* menyetel sumber pit ke STR + DTM). Bila berkas itu milik sumber data lain, aplikasi bertanya
dulu karena block model akan dibangun ulang.

### 4.2 Atur parameter — menu **Model** dan **Optimasi**

- **Ekonomi**: harga logam, recovery proses & tambang, royalti, biaya proses, biaya tambang ore / waste (+ tambahan per kedalaman), cut-off, densitas, dilusi, aturan blok yang masuk wireframe GC dan EXP sekaligus.
- **Lereng**: sudut lereng keseluruhan, atau per sektor (`azimut:sudut, ...`), dan kedalaman pola precedence.
- **Jenis optimasi** (**Optimasi > Jenis optimasi…**):
  *Ultimate pit* (satu harga) · *Shell bersarang* (revenue factor) · *Pushback dengan lantai minimum* (lebar lantai minimum, SR maksimum, minimum sel ore di lantai).
- **Jadwal & NPV**: kapasitas tambang & proses, tingkat diskonto, biaya modal awal — dipakai tabel shell dan tornado sensitivitas.
- **Berkas > Parameter (JSON) > Impor / Ekspor parameter** untuk memakai ulang setelan.

### 4.3 Batasi wilayah (opsional) — **Optimasi > Wilayah**

- **Wilayah** (toolbar): seret persegi di peta.
- **Poligon**: klik titik di peta; klik ganda / **Enter** menutup, **Backspace** hapus titik terakhir, **Esc** batal.
- **Optimasi > Wilayah > Impor poligon STR…**, ekspor lewat **Berkas > Ekspor > Poligon wilayah (STR)…**; **Hapus wilayah** untuk kembali ke seluruh model (nonaktif bila belum ada wilayah).

### 4.4 Jalankan — **F5** atau **Optimasi > Jalankan optimasi**

Kemajuan dan pesan tampil di tab **Catatan proses** (Ctrl+5). Mesin max-closure (min-cut) identik dengan versi HTML.

### 4.5 Baca hasil

| Viewport | Isi |
|---|---|
| Peta denah (Ctrl+2) | Lapisan: topografi, kadar tertinggi per kolom, atau dasar shell terpilih + kontur crest. Gulir = zoom, seret = geser (tombol tengah selalu menggeser). |
| Penampang (Ctrl+3) | Irisan E–W / N–S, penggeser posisi, pembesaran vertikal (VE). |
| Grafik shell (Ctrl+4) | Tonase / NPV per shell; klik batang = pilih shell. |
| Tampilan 3D (Ctrl+6) | Permukaan DTM ber-hillshade; vein di bawah permukaan tembus pandang. Seret kiri = putar, seret kanan / tengah = geser, gulir = zoom. Kotak centang: Topo, Pit, Shell, Wireframe (GC / EXP), Bor (sampel berwarna kadar + collar). |
| Sensitivitas NPV (Ctrl+7) | Tornado: pengaruh harga, biaya, recovery terhadap NPV. |

Tab **Data** di panel kanan memuat tabel shell, kandidat pushback, dan sensitivitas.

### 4.6 Ekspor — **Berkas > Ekspor**

Permukaan shell (STR + DTM Surpac) · Outline crest & lantai (STR) · Blok tergali (CSV) ·
Block model + shell (`.mdl` Surpac) · Ringkasan shell (CSV). Hasil identik byte-per-byte dengan versi HTML.

### 4.7 Simpan proyek — **Ctrl+S** (`.owproj`)

Satu berkas SQLite berisi parameter, berkas masukan, dan hasil. Dapat dibuka di versi Electron dan sebaliknya.

## 5. Demo

**Bantuan > Demo langsung > Pushback pit**: kursor bekerja sendiri dari mengetik nama proyek, memilih berkas lewat popup,
mengisi parameter, shell bersarang, menggambar dua wilayah pushback, sampai ekspor Surpac dan simpan proyek. Datanya fiktif dan tidak ada
berkas yang ditulis; popup berkas pada demo berbeda dari dialog Windows yang Anda pakai sehari-hari. **Esc** = berhenti; proyek Anda kembali seperti semula.

### Demo terpandu

**Bantuan > Demo terpandu** menjalankan 21 langkah dengan model sintetis bawaan (tidak menyentuh proyek Anda):
data → parameter → wilayah → optimasi → hasil → ekspor → `.mdl` → Lengkapi grid → KBM → tampilan.
Kartu demo: **Jeda**, **Lewati**, **Laju** (+ / −), **Berhenti** (Esc). Tema, bahasa, dan latar dikembalikan setelah selesai.

## 6. Pintasan papan ketik

| Tombol | Fungsi |
|---|---|
| Ctrl+N / Ctrl+O / Ctrl+S / Ctrl+Shift+S | Proyek baru / buka / simpan / simpan sebagai |
| F1 | Panduan pengguna ini (juga Bantuan > Panduan pengguna) |
| F5 | Jalankan optimasi |
| Ctrl+1 … Ctrl+7 | Ganti viewport |
| Ctrl+B / Ctrl+Shift+B | Project tree / panel properti |
| F11 / Ctrl+Shift+F | Layar penuh / mode presentasi |
| Esc | Tutup menu, batalkan gambar wilayah, hentikan demo |

Tampilan: **Tampilan > Tema** (terang / gelap), **Latar grafik** (hitam / putih / ikuti tema), **Bahasa** (ID / EN).

## 7. Masalah umum

| Gejala | Tindakan |
|---|---|
| Aplikasi tertutup mendadak | Kirim `pso_galat.txt` (di samping `pso.exe`) ke admin. |
| Jendela kosong / gagal grafis | Perbarui driver grafis (DirectX 12 / Vulkan). |
| "Kunci ini untuk komputer lain" | Kirim ulang ID komputer dari layar aktivasi ke penerbit untuk kunci baru. |
| "Lisensi kedaluwarsa" | Minta kunci baru ke penerbit; bila disebut "tanggal komputer lebih awal dari pemakaian terakhir", betulkan tanggal Windows. |
| Menu ekspor nonaktif | Jalankan optimasi dulu (F5); pilih shell di grafik / tabel shell. |
