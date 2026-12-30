# Aturan repo GC-Ex (untuk setiap sesi Claude / kontributor)

**Sesi atau akun baru:** baca `docs/SERAH_TERIMA_GCEX.md` (peta semua aplikasi, cara bangun & uji, yang tidak ada di repo, pekerjaan
tertunda). Perbarui bagian 6 di sana bila ada pekerjaan yang selesai atau ditinggalkan. Repo ini **publik**: jangan memasukkan data perusahaan.

## Rilis = jejak resmi setiap pembaruan (permintaan pemilik, wajib)
- SETIAP pembaruan yang di-push ke `main` — installer/kode aplikasi, kode sumber, tutorial, data dummy, panduan teknis,
  tentang / lisensi — harus muncul di **GitHub Release**. CI (`.github/workflows/build-windows.yml`) menerbitkan
  Release `v<versi package.json>` otomatis lewat `tools/rilis/kemas_rilis.py`.
- Karena itu:
  - **Naikkan versi** aplikasi yang **isi installernya** berubah (patch / minor) pada setiap push.
    Push yang hanya mengubah dokumen, data latihan, atau CI **TIDAK** menaikkan versi aplikasi mana pun: installernya
    identik, dan Release tetap terbit ulang pada tag yang sama sehingga ZIP dokumen / data latihannya ikut diperbarui.
    (Dulu aturan ini berbunyi "termasuk perubahan dokumen / data latihan saja"; itu membuat versi Block Model naik tujuh
    kali tanpa satu pun perubahan pada aplikasinya — lihat README 0.24.23.) Versi per aplikasi: Block Model = `package.json`; Drillhole = `builder-dh.json` `extraMetadata.version`;
    DB-Ex = `builder-core.json` `extraMetadata.version` (bila kosong ikut package.json); Ore Works = `builder-ow.json`
    `extraMetadata.version` (cap di `app-ow/index.html` disamakan dengan `python web-src-ow/cap_versi_ow.py`). Pit Studio = `builder-ps.json`
    `extraMetadata.version` (`app-ps/index.html` dibangun ulang dengan `python web-src-ps/bangun_ps.py`; CI menolak bila sumber dan hasil selisih).
    Pit Shell Optimization = `builder-pso.json` `extraMetadata.version` (`app-pso/index.html` = `prototipe-pso/Pit_Shell_Optimization.html`
    + cap versi, dibangun dengan `python web-src-pso/bangun_pso.py`; CI menolak bila selisih). **Tag** Release memakai versi
    tertinggi, tetapi isinya memuat installer KETIGA aplikasi pada versinya masing-masing (CI membangun ketiganya tiap run;
    versi tiap aplikasi disebut di catatan rilis). Tambahkan baris versi di `README.md` + bagian di `docs/PANDUAN_INSTALL.md`.
  - **Jangan memakai `[skip ci]`** di pesan commit (commit itu tidak akan masuk Release).
  - **Push langsung ke nomor tertinggi (pemilik, 30 Nov 2026 — ATURAN):** bila saat akan push masih ada build CI yang berjalan
    atau menunggu (periksa dulu: `gh run list --limit 5`), tulis **`[lompat]`** di pesan commit. Build lama dibatalkan dan CI
    langsung membangun commit terbaru = nomor versi tertinggi; commit itu sudah memuat semua perubahan sebelumnya, jadi tidak
    ada yang hilang, hanya versi antara yang dilewati. Berlaku untuk semua sesi (dulu, 10 Nov 2026, hanya untuk revisi atas
    push sesi sendiri). Bila tidak ada build yang berjalan / menunggu, push biasa tanpa `[lompat]`.
    HTML (atau berkas hasil) **tetap dikirim** ke pemilik pada setiap perubahan.
  - **Kapan boleh push (pemilik, 30 Nov 2026 — ATURAN):** push hanya atas permintaan pemilik, dan baru dijalankan setelah
    salah satu terpenuhi: (a) pemilik mengonfirmasi, atau (b) sesi sudah memeriksa sendiri bahwa tidak ada sesi / proyek lain
    yang sedang di-push atau dibangun: `git fetch` lalu `gh run list --limit 5`, dan cocokkan commit build yang berjalan /
    menunggu dengan baris `Claude-Session` di `git log`. Bila build yang berjalan milik sesi lain (mis. Block Model, Ore Works,
    DB-Ex), JANGAN push dan jangan pakai `[lompat]`: laporkan ke pemilik dan tunggu konfirmasinya. `[lompat]` hanya untuk
    melompati build milik sesi sendiri, atau milik sesi lain bila pemilik sudah mengonfirmasi.
  - Sebelum push: `git fetch` + `git pull --rebase` (beberapa sesi push paralel); bila versi sudah dipakai sesi lain, naikkan lagi.
  - **Hanya naikkan versi aplikasi yang berkasnya benar-benar berubah** (Block Model tidak ikut naik karena perubahan Drill Hole saja).
    Periksa dengan `python tools/rilis/kemas_rilis.py --cek` sebelum push; CI menolak commit yang melanggar.
