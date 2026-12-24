# Block Model Native Tahap 0 (Fondasi) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Kerangka `blockmodel-rs/` yang bisa dibangun menjadi exe Windows, jalur kunci jawaban HTML → uji Rust yang terbukti bekerja, dan inventaris lengkap fungsi Block Model.

**Architecture:** Workspace `bm-core` (hitungan) + `bm-app` (egui/wgpu). Perekam Playwright menjalankan `app/index.html` 0.24.125 dengan data latihan sintetis dan menulis kunci `.json.gz`; `cargo test` membandingkannya. Modul satuan elemen (`elUnit` dkk.) menjadi irisan pertama yang membuktikan jalur itu.

**Tech Stack:** Rust edition 2024, eframe/egui-wgpu 0.38.0, serde_json 1 (`preserve_order`, `float_roundtrip`), flate2; Python + Playwright 1.63.0.

**Spec:** `docs/superpowers/specs/2026-12-24-blockmodel-native-design.md`

Tahap 1–10 masing-masing mendapat rencana sendiri, ditulis setelah inventaris tahap ini ada.

## Global Constraints

- Acuan perilaku: Block Model HTML **0.24.125**. `app/`, `web-src/`, `backend/`, `electron/`, dan workflow tidak diubah.
- Semua hitungan di `bm-core`; `bm-app` hanya UI.
- Kode dari `pitstudio-rs/`, `oreworks-rs/`, `pso-rs/` **disalin**, dan asal + commit dicatat di `blockmodel-rs/MIGRASI.md`.
- Offline; exe hanya memakai DLL bawaan Windows (`crt-static`).
- Data uji sintetis saja. Versi aplikasi lain tidak naik. Push hanya ke `claude/friendly-faraday-spe6e0`.
- Nama produk "GC-Ex Block Model"; exe `GCEx-BlockModel.exe`; versi awal 0.1.0.

## Review Focus

1. Acuan HTML berubah diam-diam → perekam menolak jalan bila `GCEX_VER` ≠ 0.24.125 (Task 2).
2. Satuan yang diatur pengguna (`rptU`) menang atas tebakan, dan satuan kosong `''` berarti "pakai tebakan" (Task 2).
3. Nilai NaN / tak hingga di kunci hilang karena JSON tidak mengenalnya → ditulis sebagai teks `"NaN"`, `"Infinity"`, `"-Infinity"` (Task 2).
4. Node tree yang hanya muncul setelah ada dig block / as-mined luput dari inventaris → jumlah node sebelum dan sesudah dicatat, dan node dari kode sumber dicocokkan (Task 3).
5. Komputer tanpa GPU yang didukung → pesan berbahasa Indonesia, bukan jendela yang hilang (Task 4).

---

### Task 1: Workspace dan semantik angka

**Files:**
- Create: `blockmodel-rs/{Cargo.toml,.gitignore,.gitattributes,.cargo/config.toml}`, `blockmodel-rs/bm-core/{Cargo.toml,src/lib.rs}`
- Copy: `pitstudio-rs/ps-core/src/{js,jsmath}.rs` → `blockmodel-rs/bm-core/src/`; `pitstudio-rs/data/jsmath/trig_k.json.gz` → `blockmodel-rs/data/jsmath/`
- Test: `blockmodel-rs/bm-core/tests/{umum/mod.rs,jsmath_paritas.rs}`

**Interfaces:**
- Produces: `bm_core::js::to_fixed(x: f64, d: usize) -> String`; `bm_core::jsmath::*`; pembantu uji `umum::json(nama: &str) -> serde_json::Value` (membaca `blockmodel-rs/data/<nama>.gz`) dan `umum::angka(v: &Value) -> f64` (menerima `"NaN"`, `"Infinity"`, `"-Infinity"`).

- [ ] **Step 1:** Salin `jsmath_paritas.rs` dari Pit Studio dengan `ps_core` → `bm_core`; tambah uji `to_fixed_seri_menjauhi_nol`: `to_fixed(0.0625, 3) == "0.063"`, `to_fixed(0.25, 1) == "0.3"`, `to_fixed(-0.0, 1) == "0.0"`, `to_fixed(f64::NAN, 2) == "NaN"`.
- [ ] **Step 2:** `cd blockmodel-rs && cargo test --release` → gagal: modul `js` / `jsmath` belum ada.
- [ ] **Step 3:** Salin kedua modul; profil rilis dan konfigurasi `crt-static` sama dengan Pit Studio.
- [ ] **Step 4:** `cargo test --release` → semua lulus.
- [ ] **Step 5:** Commit `Block Model native: workspace + semantik angka JS`.

