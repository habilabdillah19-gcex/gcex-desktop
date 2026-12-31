# Serah terima keluarga GC-Ex (dokumen induk)

Untuk sesi atau akun Claude baru yang melanjutkan aplikasi mana pun di repo ini. Memori, riwayat obrolan, dan Project claude.ai
akun lama **tidak ikut**; yang tersisa hanya repo ini. Disusun 26 Des 2026 dari `main` `e428697`.

Urutan baca: `CLAUDE.md` (aturan wajib) → berkas ini → catatan aplikasi yang dikerjakan (tabel bagian 2) →
`docs/KEPUTUSAN_BERLAKU.md` (keputusan rancangan Block Model / Drillhole).

## 1. Prompt pembuka untuk sesi baru

```
Lanjutkan pengembangan <nama aplikasi> di repo habilabdillah19-gcex/gcex-desktop.
Baca dulu CLAUDE.md, docs/SERAH_TERIMA_GCEX.md, lalu catatan aplikasi itu yang disebut di sana.
Periksa keadaan terbaru dengan git fetch, versi, dan PR yang terbuka; jangan mengandalkan angka di dokumen.
Pekerjaan: <tujuan>. Saya geolog, bukan programmer: jawab dalam Bahasa Indonesia, singkat.
Jangan push sebelum saya minta.
```

## 2. Peta aplikasi

### Versi resmi (Electron / Qt)

| Aplikasi | Sumber yang diedit | Hasil & cara membangun | Versi di | Uji regresi | Catatan |
|---|---|---|---|---|---|
| Block Model | `web-src/` | `app/index.html` ← `python web-src/build.py` | `package.json` | `tools/uji/uji_regresi_bm.py` | `web-src/README.md` |
| Drillhole | `web-src-dh/` | `app-dh/index.html` ← `python web-src-dh/build_dh.py` | `builder-dh.json` | `tools/uji/uji_regresi_dh.py` | belum ada; mulai dari `build_dh.py` |
| DB-Ex (HTML) | `app-core/index.html` | diedit langsung | `builder-core.json` | `tools/uji/uji_regresi_dbex.py` | `docs/PANDUAN_CORE.md` |
| DB-Ex Qt | `app_core_qt/` | PyInstaller + `tools/corex_qt/installer.nsi`, di CI | `builder-core.json` | `app_core_qt/tests/` (pytest-qt) | `docs/PANDUAN_CORE.md` |
| Ore Works | `app-ow/index.html` | diedit langsung; cap versi `python web-src-ow/cap_versi_ow.py` | `builder-ow.json` | `tools/uji/uji_regresi_ow.py` | `web-src-ow/BACA_SAYA.md` |
| Pit Studio | `web-src-ps/` (memakai sebagian `web-src/`) | `app-ps/index.html` ← `python web-src-ps/bangun_ps.py` | `builder-ps.json` | `tools/uji/uji_regresi_ps.py` | `tools/uji-ps/SERAH_TERIMA_PIT_STUDIO.md` |
| Pit Shell Optimization | `prototipe-pso/Pit_Shell_Optimization.html` | `app-pso/index.html` ← `python web-src-pso/bangun_pso.py` | `builder-pso.json` | `tools/uji/uji_regresi_pso.py` | `tools/pitshell/README.md` (mesin Python) |

Berkas di kolom "hasil" ikut di-commit, tetapi jangan diedit bila punya sumber: bangun ulang, karena CI menolak selisih.

### Versi native (Rust + egui + wgpu) — uji coba, berdampingan dengan versi resmi