- **CI tidak membangun tutorial PDF di setiap push** (pemilik, 10 Nov 2026: "tidak usah membuat pdf"; langkah bergambar ±16 menit).
  Release memakai PDF yang ada di repo: sesi yang mengubah tutorial membangunnya di kontainer lalu meng-commit PDF-nya.
  Minta CI membangun ulang hanya bila perlu: tulis `[pdf]` di pesan commit, atau jalankan workflow secara manual.
- **Commit yang mengubah `.github/workflows/*` tidak bisa menjadi titik tag Release BARU**: GITHUB_TOKEN ditolak
  membuat tag / Release di commit itu (HTTP 403 "Resource not accessible by integration"; DB-Ex 0.46.1, 10 Nov 2026 —
  dua run gagal di langkah *Kemas & terbitkan*). Memperbarui Release yang tag-nya sudah ada tetap jalan. Jadi bila
  versi naik bersamaan dengan perubahan workflow, susulkan satu commit lain (mis. dokumen) yang tidak menyentuh workflow.
- Isi Release: 6 installer terpisah (GC-Ex Block Model, GC-Ex Drillhole, DB-Ex, Ore Works, Pit Studio, Pit Shell Optimization — tidak dibundel, masing-masing pada versinya sendiri) + `DB-Ex-Qt-Setup` (DB-Ex versi Qt, versi = builder-core.json; satu-satunya yang memuat Singkapan / Borang / QAQC), `_1_Dokumen.zip`,
  `_2_Data-Latihan.zip`, `_3_Lisensi-dan-Tentang.zip`, `_CATATAN_RILIS.md` (commit sejak rilis sebelumnya), `SHA256SUMS.txt`,
  plus kode sumber otomatis dari tag. File baru yang perlu ikut rilis didaftarkan di `tools/rilis/kemas_rilis.py`.
- **Ore Works native:** bila CI berhasil, Release memuat `Ore-Works-Native-Portabel-<v>.zip` (Rust, `oreworks-rs/`, versi `oreworks-rs/Cargo.toml`; langkah "Ore Works native" di CI, uji `tools/uji/uji_regresi_ow_native.py`, `kemas_rilis.py` bagian 5c). Block Model native (5b) dan Pit Studio native (5a) dikemas dengan pola yang sama.
- **Native (prototipe):** bila CI berhasil, Release juga memuat `Pit-Shell-Optimization-Native-Portabel-<v>.zip` + `Pit-Shell-Optimization-Native-Setup-<v>.exe` (Rust, `pso-rs/`, versi `pso-rs/pso-app/Cargo.toml`; langkah "Pit Shell Optimization native" di CI, `kemas_rilis.py` bagian 5). Tidak menaikkan versi aplikasi Electron mana pun.
  Dengan pola yang sama: `GC-Ex-Block-Model-Native-Portabel-<v>.zip` (`blockmodel-rs/`, versi `bm-app/Cargo.toml`) dan
  `Pit-Studio-Native-Portabel-<v>.zip` (`pitstudio-rs/`, versi `ps-app/Cargo.toml`).
- **Bagian lain:** DB-Ex Qt = `app_core_qt/`; penampil 3D Qt = `qtbm/`; Geo Pocket = `web-src-gp/` → `docs/geo-pocket/Geo_Pocket.html`
  (`python web-src-gp/bangun_gp.py`, tanpa installer).
- Lokasi: tutorial & data simulasi GC-Ex di `docs/tutorial-gcex/`, DB-Ex di `docs/tutorial-core/`, Pit Studio di `docs/tutorial-ps/`, Tentang / About Pit Shell Optimization di `docs/tutorial-pso/` (`python docs/tutorial-pso/src/tentang/bangun_tentang_pso.py`), panduan di `docs/`,
  lisensi & syarat di `legal/`, alat lisensi admin di `tools/lisensi/`.

## Uji regresi di CI (pemilik, 5 Des 2026 — ATURAN, berlaku untuk SEMUA aplikasi)
- Setiap aplikasi punya **satu skrip uji regresi** `tools/uji/uji_regresi_<aplikasi>.py` (Playwright/Chromium headless,
  data **sintetis** dibuat oleh skrip itu sendiri di folder sementara — tidak ada data nyata, tidak ada berkas data baru di repo).
  Skrip mencetak LULUS / GAGAL per kasus dan keluar dengan kode ≠ 0 bila ada yang gagal.
