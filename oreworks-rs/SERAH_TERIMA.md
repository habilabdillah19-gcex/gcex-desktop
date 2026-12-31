# Serah terima — Ore Works (Rust + egui + wgpu) (25 Des 2026)

Pemilik melanjutkan di sesi Claude lain (akun berbeda). Memori dan riwayat sesi lama TIDAK ikut: yang tersisa hanya repo ini.
Baca berurutan: `CLAUDE.md` (aturan repo) → berkas ini → `oreworks-rs/MIGRASI.md` (peta tahap) → `oreworks-rs/README.md`.

## Prompt untuk sesi baru (salin ke sesi Claude Code)
```
Lanjutkan pengembangan Ore Works versi native (Rust + egui 0.38 + wgpu) di repo habilabdillah19-gcex/gcex-desktop,
folder oreworks-rs/. Baca dulu CLAUDE.md, lalu oreworks-rs/SERAH_TERIMA.md, oreworks-rs/MIGRASI.md dan
oreworks-rs/README.md. Jawab dalam Bahasa Indonesia. Acuan perilaku = Ore Works HTML (app-ow/index.html, 0.40.2):
port JS → Rust dengan semantik sama, setiap perbaikan bug / fitur baru disertai uji (gagal di kode lama, lulus di kode
baru), data contoh selalu fiktif. Push ke main dan naikkan versi hanya atas permintaan saya.
Tugas pertama: <tulis tugas Anda di sini>
```

## Keadaan
- Versi **0.28.6** (`oreworks-rs/Cargo.toml`, baris 1 `README.md`). **Ikut Release GC-Ex** sebagai
  `Ore-Works-Native-Portabel-<versi>.zip`: langkah CI *Ore Works native* di `build-windows.yml` menjalankan
  `tools/uji/uji_regresi_ow_native.py`, membangun exe, lalu `alat/kemas.py` mengemas exe + README + BACA_SAYA + Legal
  (daftar lisensi crate); `tools/rilis/kemas_rilis.py` bagian 5c memasukkannya ke Release. Runtime C statis
  (`.cargo/config.toml`), jadi tanpa VC++ Redistributable. Naikkan versi di `Cargo.toml` (+ `Cargo.lock`, baris 1
  README, baris `README.md` akar, bagian `docs/PANDUAN_INSTALL.md`) setiap exe berubah.
  Workflow `oreworks-rs.yml` tetap ada untuk uji PR dan artefak run `oreworks-rs-<versi>-windows-x64`.
- Semua modul Ore Works HTML 0.40.2 sudah dimigrasikan (`MIGRASI.md`: tidak ada butir terbuka). HTML belum naik
  versi sejak itu; bila `app-ow/index.html` diperbarui, ikuti perubahannya ke Rust.
- 0.28.x menambah: demo berkursor dengan kursor manusia + perekam video, antarmuka Inggris yang lebih lengkap, dan dokumen
  `docs/tutorial-ow/Tentang_Studio_Analisis.pdf` / `About_Analysis_Studio.pdf`.

## Membangun & menguji (kontainer Linux)
```
cd oreworks-rs
nice cargo test  --release --offline          # ± 20 target uji, semua harus lulus
nice cargo build --release --offline          # target/release/oreworks (Linux, untuk uji GUI headless)
```
- egui di-vendor (`vendor/egui`) dengan tambalan yang dicatat di `vendor/egui/PATCH-OREWORKS.md`:
  kait terjemahan `TERJEMAH` (Label, `WidgetText::into_layout_job`, `Painter::text`) dan kait lokasi widget
  `CATAT_WIDGET` (dipakai kursor demo). Tambalan baru wajib dicatat di berkas itu.
- Uji GUI tanpa layar: `alat/jalan_gui.sh [project.owproj]` (Xvfb :77; log `/tmp/ow-uji/gui.log`).
  Hentikan dengan `kill $(cat /tmp/ow-uji/gui.pid)`, jangan `pkill -n`.