| Aplikasi | Folder | Versi di | Uji | Terbit | Catatan |
|---|---|---|---|---|---|
| Block Model | `blockmodel-rs/` | `bm-app/Cargo.toml` | `tools/uji/uji_regresi_bm_native.py` | zip portabel di Release | `MIGRASI.md`, `CATATAN_MALAM.md`, `INVENTARIS.md` |
| Pit Studio | `pitstudio-rs/` | `ps-app/Cargo.toml` | `alat/uji_paralel.sh`, `cargo test` | zip portabel di Release | `SERAH_TERIMA_NATIVE.md`, `MIGRASI.md` |
| Pit Shell Optimization | `pso-rs/` | `pso-app/Cargo.toml` | `tools/uji/uji_regresi_pso_native.py` | zip portabel + installer di Release | `MIGRASI.md` |
| Ore Works | `oreworks-rs/` | `Cargo.toml` | `tools/uji/uji_regresi_ow_native.py` | zip portabel di Release | `SERAH_TERIMA.md`, `README.md`, `MIGRASI.md` |

Kegagalan langkah native di `build-windows.yml` dapat tampil hanya sebagai peringatan: build tetap hijau, tetapi berkas
native-nya tidak terbit. Sesudah build, periksa daftar aset Release.

### Bagian bersama dan pendukung

| Bagian | Isi | Hati-hati |
|---|---|---|
| `backend/` | Backend Python (FastAPI); uji `python backend/ci_test.py`. Wajib token `GCEX_TOKEN` (dibuat `electron/main.js`), uji `tools/uji/uji_token_backend.py` | Dikemas di Block Model, Drillhole, DB-Ex, dan Pit Studio: perubahan menaikkan versi keempatnya |
| `electron/` | Jendela, menu, lisensi | Dikemas di semua installer: perubahan menaikkan semua versi |
| `qtbm/` | Penampil 3D Qt untuk Block Model (`qtbm/README.md`), uji `uji-qt.yml` | Angkanya wajib sama dengan HTML: `tools/uji/paritas_*.py` |
| `web-src-gp/` | Geo Pocket, satu HTML tanpa installer: `python web-src-gp/bangun_gp.py` → `docs/geo-pocket/Geo_Pocket.html` | Uji di `web-src-gp/uji/` |
| `tools/rilis/` | Pemeriksa versi dan pengemas Release | Berkas rilis baru didaftarkan di `kemas_rilis.py` |
| `tools/lisensi/` | Pembuat lisensi untuk admin (`BACA_SAYA.md`) | Perlu kunci privat yang tidak ada di repo |

## 3. Memeriksa keadaan terbaru

Angka versi sengaja tidak dicatat di sini supaya tidak basi. Jalankan:

```
git fetch origin
git log --oneline -15 origin/main
git branch -r --no-merged origin/main          # pekerjaan yang belum masuk main
grep -m1 '"version"' package.json builder-*.json
grep -m1 '^version' oreworks-rs/Cargo.toml blockmodel-rs/bm-app/Cargo.toml pitstudio-rs/ps-app/Cargo.toml pso-rs/pso-app/Cargo.toml
```

PR yang terbuka dan build yang berjalan dilihat di GitHub (tab *Pull requests* dan *Actions*). Riwayat setiap perubahan beserta
alasannya: tabel di `README.md`; penjelasan untuk pengguna: `docs/PANDUAN_INSTALL.md`.

## 4. Menyiapkan kontainer

```
pip install -r backend/requirements.txt pytest
pip install playwright==1.63.0        # versi yang dipakai CI
pip install PySide6-Essentials==6.8.1.1 pytest-qt==4.4.0 -r backend/requirements-vision.txt   # hanya untuk DB-Ex Qt
```

- Bila browser Playwright tidak ditemukan di kontainer cloud Claude: `export PLAYWRIGHT_BROWSERS_PATH=/opt/pw-browsers`.
- Tanpa PySide6, sebagian uji `qtbm/tests` gagal di kontainer; `uji-qt.yml` di CI yang memastikan.
- Aplikasi native memakai toolchain Rust `stable`; `Cargo.lock` ada di setiap proyek.
- Installer Windows hanya dibangun CI. CI tidak memerlukan rahasia tambahan selain `GITHUB_TOKEN` bawaan.