- CI (`build-windows.yml`) menjalankan skrip itu **sebelum installer aplikasinya dibangun**. GAGAL = build berhenti,
  installer tidak terbit. Jangan melemahkan / melewati kasus yang gagal untuk meloloskan build: perbaiki aplikasinya.
- **Setiap perbaikan bug** menambah kasus yang mereproduksi bug itu; buktikan kasusnya **GAGAL pada versi lama** dan
  **LULUS pada versi baru** (laporkan keduanya). **Setiap fitur baru** menambah kasus untuk fitur itu.
- Uji yang ada: backend Python (`backend/ci_test.py`), DB-Ex Qt (pytest-qt), penampil Qt (`uji-qt.yml`),
  Ore Works (`tools/uji/uji_regresi_ow.py`, contoh pola), Ore Works NATIVE (`tools/uji/uji_regresi_ow_native.py`: versi, runtime C statis, berkas paket, setiap `cargo test` LULUS / GAGAL; `--cepat` melewati cargo test; GAGAL = zip native tidak terbit), Pit Shell Optimization (`tools/uji/uji_regresi_pso.py`: cap versi, halaman
  aplikasi, lalu menjalankan skrip uji `prototipe-pso/uji_*.py` (termasuk `uji_demo.py` Demo terpandu dan `uji_wilayah_digitasi.py`) pada `app-pso/index.html`; kasus baru ditambahkan di skrip itu; `--cepat`), Pit Studio (`tools/uji/uji_regresi_ps.py`, 33 kasus; `--hanya 31,32` menjalankan kasus itu saja; `--cepat` melewati
  jadwal otomatis ±2,5 menit), Block Model (`tools/uji/uji_regresi_bm.py`, 7 kasus: cap versi, data latihan, impor CSV
  sintetis, bearing 120, grid kubus 3D, simpan → buka project identik, blok induk octree di Reporting BM & ringkasan per RL; viewer `#vsrc` baru aktif sesudah impor;
  juga `tools/uji/uji_p11.py` perbaikan laporan, serta `tools/uji/uji_subblok_batas.py` + `uji_emas/permukaan/uji_permukaan_app.py --ketat` blok di batas
  permukaan),
  Pit Shell Optimization NATIVE (`tools/uji/uji_regresi_pso_native.py`: versi, berkas paket, setiap `cargo test` LULUS / GAGAL, paritas HTML vs native pada studi kasus sama; `--cepat` melewati paritas; GAGAL = paket native tidak terbit),
  Block Model NATIVE (`tools/uji/uji_regresi_bm_native.py`, `--cepat`), Pit Studio NATIVE (`cargo test` di `pitstudio-rs/`),
  Drillhole (`tools/uji/uji_regresi_dh.py`, 6 kasus: cap versi, impor collar/survey/assay sintetis, desurvey tegak & miring,
  simpan → buka project identik, export .mdl AOI, blok induk octree di Reporting BM; data octree sintetis bersama di `tools/uji/mdl_induk.py`).
  DB-Ex HTML (`tools/uji/uji_regresi_dbex.py`: buka, foto sintetis, simpan → buka identik, tanpa token ditolak), token backend pada
  Electron sungguhan (`tools/uji/uji_token_backend.py`, `--app bm,dh,core,ps`; panggilan baru ke backend dari proses utama wajib lewat `backendFetch`).
- Skrip uji dan langkah CI-nya tidak menaikkan versi aplikasi mana pun.

## Lain-lain
- **Ore Works (Rust, `oreworks-rs/`):** catatan serah terima (keadaan, cara uji GUI headless, demo berkursor & rekam video,
  bahasa, pekerjaan berikutnya) di `oreworks-rs/SERAH_TERIMA.md`.
- **Pit Studio:** catatan serah terima (keadaan, modul, skrip uji, pekerjaan tertunda) di `tools/uji-ps/SERAH_TERIMA_PIT_STUDIO.md`.
- Aplikasi offline: tanpa auto-update / pemeriksaan pembaruan online (`publish: null`); pembaruan didistribusikan admin dari Release.
- Kunci privat lisensi TIDAK PERNAH masuk repo / Release.
- Berkas `electron/` terkemas di SEMUA installer: mengubahnya berarti semua aplikasi naik versi (Pit Studio 0.1.0, 22 Nov 2026; Pit Shell Optimization 0.1.0, 12 Des 2026).
- Data contoh harus fiktif (tanpa nama perusahaan, Hole ID, koordinat proyek nyata).
