# Block Model native, tahap 1: project, folder, database, lisensi

> **For agentic workers:** REQUIRED SUB-SKILL: superpowers:executing-plans. Dikerjakan langsung di sesi (izin pemilik 24 Des 2026).

**Goal:** membuka dan menyimpan project HTML (folder proyek, `.prj`, `.dh3d`) tanpa kehilangan satu bidang pun, dengan kunci, cadangan, konflik, `gcex_proyek.db`, dan lisensi.

**Architecture:** `bm-core` memuat semua format dan aturan berkas (tanpa UI, jam dan sesi disuntikkan agar bisa diuji). `bm-app` memuat layar awal, menu Proyek, dialog, gerbang lisensi, dan satu thread kerja untuk baca / tulis. Isi project disimpan sebagai `serde_json::Value` berurutan, sehingga bidang yang belum dikenal native ikut tersimpan apa adanya.

**Tech Stack:** Rust 2024, serde_json, flate2, rusqlite (bundled), chrono, sha1 / sha2, ed25519-dalek, egui 0.38.

**Spec:** `docs/superpowers/specs/2026-12-24-blockmodel-native-design.md` §"Data dan project". Acuan perilaku: `prj.js`, `fp2.js`, `sambung.js`, `projdb.js`, bab FOLDER PROYEK di `gcex_base.html`, `backend/gcex_backend/proj_db.py`, `electron/main.js`, pada COMMIT acuan.

## Global Constraints
- `app/`, `web-src/`, `backend/`, `electron/`, workflow, dan versi aplikasi lain tidak berubah.
- Berkas tulisan native harus bisa dibuka HTML 0.24.125, dan sebaliknya. Hash isi memakai rumus `FP.hash` (unit UTF-16).
- Tidak ada penulisan ke folder saat hanya-baca, saat konflik, atau saat kunci orang lain masih hidup (< 180 detik).
- Setiap penulisan lewat berkas sementara lalu ganti nama; 4 percobaan seperti `FP.write`.
- Kunci privat lisensi tidak pernah masuk repo; data uji fiktif.
- Block model **belum dibaca** di tahap ini (tahap 2); isinya diteruskan utuh dan file sumbernya dicari.

## Keputusan
- Simpanan IndexedDB diganti folder `%APPDATA%/GC-Ex Block Model Native/proyek/`; daftar proyek di layar awal membacanya.
- Izin folder ala peramban tidak ada di native: "Hubungkan lagi" menjadi coba baca / tulis ulang folder yang sama.
- Persetujuan syarat dan lisensi memakai berkas yang sama dengan Electron (`%APPDATA%/GC-Ex/settings.json`, `%APPDATA%/GC-Ex Lisensi/lisensi.json`).
- Tabel `digblock` / `asmined` diisi mulai tahap 4 dan 6. Tanpa block model, HTML juga tidak menulis `.db`; tahap ini memuat mesin sinkronnya.
- Membuat project baru dari impor menyusul impor di tahap 2.

## Review Focus
- Folder disimpan orang lain di antara dua simpanan kita: versi kita ke `backup/KONFLIK_…`, folder tidak tertimpa.
- `gcex_project.json` terpotong: ditawarkan cadangan valid terbaru, bukan project kosong.
- Nama project, pengguna, dan isi beraksara non-ASCII / emoji: hash tetap cocok dengan HTML.
- Folder jaringan terputus di tengah pakai: pekerjaan aman di simpanan lokal, dicoba lagi, jendela tidak macet.
- Menutup jendela saat simpanan gagal: ditanya dulu, tidak hilang diam-diam.

### Task 1: teks JSON gaya JS + kemasan berhash
**Files:** `bm-core/src/{json,kemas}.rs`, `alat/rekam_proyek.py`, `data/proyek/*.gz`, `tests/proyek_paritas.rs`
**Produces:** `js::angka(f64)->String`; `json::tulis(&Value)->String`; `kemas::{hash(&str)->String, kemas(meta:&Value, body:&str)->(String,String), buka(&str)->Result<Isi{meta,body}>, meta_saja(&str)->Option<Value>, slug, slug_file}`
- [ ] Uji: hash dan kemasan rekaman HTML identik; `json::tulis(parse(teks HTML))` == teks HTML; berkas terpotong / berubah ditolak dengan pesan HTML. RED → kode → GREEN → commit.

### Task 2: `.dh3d` dan `.prj`
**Files:** `bm-core/src/{proyek,prj}.rs`
**Produces:** `Proyek{nama,tanggal,data,work}` dengan `dari_dh3d`, `ke_dh3d`, `kerja_folder`, `sumber()`, `bersih_koordinat()`; `prj::{tulis,buka,Arsip}`
- [ ] Uji: `.dh3d` HTML → native → teks sama; `.prj` HTML terbaca (deflate + store), `.prj` native terbaca ulang, CRC salah / bukan arsip / milik aplikasi lain ditolak. Commit.

### Task 3: folder proyek
**Files:** `bm-core/src/folder.rs`, `tests/folder.rs`
**Produces:** `Folder::{sambung,simpan,kunci_*,cadangan,pulihkan,pakai_versi_saya,cari_sumber,cari_dalam,salin_sumber,salin_ekspor,lepas}`
- [ ] Uji: buka folder rekaman HTML; simpan → rev naik, cadangan + harian; tidak ada perubahan → tidak menulis; konflik; kunci hidup / basi / perangkat sama; cadangan terpangkas 40 / 90; data rusak → `backup/data`; proyek rusak → cadangan valid. Commit.

### Task 4: `gcex_proyek.db`
**Files:** `bm-core/src/projdb.rs`, `alat/rekam_projdb.py`, `data/proyek/projdb.json.gz`
**Produces:** `projdb::{muat,sinkron,info}`
- [ ] Uji: urutan sinkron yang sama dengan `proj_db.py` menghasilkan isi semua tabel, riwayat, dan view yang sama. Commit.

### Task 5: lisensi + simpanan lokal
**Files:** `bm-core/src/{lisensi,lokal}.rs`
- [ ] Uji lisensi dengan kunci uji acak (sah, komputer lain, aplikasi lain, kedaluwarsa, jam mundur, diubah); simpanan lokal simpan → daftar → buka → hapus. Commit.

### Task 6: aplikasi
**Files:** `bm-app/src/{main,gerbang,awal,ui_proyek,kerja}.rs`
- [ ] Layar awal, menu Proyek, dialog (nama pengguna, kunci, konflik, pulihkan, sambungkan file, database), bilah peringatan, simpan otomatis 3 detik, detak kunci 60 detik, coba ulang 15 detik, simpan saat menutup, `.prj` lewat argumen, F11, hak cipta. Uji UI tanpa layar per keadaan + tangkapan layar. Commit.

### Task 7: uji silang dan penutup
**Files:** `alat/uji_silang_proyek.py`, `bm-core/examples/tulis_proyek.rs`, `tools/uji/uji_regresi_bm_native.py`, `MIGRASI.md`, `tahap.tsv`
- [ ] Folder dan `.prj` tulisan native dibuka HTML asli tanpa galat dan isinya sama. Regresi penuh, status inventaris tahap 1, pemeriksa independen, push.
