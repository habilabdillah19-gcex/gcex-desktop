# Pakem video demo Pit Studio (native)

Empat video pamer dan tombol **Bantuan → Demo langsung** memakai **naskah yang sama** (`ps-app/src/naskah_pamer.rs`).
Ada pembaruan aplikasi → rekam ulang dengan satu perintah; konsep videonya tetap.

| Naskah | Isi | Langkah |
|---|---|---|
| `pamer1` | Pit final & Edit pit | baca ore → kriteria desain → gambar lantai → bangun pit → periksa akses → push back → sump → edit satu titik |
| `pamer2` | Pit Schedule | batas fase → blok tambang → fleet → coba tanpa aturan → aturan tambang → strip ratio → putar → alat → hasil |
| `pamer3` | Penampang & Rainbow Contour | garis A–B → ukur lereng → geser penampang → belah 3D → rainbow → kelas sendiri |
| `pamer4` | Edit pit lama & pilihan ramp | string .str → parameter terbaca → perdalam (jalan diteruskan) → push back → sump → garis urat jadi pit → batas topo → ramp dalam vs luar |

## Merekam ulang

Di Linux (kontainer Claude), dari folder `pitstudio-rs/`:

```bash
cargo build --release --locked -p ps-app
```

```bash
alat/rekam_pamer.sh /tmp/draf semua en 10
```

```bash
alat/rekam_pamer.sh /tmp/final semua en 30
```

- Draf 10 fps dulu (±5 menit per video), baru final 30 fps (±15 menit per video). Bahasa: `en`, `id`, `es`, `su` (kartu: `en` = Inggris, lainnya Indonesia).
- Skrip menulis `LULUS` bila **0 langkah gagal**. `GAGAL` = videonya tidak dipakai; baris `NASKAH GAGAL` di berkas `.log` menyebut langkahnya.
- Tanpa merekam, di jendela: `PITSTUDIO_PAMER=pamer1` (sama dengan tombol Demo langsung).

### Pembuka di desktop Windows (video 4)

Permintaan pemilik 29 Des 2026: desktop Windows → klik ganda ikon → Pit Studio terbuka → View → Full screen → isi video.

1. Jalankan workflow `rekam-desktop-ps.yml` (Run workflow, pilih cabangnya; otomatis bila `alat/rekam_desktop.ps1` berubah di cabang kerja), unduh artefak `pembuka-desktop`.
2. Sambung ke video 1080p 30 fps:

```bash
python3 alat/gabung_pembuka.py pembuka-desktop video.mp4 hasil.mp4
```

Klik dan jendelanya asli. Yang diolah: kursor digambar di posisi yang dicatat, waktu tunggu dipotong, tulisan mesin uji di pojok disamarkan.
Naskah `pamer4_awal` menyiapkan keadaan yang sama dengan bingkai pertama `pamer4`; ubah keduanya bersama.

## Yang tidak boleh berubah

1. **Laju 2×** (video 4: **3×** dan kartu lebih singkat, permintaan pemilik 29 Des 2026), 1920×1080, 30 fps, pudar silang 0,3 detik di pergantian mendadak (`alat/haluskan_video.py`).
2. **Semua lewat masukan asli.** Kursor bergerak seperti tangan, garis diklik titik demi titik, angka diketik. `jalan(…)` hanya untuk
   persiapan yang tidak dilihat penonton (menutup jendela, mengatur tampilan), bukan untuk memalsukan hasil.
3. **Kartu keterangan** tembus pandang di panel kiri, tidak pernah di atas area 3D; satu gagasan per kartu, minimal 6,5 detik.
4. **Angka di kartu dibaca dari hasil hitungan** saat itu, tidak ditulis tetap.
5. **Data fiktif** (tambang latihan demo K). Repo publik: tanpa nama perusahaan, koordinat atau Hole ID nyata.
6. **Logika mine planner** (pemilik, Des 2026), dijaga oleh `Op::Periksa`:
   - lantai pit duduk di ore; jalan angkut ikut didesain sejak bench pertama dan keluar di bibir terendah;
   - push back di dinding yang tidak memuat ramp, sebelum sump digali;
   - sump di titik terendah, jauh dari kaki ramp utama, punya akses sendiri;
   - bench baru dibuka dari jalan angkut (drop cut) setelah bench atas memberi lantai kerja; titik terendah digali terakhir;
   - lereng keseluruhan di bawah batas geoteknik; volume rainbow = volume pit.

## Mengubah naskah

- Teks kartu: `d("English", "Indonesia")`; teks berangka: `dw!("… {}", "… {}", nilai)`.
- Tombol dan isian dicari dari **teks Indonesia**-nya (`klik("Buat pit")`, `isi("RL dasar", "240")`), jadi jalan di semua bahasa. Bila label di
  aplikasi diganti, langkah itu gagal dengan `"…" tidak ditemukan`: samakan teksnya di naskah.
- Fitur baru yang layak dipamerkan: tambah kartu + langkah + satu `Op::Periksa` yang membuktikan hasilnya.
- Sesudah mengubah, uji juga layar laptop: `PITSTUDIO_UKURAN=1366x768 PITSTUDIO_ZOOM=1 alat/rekam_pamer.sh /tmp/kecil semua id 10`.

**Topografi video 1 dan 4 (permintaan pemilik 28 Des 2026):** hillshade TIN ditonjolkan (kekuatan 100 %, tinggi matahari 40°) dengan kontur 5 m tipis, supaya
bentuk lereng terbaca. Diatur di `siapkan_naskah_pamer`; video 2 dan 3 memakai warna bawaan.
Video 4 memakai satu warna tanah terang dengan matahari 27° (permintaan pemilik 29 Des 2026): di sini topografi sering jadi latar penuh, dan pada bukit landai
warna elevasi menutupi bayangannya.

**Jalan harus menyambung** (temuan pemilik 29 Des 2026): sesudah Perdalam, naskah memeriksa ujung jalan baru bertemu ujung jalan lama; tonton juga sambungannya dari dekat
sebelum video dikirim. **Pembukaan video 4 tanpa string** (permintaan pemilik 29 Des 2026): garis oranye di pembukaan adalah string pit lama; lapisannya disembunyikan sejak
bingkai pertama supaya yang terlihat hanya topografi. **Pit lama video 4** ada di `data/pamer/pit_lama.str.gz` (fiktif; hasil *Buat pit* demo K: lantai RL 270, bench 5 m, muka 60°, berm 5 m tiap 2 bench,
diekspor sebagai .str biasa). Overall slope tiap edit diperiksa terhadap batas 55° di naskah. Jangan menyebut fiturnya "optimal" atau "satu-satunya".