### Task 2: Perekam kunci jawaban + satuan elemen

**Files:**
- Create: `blockmodel-rs/alat/bm_html.py` (server, buka halaman, muat data latihan), `blockmodel-rs/alat/rekam_satuan.py`, `blockmodel-rs/data/satuan/satuan_k.json.gz`, `blockmodel-rs/bm-core/src/satuan.rs`
- Test: `blockmodel-rs/bm-core/tests/satuan_paritas.rs`

**Interfaces:**
- Produces (Python): `buka()` context manager → `page` Playwright dengan data latihan termuat (`BX.m.n == 66147`); `tulis(nama: str, isi: dict)` menulis `data/<nama>.gz` deterministik (`mtime=0`) dan mengubah NaN/±tak hingga menjadi teks.
- Produces (Rust), sepadan `web-src/multiel.js:18-26`:
  - `pub type SatuanPengguna = indexmap::IndexMap<String, String>;`
  - `el_unit(a: &str, u: &SatuanPengguna) -> String`
  - `el_dp(a: &str, v: f64, u: &SatuanPengguna) -> usize`, `el_f(a, v, u) -> String`
  - `el_met_u(a, u) -> &'static str`, `el_met(a, g: f64, t: f64, u) -> f64`, `el_met_f(a, v: f64, u) -> String`

- [ ] **Step 1:** Tulis perekam. Berhenti dengan pesan bila `window.GCEX_VER != '0.24.125'`. Nama atribut: 44 nama `NAMA_UNIT` di `tools/uji/paritas_laporan_bm.py`. Nilai: `0, -0, 0.05, 0.25, 0.9995, 1, 1.005, 9.995, 10, 99.95, 100, 12345.678, -3.25, NaN, Infinity`. Tonase: `0, 1, 1234.5, NaN`. `rptU`: `{}`, dan `{CU_PPM:'%', AU:'', XYZ:'ppb'}`.
- [ ] **Step 2:** Jalankan dua kali → berkas identik per bita, masing-masing di bawah 60 detik.
- [ ] **Step 3:** Uji `satuan_bit_sama_html`: untuk setiap kasus, teks sama persis dan angka sama `to_bits()` (NaN dianggap sama dengan NaN). Uji `satuan_pengguna_kosong_pakai_tebakan`: `el_unit("AU", {"AU": ""}) == "g/t"`.
- [ ] **Step 4:** `cargo test --release` → gagal: `satuan` belum ada.
- [ ] **Step 5:** Port `satuan.rs` dengan urutan aturan persis seperti JS (`%`, `ppm`, `ppb`, `g/t`, lalu awalan unsur).
- [ ] **Step 6:** `cargo test --release` → lulus.
- [ ] **Step 7:** Uji mutasi: tukar sementara urutan ppm dan awalan unsur → uji harus GAGAL; kembalikan → lulus. Catat di `MIGRASI.md`.
- [ ] **Step 8:** Commit `Block Model native: perekam kunci jawaban HTML + satuan elemen`.

### Task 3: Inventaris

**Files:**
- Create: `blockmodel-rs/alat/inventaris.py`, `blockmodel-rs/INVENTARIS.md` (dibuat skrip), `blockmodel-rs/data/inventaris/tahap.tsv` (penugasan tahap, disunting manusia), `blockmodel-rs/MIGRASI.md`
- Test: mode `python blockmodel-rs/alat/inventaris.py --cek`

**Interfaces:**
- Consumes: `buka()` dari Task 2.
- Produces: `tahap.tsv` berkolom `jenis  id  judul  tahap  status`; `jenis` ∈ `node, menu, panel, modul, ekspor, rute`; `tahap` 1–9 atau `luar` beserta alasan di judul; `status` ∈ `belum, sebagian, selesai`.