- Variabel lingkungan penting:
  - `OW_PREF=alat/pref_en.json`: bahasa / tema (`pref_id.json` = Indonesia);
  - `OW_UKURAN=1920x1080`: ukuran jendela;
  - `OW_DEMO=<kunci>`, `OW_DEMO_SPD=<n>`: jalankan demo dengan kecepatan n×;
  - `OW_DBG_NASKAH=1`: log kartu / klik / `GAGAL` naskah;
  - `OW_DBG_SHOT=<folder>`: tangkapan layar per kartu naskah;
  - `OW_DBG_TR=1`: log teks yang belum diterjemahkan (`TR? "..."`);
  - `OW_UJI_*`: masukan uji impor / ekspor; lihat `grep -rn OW_UJI src`.

## Demo berkursor & video
- Mesin kursor manusia `kursor.rs` + `ui_kursor.rs` menyuntikkan input egui asli (bukan aksi tiruan). Naskah ada di
  `naskah.rs`, perekam bingkai-tetap di `ui_rekam.rs` (`OW_REKAM=keluaran.mp4`, butuh ffmpeg).
- Tiga naskah (menu Bantuan → Demo, atau `OW_DEMO`): `vid-eks` (wireframe eksplisit: En echelon + Silang), `vid-imp`
  (implisit: Sigmoid + Bercabang Y), `vid-ana` (Studio Analisis lengkap).
- Rekam: `alat/rekam_video.sh vid-ana /tmp/ow-uji/demo_analysis_en.mp4` dengan `PREF=alat/pref_en.json` untuk bahasa
  Inggris. Durasi ± 1,5–2 menit, 1920×1080, 2×. Laporan akhir harus `klik gagal: 0`.
- Kursor mencocokkan teks widget asli maupun terjemahannya, jadi naskah tetap ditulis dengan teks Indonesia.
  Kartu penjelas bahasa Inggris ada di tabel `KARTU_EN` di `naskah.rs`; kartu baru perlu ditambah di sana.
- Video (mp4) TIDAK masuk repo (aturan `CLAUDE.md`). Kirim ke pemilik saja.

## Bahasa antarmuka
- Kamus HTML `aset/kamus.json.gz` (ID / EN-US / EN-GB / ES / SU) ditambah `aset/tambahan_en.tsv` (Indonesia<TAB>Inggris, angka & isian = `#`) dan `TAMBAHAN_EN` di `bahasa.rs` untuk teks khusus
  versi Rust. Angka di kunci ditulis `#`; teks berpemisah " · " diterjemahkan per bagian.
- Teks baru di UI: jalankan dengan `OW_DBG_TR=1 OW_PREF=alat/pref_en.json`, lalu tambah entri yang muncul sebagai `TR?`.
- Belum: teks `TAMBAHAN_EN` & `tambahan_en.tsv` belum punya padanan Spanyol / Sunda (tampil Indonesia di ES / SU).

## Dokumen
- `docs/tutorial-ow/src/tentang_analisis/bangun_tentang_analisis.py` → dua PDF Tentang Studio Analisis (ID / EN).
  Gambar di `gbr/` adalah tangkapan `OW_DBG_SHOT` dari naskah `vid-ana`: `k007`–`k019` dipotong 1100×880 (tab), `k020`
  menjadi `*_3d.jpg`, `k006` menjadi `*_buka.jpg`.
- Dokumen Ore Works umum: `docs/tutorial-ow/src/tentang/` (Tentang_Ore_Works PDF / DOCX).

## Pekerjaan berikutnya (usulan, urutkan bersama pemilik)
1. Uji di Windows asli: `oreworks.exe` dari artefak CI dengan project besar. Kinerja, DPI tinggi, seret-lepas berkas.
2. Verifikasi Analisis / Studio Pemodelan pada data proyek nyata. Lakukan di komputer pemilik, data nyata TIDAK masuk repo.
3. Padanan ES / SU untuk `TAMBAHAN_EN`.
4. Dokumen "Tentang" untuk Studio Pemodelan dan Studio Pemetaan, dengan pola yang sama seperti `tentang_analisis`.
5. Bila diminta: masukkan Ore Works Rust ke Release / installer GC-Ex (`tools/rilis/kemas_rilis.py`, ikuti aturan
   workflow di `CLAUDE.md`).
