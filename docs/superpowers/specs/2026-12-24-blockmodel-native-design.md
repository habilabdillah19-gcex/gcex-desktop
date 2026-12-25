# Desain: GC-Ex Block Model native (Rust) — satu exe portabel

Status: **disetujui pemilik 24 Des 2026** (beserta izin push ke branch kerja di setiap akhir tahap; `main` tetap perlu izin terpisah). Acuan perilaku: GC-Ex Block Model HTML **0.24.125** (`app/index.html`).

## 1. Maksud
Block Model (HTML + Electron + backend Python) ditulis ulang menjadi satu `GCEx-BlockModel.exe` yang jalan di laptop
Windows tanpa memasang program dan tanpa hak administrator, seperti Pit Studio native.
Alasan "laptop kantor tidak boleh memasang program" adalah **dugaan sesi ini** dari catatan Pit Studio (README 5lh);
pemilik belum mengoreksi atau menegaskannya.

## 2. Keputusan
Dari pemilik (24 Des 2026):
- Migrasi penuh ke native Rust, bentuk akhir exe portabel, pola sama dengan Pit Studio.
- **Rilis sekaligus (pilihan B):** tidak ada berkas native Block Model di GitHub Release sampai SEMUA tahap di §6 selesai.

Diusulkan sesi ini, disetujui pemilik bersama dokumen ini:
- Versi HTML tetap dirilis dan dipelihara sampai native setara. Penghentiannya keputusan terpisah.
- Bug HTML yang ditemukan dicatat di `MIGRASI.md` dan dilaporkan; native meniru perilaku HTML sampai pemilik memutuskan.
- Tidak ada push ke `main` tanpa persetujuan pemilik.

## 3. Sasaran, bukan sasaran, tanda gagal
**Sasaran**
1. Semua fungsi di Project Tree Block Model 0.24.125 tersedia, dengan nama node, urutan, dan letak panel Properti yang sama.
2. Angka laporan (volume, tonase, kadar, dilusi, rekonsiliasi) identik dengan HTML; toleransi di §7.
3. Project lama terbuka tanpa konversi, dan hasil simpan native terbuka lagi di HTML.
4. Seluruhnya offline. Hanya DLL bawaan Windows; runtime C ditautkan statis.

**Bukan sasaran:** Drillhole, DB-Ex, fitur baru, tampilan yang didesain ulang, macOS / Linux sebagai produk
(Linux hanya untuk uji), pembaruan otomatis.

**Tanda gagal walau aplikasinya jalan:** angka laporan bergeser tanpa penjelasan; project rusak atau kehilangan data
setelah simpan bolak-balik; blok bergeser karena presisi `float32`; exe tetap perlu dipasangi sesuatu.

## 4. Pendekatan yang dipertimbangkan
| Pendekatan | Untung | Rugi |
|---|---|---|
| **A. Tulis ulang penuh ke Rust, uji paritas per modul (dipilih pemilik: native Rust seperti Pit Studio)** | Satu exe, tanpa peramban dan Python; pola dan sebagian mesin sudah ada di repo | Pekerjaan terbesar |
| B. Bungkus HTML lama dalam exe Rust (WebView2) | Jauh lebih cepat | Bukan native; bergantung pada WebView2; backend Python tetap harus diganti |
| C. Lanjutkan penampil Qt (`qtbm/`) | Sebagian sudah ada | Python + Qt, bukan Rust; paket besar; pekerjaan Qt ditunda pemilik |

## 5. Susunan teknis
- Folder baru `blockmodel-rs/`, workspace dua crate: **`bm-core`** (semua hitungan dan baca/tulis berkas, tanpa UI) dan
  **`bm-app`** (egui 0.38 + wgpu, sama dengan Pit Studio). Hitungan tidak boleh berada di `bm-app`.
- **Pakai ulang dengan menyalin**, bukan bergantung pada crate aplikasi lain: Pit Studio dan Ore Works masih diubah sesi
  lain di branch lain. Setiap berkas salinan mencatat asal dan commit-nya di `MIGRASI.md`.

