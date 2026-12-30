# Peta migrasi Pit Shell Optimization (PSO) HTML → native (Rust + egui + wgpu)

Pola sama dengan Pit Studio native (`pitstudio-rs/`) dan Ore Works Rust (`oreworks-rs/`): workspace `pso-core` (pustaka murni,
tanpa UI) + `pso-app` (egui/wgpu). Tiap modul dipindah, lalu diuji **paritas** terhadap HTML (kunci jawaban diekspor Playwright dari
`prototipe-pso/Pit_Shell_Optimization.html`, data SINTETIS) sebelum UI-nya dibuat. HTML tetap rilis resmi sampai migrasi selesai;
folder ini belum mengubah installer aplikasi mana pun (tanpa kenaikan versi).

Menjalankan uji: `cd pso-rs && cargo test --release`. Kunci jawaban baru: `python pso-rs/tools/ekspor_mesin.py`.

| Tahap | Modul HTML | Status |
|---|---|---|
| 1a | Mesin optimasi: `parseSektor`, `cakram`, `polaPrecedence`, `jalankan` (nilai blok, graf, Dinic max-closure, ultimate / bersarang / pushback lantai minimum, pit eksisting, wilayah) | **selesai** — `pso-core/src/{lereng,optim}.rs`; `tests/mesin_paritas.rs` 5 skenario identik (mask, statistik, bangku, kandidat) |
| 1b | Pembangun block model: `bangunBM` (subcell di dalam solid + IDW), `domainKonsep` (KBM), `domainVein`, `indeksYZ`/`silang` | **selesai** — `pso-core/src/bm.rs`; `tests/bm_paritas.rs` 4 skenario (2 domain solid, KBM, vein dengan/tanpa wireframe) **bit-sama** (frac/grade float32 tanpa selisih); kunci `tools/ekspor_bm.py` |
| 1c | Data proyek: `bacaTabel`, `desurvey`, `muatBor`, `komposit`, `intercept`, `readStr`/`readDtm` (ASCII + biner), `rasterPermukaan`, `permukaanDariTitik`, `modelDariCSV` (+ Lengkapi grid), `modelSintetis`, `modelProyek`, topografi + pit eksisting | **selesai** — `tabel.rs bor.rs permukaan.rs strdtm.rs buat.rs`; uji `data_paritas` (tabel, 6 variasi bor, raster, titik), `strdtm_paritas` (STR 3 format ASCII + 3 biner × 2 urutan, DTM ASCII/biner/ambang buang), `buat_paritas` (3 sintetis, 4 CSV termasuk Lengkapi grid, 3 proyek termasuk KBM + vein + topo DTM); kunci `tools/ekspor_{data,strdtm,buat}.py` |
| 1d | `.mdl` Surpac: baca (`mdlKeTabel`) + tulis (`bangunMdl`); ekspor STR shell, outline crest/lantai | **selesai** — ekspor byte-per-byte, pembaca `.mdl` identik (`tests/ekspor_paritas.rs`, `mdl_paritas.rs`) |
| 1e | Proyek `.owproj` (SQLite, `rusqlite`): `tulisProyek` / `bacaProyek` bolak-balik identik dengan HTML | **selesai** — berkas HTML terbaca & ditulis ulang identik; berkas Rust terbuka di HTML (`tests/proyek_paritas.rs`, `tools/uji_proyek_balik.py`) |
| 2 | NPV & jadwal (skrip NPV), statistik/ringkasan | **selesai** — `npv.rs` identik bit-per-bit (`tests/npv_paritas.rs`) |
| 3 | UI egui: menu, toolbar, Project Tree, Properti (`SKEMA` per grup + tab Data: ringkasan, shell, kandidat, sensitivitas, ekspor), panel dapat ditutup, tema terang/gelap, bahasa ID/EN, dialog, pintasan | **selesai** — `pso-app/src/{main,tema,aksi,ui_atas,ui_pohon,ui_prop}.rs`; uji asap tanpa layar `uji_ui.rs` |
| 4 | Peta level (tekstur topo/kadar/shell + crest), penampang E–W/N–S, grafik shell, tornado NPV, 3D proyeksi CPU (topo/pit/shell/blok/sampel), digitasi wilayah persegi/poligon | **selesai** — `ui_vp.rs ui_grafik.rs ui_3d.rs`. 3D memakai proyeksi CPU (bukan shader wgpu) agar dapat diuji tanpa GPU |
| 5 | Demo terpandu 21 langkah (port `DEMO_LANGKAH` HTML: kamera, putar 3D, .mdl, Lengkapi grid, KBM, tampilan), wireframe & bor di 3D, gerbang lisensi GC-Ex, ikon | **selesai** — `demo.rs`, `ui_3d.rs`, `gerbang.rs`, `pso-core/src/lisensi.rs` (identik `electron/license.js`). Demo native memakai model sintetis bawaan, bukan `.owproj` pengguna |
| 6 | CI + installer NSIS + Release | **selesai (prototipe, berdampingan dengan HTML)** — langkah "Pit Shell Optimization native" di `build-windows.yml`: `cargo test` wajib lulus, bangun `pso.exe` (runtime C statis), zip portabel + installer NSIS per-pengguna tanpa admin (`installer/pso.nsi`, diuji pasang senyap), daftar lisensi crate; `kemas_rilis.py` bagian 5 memasukkannya ke Release. Gagal = hanya berkas native yang tidak terbit. HTML/Electron TETAP rilis resmi; pensiun HTML menunggu keputusan pemilik setelah tampilan diperiksa di Windows nyata |

Audit menu (native 0.1.7 = HTML 0.1.14, 27 Des 2026): menu, bilah alat dan project tree disamakan dengan HTML yang sudah dirapikan
(Data masukan / Pemodelan / Optimasi / Hasil; impor menu Data menyesuaikan prasyarat lewat `App::prasyarat_impor`, sama dengan
`PRASYARAT_IMPOR` HTML). Skema (`pso-core/data/skema.json`, `kamus.json`, `data/mesin/tampil_k.json.gz`) diekspor ulang dari HTML.

Native 0.1.8 (29 Des 2026) lebih dulu dari HTML: hillshade TIN dengan z-buffer CPU (`pso-app/src/raster3d.rs`, dapat diuji tanpa GPU),
pratinjau berkas sebelum model dibangun (`Sesi::pratinjau`), Demo langsung + perekam (`naskah.rs`, `naskah_pushback.rs`,
`PAKEM_VIDEO_DEMO.md`). 0.1.9: popup berkas demo (`dialog_demo.rs`). Mesin naskah disalin dari Pit Studio native: perbaikan di salah satu dibawa ke yang lain.

Catatan teknis tahap 1a: Dinic memakai struktur graf/urutan busur identik dengan HTML (hasil bit-sama); trig/hypot Rust vs V8
berbeda ≤ 1 ulp, aman karena kerucut lereng memakai toleransi 1e-6 (sama dengan HTML). Data golden ≈ 0,5 MB (`data/mesin/`).

Panduan pengguna native: `PANDUAN_PENGGUNAAN.md` (ikut `_1_Dokumen.zip` di Release sebagai `Tutorial/Pit_Shell_Optimization_Native_Panduan.md`).
Sejak native 0.1.3 panduan juga ikut di paket portabel / installer dan tampil di aplikasi (Bantuan > Panduan pengguna, F1).
Uji regresi native: `python tools/uji/uji_regresi_pso_native.py [--cepat]` (dipakai CI sebelum pso.exe dikemas).