- [ ] **Step 1:** Skrip mengumpulkan dari aplikasi berjalan: `PT.flatAll(PT.nodes)` (sesudah data latihan: 72 node, 64 perintah menu, 28 panel), lalu sekali lagi setelah `dbAuto()` membuat dig block. Dari sumber: modul yang dirangkai `web-src/build.py`, id node di `ptree_bm.js`, pemanggil jendela simpan (`gxSimpan`), dan rute backend yang dipanggil `app/index.html`.
- [ ] **Step 2:** `--cek` keluar kode 1 dan mencetak setiap butir yang tidak ada di `tahap.tsv`, tanpa tahap, atau ada di `tahap.tsv` tetapi sudah hilang dari aplikasi. Jalankan dengan `tahap.tsv` kosong → harus GAGAL.
- [ ] **Step 3:** Isi tahap tiap butir menurut tabel §6 dokumen desain. Id dinamis (nama berkas, RL, nomor poligon) disatukan menjadi pola, mis. `fl.<rl>.db`.
- [ ] **Step 4:** `--cek` → `LULUS`; `INVENTARIS.md` dibuat, berisi tabel per tahap dan jumlah belum/sebagian/selesai.
- [ ] **Step 5:** `MIGRASI.md`: aturan pemilik (rilis B), acuan 0.24.125, tabel tahap 0–10, tabel asal salinan (berkas, asal, commit), tabel "Bug HTML yang ditemukan" (kosong), catatan uji mutasi.
- [ ] **Step 6:** Commit `Block Model native: inventaris fungsi + peta migrasi`.

### Task 4: Jendela aplikasi

**Files:**
- Create: `blockmodel-rs/bm-app/{Cargo.toml,build.rs,src/main.rs,src/tema.rs,src/pohon.rs,src/uji_ui.rs}`, `blockmodel-rs/alat/jalankan_headless.sh`
- Copy: `pitstudio-rs/ps-app/src/tema.rs` dan font-nya sebagai dasar tema; ikon `build/icon.ico`

**Interfaces:**
- Produces: `App::baru() -> App`; `App::lukis(&mut self, ui: &mut egui::Ui)`; `pohon::AKAR: [(&str, &str); 13]` (id, judul).

- [ ] **Step 1:** Uji `akar_pohon_sama_html`: id akar berurutan `proj sp bm ref wf fl dig rep out am reg sv set`. Uji `jendela_terlukis_tanpa_panik`: dua frame 1480 × 900 dan satu frame 800 × 500 lewat `egui::Context::run_ui`.
- [ ] **Step 2:** `cargo test --release -p bm-app` → gagal kompilasi.
- [ ] **Step 3:** Bangun jendela berjudul `GC-Ex Block Model 0.1.0 (prototipe native)`: bilah menu, Project Tree kiri, viewport kosong, Properti kanan, bilah status. Node yang belum ada fungsinya menampilkan "Belum dipindahkan (tahap N)". Bila `eframe::run_native` gagal, tampilkan kotak pesan `rfd`: "Tampilan 3D tidak bisa dibuka di komputer ini. Perbarui driver kartu grafis, lalu coba lagi." beserta teks galat.
- [ ] **Step 4:** Uji → lulus. Jalankan di Xvfb + lavapipe dan simpan tangkapan layar → jendela dan 13 node terlihat.
- [ ] **Step 5:** `cargo build --release -p bm-app --target x86_64-pc-windows-gnu`; `x86_64-w64-mingw32-objdump -p` → tidak ada `libgcc`, `libstdc++`, `libwinpthread`, `vcruntime`, `msvcp`. Catat ukuran exe di `MIGRASI.md`.
- [ ] **Step 6:** Commit `Block Model native: jendela aplikasi + exe Windows`.

### Task 5: Uji regresi satu pintu

**Files:**
- Create: `tools/uji/uji_regresi_bm_native.py` (pola `tools/uji/uji_regresi_pso_native.py`)

**Interfaces:**
- Consumes: semua uji di atas.
- Produces: perintah tunggal `python tools/uji/uji_regresi_bm_native.py [--cepat]`; `--cepat` melewati kasus yang membuka HTML.

- [ ] **Step 1:** Kasus: versi `bm-app` = judul jendela; tiap `cargo test` dicetak LULUS / GAGAL; `inventaris.py --cek`; perekaman ulang satuan identik dengan kunci tersimpan. Keluar ≠ 0 bila ada GAGAL.
- [ ] **Step 2:** Rusak sementara satu aturan `satuan.rs` → keluar ≠ 0 dan menyebut nama ujinya; kembalikan → keluar 0.
- [ ] **Step 3:** `python tools/rilis/kemas_rilis.py --cek` → tidak ada versi yang perlu naik.
- [ ] **Step 4:** Commit, lalu push branch (izin pemilik 24 Des 2026). Langkah CI ditunda ke tahap 10, karena workflow tidak diubah di tahap ini.