| Kebutuhan | Sumber salinan |
|---|---|
| Semantik angka JS, trigonometri sama dengan Chromium | `pitstudio-rs/ps-core` `js.rs`, `jsmath.rs` |
| Operasi poligon, TIN, .mdl, .str / .dxf | `ps-core` `clipper.rs`, `tin.rs`, `mdl.rs`, `berkas.rs` |
| Ortofoto + tile GeoTIFF, layout peta, wireframe (.msh / .obj / .dtm) | `oreworks-rs/src` `orto*.rs`, `layout_peta.rs`, `wireframe.rs` |
| Boolean solid | `oreworks-rs/src/csg.rs` |
| Lisensi GC-Ex (kode aplikasi `bm`, folder setelan dan teks syarat ikut diganti ke Block Model) | `pso-rs/pso-core/src/lisensi.rs`, `pso-app/src/gerbang.rs` |

  Kecocokan salinan dengan perilaku Block Model **belum terbukti**; tiap salinan tetap wajib lulus uji paritas Block Model.
- **Backend Python hilang.** Penggantinya di dalam exe: .mdl besar (`mdl_io.py`), register Excel tanpa merusak workbook
  (`xlsx_patch.py`), dan `gcex_proyek.db` (`proj_db.py`, SQLite tertanam). Halaman Block Model tidak memanggil fungsi
  MS Access, jadi Access **di luar cakupan** dan tidak ada ketergantungan driver Microsoft.
- **Koordinat** dihitung dalam `f64`, digeser ke titik asal lokal sebelum dikirim ke GPU sebagai `f32`.
- Pekerjaan berat jalan di thread latar dengan kemajuan dan tombol Batal; jendela tidak boleh macet.

### Data dan project
- Dibaca dan ditulis: folder proyek (`gcex_data.json`, `gcex_project.json`, `gcex_proyek.db`), `.prj` (ZIP), `.dh3d`.
  Bidang yang tidak dikenali native dipertahankan apa adanya saat menyimpan.
- Folder proyek juga memuat `gcex.lock`, `backup/`, `sumber/`, dan `export/<tanggal>/`; semuanya dipertahankan, termasuk
  salinan otomatis tiap ekspor ke `export/` bila opsinya menyala. `gcex_dig_qt.json` (`digqt.js`) tetap terbaca.
- Kunci proyek (siapa sedang memakai), hanya-baca, dan cadangan mengikuti HTML.
- Proyek yang hanya tersimpan di dalam aplikasi lama (IndexedDB) **tidak dibaca langsung**. Pengguna menyimpannya dulu dari
  HTML sebagai `.prj` atau folder proyek. Langkah ini dijelaskan di layar awal dan panduan.
- Preferensi native disimpan di folder profil pengguna; bila tidak bisa ditulis, aplikasi tetap jalan dengan bawaan.
- Setiap ekspor menampilkan jendela simpan (`docs/KEPUTUSAN_BERLAKU.md` §4).

## 6. Tahap
Setiap tahap: port mesin → uji paritas → UI → uji UI tanpa layar → `MIGRASI.md` diperbarui → commit. Tahap 0 membuat
inventaris lengkap (tiap node tree, menu, modul `web-src`) di `MIGRASI.md`; daftar itulah ukuran "selesai", bukan tabel ini.