Sebelum push: uji regresi aplikasi yang diubah, `python tools/rilis/kemas_rilis.py --cek`, dan
`python tools/rilis/cek_cap_versi.py`. Aturan push selengkapnya di `CLAUDE.md`.

## 5. Yang tidak ada di repo (diserahkan pemilik)

1. **Kunci privat lisensi** `GCEx_KUNCI_PRIVAT_LISENSI.json`: serahkan offline, jangan lewat obrolan atau repo. Pengembangan tidak
   memerlukannya; hanya pembuatan lisensi. Bila hilang, perlu pasangan kunci baru dan rilis baru.
2. **Akses GitHub**: akun Claude baru dihubungkan ke akun GitHub yang boleh menulis ke repo ini.
3. **Skill akun** `karpathy-guidelines`, `effective-and-efficient`, dan `pit-shell-optimasi`: dipasang ulang di akun baru.
   `.claude/settings.json` hanya memuat `superpowers`.
4. **Preferensi akun**: jawaban dalam Bahasa Indonesia dan pengaktifan kedua skill pertama di setiap sesi.
5. **Data proyek nyata** untuk pembanding: tetap di komputer pemilik. Repo ini **publik**, jadi hanya data fiktif yang boleh masuk.

## 6. Pekerjaan tertunda (27 Des 2026)

- **Block Model & Drillhole**: cocokkan Reporting BM satu bulan dengan Surpac sesudah blok induk octree dipecah
  (`PANDUAN_INSTALL.md` bagian 389). Filter AOI saat membaca `.mdl` sudah menilai kotak blok di Block Model 0.24.132; aturan dan ujinya di
  `BATAS_PERMUKAAN_SUBBLOK.md`. Drillhole 0.24.134 belum memuatnya (dikembangkan di sesi terpisah; kode bersama di `web-src/` sudah baru, jadi
  membangun ulang `app-dh/` akan ikut membawa sebagian). Salinannya di Pit Shell Optimization sudah sama sejak 0.1.15 (`web-src-pso/sisip_mdl.py`).
- **Block Model native**: uji di laptop kantor dengan salinan project nyata; tiga keputusan utama sudah masuk 0.12.0, sisa butir "Perlu keputusan Anda" di
  `blockmodel-rs/CATATAN_MALAM.md`.
- **Block Model 0.24.131 / native 0.14.2 (30 Des 2026):** As-Mined diperbaiki di HTML dan native (`PANDUAN_INSTALL.md` bagian 412 dan 413). Menunggu pemilik:
  pemecahan blok induk di cara Surpac (perlu laporan Surpac).
- **Block Model native 0.13.0 (30 Des 2026):** dig block dua unsur, rentang RL, dan luas minimum baru ada di native; HTML belum (keputusan pemilik:
  native dulu). Berikutnya: laporan ore loss & dilusi per flitch, pelindung hasil otomatis, dan satu saringan topografi / pit untuk dig block.
- **Perbaikan laporan B1–B14 (30 Des 2026)** selesai di Block Model 0.24.132 dan native 0.15.0 (`PANDUAN_INSTALL.md` bagian 414). Tertunda: contoh DTM biner
  berekaman 29 bita dari pemilik dan pilihan *partial percentage* (menunggu hasil Surpac).
- **Tiga keputusan 26 Des 2026** (volume nol = 0 t, dig block pada model berotasi, pulau vein terbuka tidak dijumlahkan) sejak Block Model 0.24.133 sama di
  HTML dan native (`PANDUAN_INSTALL.md` bagian 416). As-mined pada model berotasi masih ditolak di keduanya. Drillhole 0.24.134 belum memuatnya.