| Tahap | Isi | Sumber HTML utama |
|---|---|---|
| 0 | Inventaris, perekam kunci jawaban, kerangka workspace dan jendela | `tools/uji/`, `gcex_base.html` |
| 1 | Project buka/simpan, folder, kunci, SQLite, lisensi | `prj` `fp2` `projdb` `sambung` |
| 2 | Impor CSV (termasuk rotasi bearing) dan .mdl (octree, besar; rotasi di .mdl hanya diperingatkan), 3D, 2D, sayatan, atribut, legenda, palet, ukur | `mdlattr` `mdlbig` `bmrot` `bm2dimg` `sec_bm` `palet` `skala` `ukur` |
| 3 | Data spasial dan referensi: topografi, desain pit, ortofoto, DTM, titik, string, wireframe | `bigline` `hires` `tinhr` `tinz` `ortho2d_bm` |
| 4 | Flitch, dig block otomatis/manual, flagging, tujuan, multi-elemen, SG, metode tonase | `digman` `flrev_bm` `inner_z` `multiel` `sgfix` |
| 5 | Laporan grade × tonase, ekspor STR/DXF/CSV/PNG, layout PDF | `layx_bm` `strwarna_bm` `gcops_bm` |
| 6 | As-Mined: pick-up, lantai, atap, sampel, kunci tanggal-shift, register, Excel, laporan periode | `am2` `am3d` `am_aman` `amedit` `amfloor` `amkunci` `amnyata` `amroof` `amups` `period_bm` `mode_kerja` |
| 7 | Reporting BM, ringkasan per RL, beberapa pit, progres topo, Topo × Pit | `rpbm` `rpmetode` `rppit` `rpsfrac` `rpsub` `mdlsum` `topopit_bm` |
| 8 | Solid vein aktual, boolean, rekonsiliasi wireframe | `svein_bm` `svbool_bm` `svrek_bm` `mfbool` |
| 9 | Kerapian UI, pop-up, pintasan, bahasa, demo dan data latihan, panduan | `ptree*` `shell_bm` `popout` `bahasa*` `demo*` `guide` |
| 10 | Bekukan versi HTML acuan akhir (dicatat di `MIGRASI.md`), kejar selisih sejak 0.24.125, uji penerimaan Windows, CI, satu kali rilis | — |

## 7. Bukti kebenaran
- **Kunci jawaban** direkam dengan Playwright dari `app/index.html` 0.24.125, memakai data sintetis; `cargo test`
  membandingkannya. Skrip `tools/uji/paritas_*.py` dan `uji_*` yang ada menjadi sumber kasus.
- **Toleransi:** hitungan poligon, blok, dan laporan sama bit-per-bit bila algoritmanya diport langsung; kalau tidak bisa,
  selisih relatif ≤ 1e-9 dan alasannya dicatat. Teks CSV/STR/DXF identik per bita. PDF dan gambar diperiksa dari isi, letak,
  dan skala, bukan per piksel.
- **Pengecualian boolean solid (tahap 8):** HTML memakai Manifold, sehingga susunan segitiga bisa berbeda. Volume harus sama
  dalam 0,01 % dan jaring harus tertutup. Bila `csg.rs` tidak mencapainya, Manifold ditautkan statis.
- Setiap uji paritas dibuktikan bisa gagal dengan merusak kodenya sementara (uji mutasi).
- **Bolak-balik project:** HTML → native → HTML, isi sama.
- `tools/uji/uji_regresi_bm_native.py` mencakup semuanya dan dijalankan CI sebelum exe dikemas.
- **Kinerja** (diukur di laptop kelas HP 14s bila tersedia, selain itu dicatat sebagai belum diuji): model 1 juta blok bisa
  diputar tanpa macet; .mdl yang melebihi memori tetap bisa dibuka sebagian seperti HTML.

## 8. Rilis dan mitigasi pilihan B
Risiko B: masalah di laptop kantor baru diketahui di akhir. Penangkalnya, tanpa melanggar B: sesudah tahap 2, 5, dan 8,
**exe uji** dikirim langsung ke pemilik, bukan lewat Release. Pemilik cukup memastikan exe terbuka di laptop kantor,
3D tampil, dan satu project nyata terbaca.

Rilis akhir memakai pola CI Pit Studio (uji → bangun → periksa DLL → zip) dengan nama
`GC-Ex-Block-Model-Native-Portabel-<v>.zip`; versi dari `blockmodel-rs/bm-app/Cargo.toml`, mulai 0.1.0. Versi aplikasi lain
tidak naik. Commit yang mengubah workflow disusul commit lain (aturan tag di `CLAUDE.md`).

**Syarat rilis:** semua baris inventaris selesai, semua uji lulus, dan pemilik mencoba exe di laptop kantor lalu menyetujui.

## 9. Diserahkan kepada pelaksana
Pembagian berkas di dalam crate, struktur data blok, cara penggambaran 3D, crate PDF/XLSX/ZIP, dan urutan di dalam tahap.