- **Migrasi / kloning ke repo lain dibatalkan** (pemilik, 30 Des 2026): semua pekerjaan di repo ini; tidak ada kit. Lisensi tetap dipertahankan di semua aplikasi.
- **Block Model native vs Surpac (menunggu hasil Surpac dari pemilik, 27 Des 2026)**: acuan uji native selama ini HTML, bukan Surpac.
  Paket uji rekaan `Uji_Surpac_GCEx.zip` (model sejajar utara, versi octree-nya, centroid model berotasi, satu poligon, petunjuk + isian)
  dan `ANGKA_PEMBANDING_buka_belakangan.xlsx` sudah dikirim ke pemilik; keduanya tidak ada di repo, minta pemilik mengunggahnya.
  - *Temuan, belum diperbaiki:* pada model octree yang sama (dalam poligon, RL 105–115) Reporting BM memberi 73.250 m³ (blok besar
    dipecah ke sub-blok terkecil), sedangkan tonase flitch "cara Surpac" 74.750 m³ (`bm-core/src/tonase.rs`, `di_dalam`: blok besar dinilai
    utuh dari pusatnya). Cara potong: 72.380,5 m³. Laporan L3 Surpac untuk `uji_a_octree.mdl` menentukan mana yang benar; jangan
    mengubah hitungan sebelum hasil itu ada.
  - *Bearing:* GC-Ex menganggap 90 = tidak diputar, "sama dengan Surpac" (`web-src/bmrot.js`), tetapi itu belum pernah dibuktikan. Pemilik
    diminta mencatat Bearing bawaan di formulir model baru Surpac.
  - *Rotasi di `.mdl`:* belum dibaca GC-Ex. `uji_b.mdl` yang disimpan Surpac dipakai untuk mempelajari cara penulisannya.
- **Pit Studio native**: 0.9.3 sudah di `main`; gerbang syarat + lisensi belum ada dan uji di Windows asli belum dilakukan. Daftar lengkap di
  `pitstudio-rs/SERAH_TERIMA_NATIVE.md`.
- **Pit Studio (HTML + native)**: BACKLOG resmi 7 butir (27 Des 2026) di `tools/uji-ps/SERAH_TERIMA_PIT_STUDIO.md` bagian
  **BACKLOG** — rekam ulang kunci paritas native (dua bug HTML selesai di 0.1.48), ortofoto di Peta kunci, kuncian jadwal per periode, lalu native: gerbang lisensi,
  uji Windows, Push Back/Shrinkage desain terbuka, terjemahan mesin & pembaca layar.
- **Ore Works native**: ikut Release sejak 0.28.2. Pekerjaan berikutnya di `oreworks-rs/SERAH_TERIMA.md`.
- **Pit Shell Optimization**: audit menu & project tree selesai di HTML 0.1.14 + native 0.1.7 (README 5lr), di branch `claude/pso-audit-menu`,
  menunggu keputusan pemilik untuk digabung ke `main`. Struktur menu / tree HTML dan native harus tetap sama (uji `prototipe-pso/uji_menu.py`
  dan `uji_ui.rs`); skema native diekspor ulang dari HTML dengan `python pso-rs/tools/ekspor_skema.py` setiap `SKEMA` berubah.

- **Pit Shell Optimization native 0.1.9** (29 Des 2026): Demo langsung pushback langkah demi langkah (popup pilih berkas), hillshade TIN, pakem video. Belum dibawa ke HTML; belum
  diperiksa di Windows nyata. Usulan pengembangan dari pembuatan videonya: perbandingan wilayah dalam satu proyek, daftar wilayah bernama,
  shell terbaik per lantai, isian koordinat wilayah.

Perbarui bagian ini bila sebuah butir selesai atau ada pekerjaan yang ditinggalkan di tengah jalan.

## 7. Skrip lama dengan jalur tetap

Skrip di `tools/uji-ps/` dan pembuat tutorial Ore Works di `docs/tutorial-ow/src/` memuat jalur kontainer lama
(`/home/claude/…`, `/mnt/user-data/outputs/…`, `/tmp/tut`). Sesuaikan jalurnya sebelum dipakai. Uji regresi CI dan pembangunan
aplikasi tidak memakainya.
